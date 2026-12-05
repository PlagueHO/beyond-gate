//! Bounded public item ID/slug hints; never content, credentials, or access evidence.

use super::{MAX_RECORDS, SearchError, numeric_id, validate_slug};
use crate::auth::session::Session;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

/// Bounds the complete last-result index before deserialization.
const MAX_BYTES: usize = 64 * 1024;
/// Distinguishes temporary files without a dependency or shared fixed filename.
static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

/// Stores only a public website identity, not the displayed name or filters.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Hint {
    id: String,
    slug: String,
}

/// Replaces the whole last-result index; there is no accumulating catalog.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Index {
    entries: Vec<Hint>,
}

/// Uses an owned synthetic path or the platform's standard per-user cache location.
pub(super) fn path(session: &Session) -> Result<PathBuf, SearchError> {
    optional_path(session)?.ok_or(SearchError::UnsupportedHintStorage)
}

/// Distinguishes an unconfigured cache from an invalid configured location.
fn optional_path(session: &Session) -> Result<Option<PathBuf>, SearchError> {
    #[cfg(any(test, feature = "session-fixture"))]
    if let Some(source) = &session.item_fixture {
        return Ok(Some(source.hint_path.clone()));
    }
    let _ = session;
    #[cfg(target_os = "windows")]
    let root = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(target_os = "windows"))]
    let root = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")));
    match root {
        None => Ok(None),
        Some(path) if path.is_absolute() => {
            Ok(Some(path.join("beyond-gate").join("equipment-hints.json")))
        }
        Some(_) => Err(SearchError::UnsupportedHintStorage),
    }
}

impl Index {
    /// Checks every entry before selection or replacement; malformed hints never fall back.
    fn validate(&self) -> Result<(), SearchError> {
        if self.entries.len() > MAX_RECORDS {
            return Err(SearchError::InvalidHints);
        }

        let mut ids = HashSet::new();
        for hint in &self.entries {
            if !numeric_id(&hint.id)
                || validate_slug(&hint.slug).is_err()
                || hint.slug.split_once('-').map(|(id, _)| id) != Some(hint.id.as_str())
                || !ids.insert(&hint.id)
            {
                return Err(SearchError::InvalidHints);
            }
        }
        Ok(())
    }
}

/// Keeps bounded file reads off the asynchronous resource executor.
pub(super) async fn resolve(session: &Session, id: &str) -> Result<String, SearchError> {
    let path = path(session)?;
    let id = id.to_owned();
    tokio::task::spawn_blocking(move || load(&path, &id))
        .await
        .map_err(SearchError::HintWorker)?
}

/// Returns only after the validated last-result index has been replaced.
pub(super) async fn remember(session: &Session, value: Value) -> Result<Value, SearchError> {
    let path = path(session)?;
    remember_at(path, value).await
}

/// Separates homebrew magic identities from equipment and from other fixture owners.
pub(super) fn magic_path(session: &Session) -> Result<PathBuf, SearchError> {
    Ok(path(session)?.with_extension("magic.json"))
}

/// An absent homebrew hint permits the existing official lookup, never a malformed index.
pub(super) async fn resolve_magic(
    session: &Session,
    id: &str,
) -> Result<Option<String>, SearchError> {
    let Some(path) = optional_path(session)?.map(|path| path.with_extension("magic.json")) else {
        return Ok(None);
    };
    let id = id.to_owned();
    tokio::task::spawn_blocking(move || match load(&path, &id) {
        Ok(slug) => Ok(Some(slug)),
        Err(SearchError::MissingHint) => Ok(None),
        Err(error) => Err(error),
    })
    .await
    .map_err(SearchError::HintWorker)?
}

/// Replaces only the homebrew magic-item last-result index.
pub(super) async fn remember_magic(session: &Session, value: Value) -> Result<Value, SearchError> {
    remember_at(magic_path(session)?, value).await
}

/// Shares bounded atomic replacement across the two public identity indexes.
async fn remember_at(path: PathBuf, value: Value) -> Result<Value, SearchError> {
    tokio::task::spawn_blocking(move || {
        save(&path, &value)?;
        Ok(value)
    })
    .await
    .map_err(SearchError::HintWorker)?
}

/// Reads the complete bounded index and selects only an exact numeric ID.
pub(super) fn load(path: &Path, id: &str) -> Result<String, SearchError> {
    let metadata = fs::symlink_metadata(path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            SearchError::MissingHint
        } else {
            SearchError::HintRead(error)
        }
    })?;
    if !metadata.is_file() || metadata.len() > MAX_BYTES as u64 {
        return Err(SearchError::InvalidHints);
    }
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(SearchError::HintRead)?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(SearchError::HintRead)?;
    if bytes.len() > MAX_BYTES {
        return Err(SearchError::InvalidHints);
    }
    let index: Index = serde_json::from_slice(&bytes).map_err(|_| SearchError::InvalidHints)?;
    index.validate()?;
    index
        .entries
        .into_iter()
        .find(|hint| hint.id == id)
        .map(|hint| hint.slug)
        .ok_or(SearchError::MissingHint)
}

/// Atomically replaces only checked public identities from one successful result.
pub(super) fn save(path: &Path, value: &Value) -> Result<(), SearchError> {
    let entries = value["entries"]
        .as_array()
        .ok_or(SearchError::InvalidResponse)?;
    let index = Index {
        entries: entries
            .iter()
            .map(|row| {
                Ok(Hint {
                    id: row["id"]
                        .as_str()
                        .ok_or(SearchError::InvalidResponse)?
                        .to_owned(),
                    slug: row["slug"]
                        .as_str()
                        .ok_or(SearchError::InvalidResponse)?
                        .to_owned(),
                })
            })
            .collect::<Result<_, SearchError>>()?,
    };
    index.validate()?;
    let bytes = serde_json::to_vec(&index).map_err(|_| SearchError::InvalidHints)?;
    if bytes.len() > MAX_BYTES {
        return Err(SearchError::InvalidHints);
    }
    let parent = path.parent().ok_or(SearchError::UnsupportedHintStorage)?;
    fs::create_dir_all(parent).map_err(SearchError::HintWrite)?;
    let mut created = None;
    for _ in 0..16 {
        let temporary = parent.join(format!(
            ".equipment-hints-{}-{}.tmp",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => {
                created = Some((temporary, file));
                break;
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(SearchError::HintWrite(error)),
        }
    }
    let (temporary, mut file) = created.ok_or_else(|| {
        SearchError::HintWrite(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "equipment hint temporary file conflict",
        ))
    })?;
    let result = (|| {
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)
    })();
    if let Err(cause) = result {
        return match fs::remove_file(&temporary) {
            Ok(()) => Err(SearchError::HintWrite(cause)),
            Err(cleanup) => Err(SearchError::HintCleanup { cause, cleanup }),
        };
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_catalog::fixture::{self, Scenario};
    use serde_json::json;

    /// Keeps optional magic reads independent of absent cache settings in isolated processes.
    #[test]
    fn magic_lookup_without_cache_configuration() {
        const MARKER: &str = "BEYOND_GATE_TEST_MAGIC_HINT_CACHE";
        if let Ok(case) = std::env::var(MARKER) {
            let session = Session::default();
            let runtime = tokio::runtime::Builder::new_current_thread()
                .build()
                .expect("runtime");
            let result = runtime.block_on(resolve_magic(&session, "900001"));
            if case == "absent" {
                assert!(matches!(result, Ok(None)));
            } else {
                assert!(matches!(result, Err(SearchError::UnsupportedHintStorage)));
            }
            assert!(matches!(
                path(&session),
                Err(SearchError::UnsupportedHintStorage)
            ));
            return;
        }

        for case in ["absent", "relative"] {
            let mut child = std::process::Command::new(std::env::current_exe().expect("test exe"));
            child
                .args([
                    "--exact",
                    "item_search::hints::tests::magic_lookup_without_cache_configuration",
                ])
                .env(MARKER, case)
                .env_remove("LOCALAPPDATA")
                .env_remove("XDG_CACHE_HOME")
                .env_remove("HOME");
            if case == "relative" {
                child.env(
                    if cfg!(windows) {
                        "LOCALAPPDATA"
                    } else {
                        "XDG_CACHE_HOME"
                    },
                    "relative-cache",
                );
            }
            assert!(child.status().expect("isolated test process").success());
        }
    }

    /// Persists only public identities, replaces the last result, and rejects poisoned indexes.
    #[test]
    fn last_result_is_bounded_and_not_an_access_grant() {
        let session = fixture::session(Scenario::Normal).expect("owned fixture");
        let path = path(&session).expect("owned hint path");
        assert!(matches!(load(&path, "3"), Err(SearchError::MissingHint)));
        save(&path, &json!({"entries":[{"id":"3","slug":"3-invented","raw":"not saved","name":"not saved"}]}))
            .expect("first index");
        assert_eq!(load(&path, "3").expect("persisted hint"), "3-invented");
        assert!(
            !fs::read_to_string(&path)
                .expect("public index")
                .contains("not saved")
        );
        save(&path, &json!({"entries":[]})).expect("atomic replacement");
        assert!(matches!(load(&path, "3"), Err(SearchError::MissingHint)));
        for invalid in [
            r#"{"entries":[{"id":"3","slug":"4-wrong"}]}"#,
            r#"{"entries":[{"id":"3","slug":"3-valid"},{"id":"3","slug":"3-other"}]}"#,
            r#"{"entries":[{"id":"3","slug":"3-valid"},{"id":"4","slug":"https://invalid"}]}"#,
            r#"{"entries":[{"id":"3","slug":"3-valid","access":true}]}"#,
        ] {
            fs::write(&path, invalid).expect("invented poisoned index");
            assert!(matches!(load(&path, "3"), Err(SearchError::InvalidHints)));
        }
        fs::write(&path, vec![b'x'; MAX_BYTES + 1]).expect("oversized index");
        assert!(matches!(load(&path, "3"), Err(SearchError::InvalidHints)));
        assert!(save(&path.join("invalid-child"), &json!({"entries":[]})).is_err());
    }
}
