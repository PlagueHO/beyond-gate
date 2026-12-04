//! Bounded website item searches and descriptions, separate from the JSON catalog.

mod detail_document;
#[cfg(any(test, feature = "session-fixture"))]
pub mod fixture;
mod hints;
pub mod query;
#[cfg(test)]
mod tests;
mod tooltip;
mod website;

pub use query::{EquipmentSearchQuery, MagicItemSearchQuery};

use crate::{
    auth::session::{Session, SessionError},
    http::{HttpClient, HttpError},
};
use serde_json::Value;
use std::{error::Error, fmt, time::Duration};

/// Maximum displayed records returned by one search.
pub const MAX_RECORDS: usize = 100;
/// Maximum compact JSON result, independent of its presentation.
const MAX_RESULT_BYTES: usize = 1024 * 1024;
/// Only production origin used by website search.
pub(crate) const WEBSITE: &str = "https://www.dndbeyond.com";
/// The first-party callback is checked as text, never executed.
pub(crate) const TOOLTIP_CALLBACK: &str = "window.CurseTips['waterdeep-tooltip'].handleTooltipData";

/// Typed and redacted failures shared by both item search adapters.
pub enum SearchError {
    /// Invalid selectors, ranges, or option identities.
    InvalidInput,
    /// Malformed form, listing, row, or identity data.
    InvalidResponse,
    /// Original magic-item detail markup failed the source-scoped HTML checks.
    InvalidDetailMarkup,
    /// Contradictory filters, pagination, or incomplete listing data.
    IncompleteResult,
    /// A filter cannot be confirmed against the supported source contract.
    UnsupportedFilter,
    /// Two displayed rows have the same complete website identity.
    ConflictingIdentity,
    /// The selected canonical detail route returned HTTP 404.
    MissingRecord,
    /// The exact numeric ID was absent from the one name-hint lookup page.
    MissingLookup,
    /// The selected description contains active or protected markup.
    UnsupportedDetailContent,
    /// The website returned challenge markup.
    BrowserChallenge,
    /// A row count or compact response exceeds policy.
    LimitExceeded,
    /// The whole search exceeded its operation deadline.
    TimedOut,
    /// Preserves the typed HTTP setup cause.
    SourceRead(HttpError),
    /// Preserves denial, expiry, rejection, and identity changes.
    SessionRead(SessionError),
    /// Identifies failure of the numeric metadata request without response or credential text.
    TooltipRead(SessionError),
    /// Identifies failure of the single numeric-ID lookup page.
    LookupRead(SessionError),
    /// Numeric equipment selection was not in the most recent successful list/search.
    MissingHint,
    /// The local public ID/slug index is malformed or exceeds its bounds.
    InvalidHints,
    /// A standard absolute per-user cache location is unavailable.
    UnsupportedHintStorage,
    /// Preserves local index read failures without disclosing paths or content.
    HintRead(std::io::Error),
    /// Preserves local index write failures; list/search does not claim success.
    HintWrite(std::io::Error),
    /// Preserves a local metadata worker failure.
    HintWorker(tokio::task::JoinError),
    /// Both an index write and its temporary-file cleanup failed.
    HintCleanup {
        /// Original write failure retained as the typed cause.
        cause: std::io::Error,
        /// Cleanup failure retained without displaying its path.
        cleanup: std::io::Error,
    },
}

impl fmt::Display for SearchError {
    /// Does not reflect selectors, response text, or credentials.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => f.write_str("invalid item search input"),
            Self::InvalidResponse => f.write_str("invalid item search response"),
            Self::InvalidDetailMarkup => {
                f.write_str("magic item detail original HTML failed validation")
            }
            Self::IncompleteResult => f.write_str("item search is incomplete or inconsistent"),
            Self::UnsupportedFilter => {
                f.write_str("item search filter confirmation is unsupported")
            }
            Self::ConflictingIdentity => f.write_str("conflicting item search identities"),
            Self::MissingRecord => f.write_str("item record not found"),
            Self::MissingLookup => f.write_str(
                "magic item ID not found on the lookup page; use the complete slug from list JSON",
            ),
            Self::UnsupportedDetailContent => f.write_str("unsupported item detail content"),
            Self::BrowserChallenge => f.write_str("item search contains a browser challenge"),
            Self::LimitExceeded => f.write_str("item search limit exceeded"),
            Self::TimedOut => f.write_str("item search timed out"),
            Self::SourceRead(e) => write!(f, "item search source read failed: {e}"),
            Self::SessionRead(e) => write!(f, "item search session read failed: {e}"),
            Self::TooltipRead(e) => write!(f, "magic item tooltip read failed: {e}"),
            Self::LookupRead(e) => write!(f, "magic item lookup page read failed: {e}"),
            Self::MissingHint => f.write_str("equipment ID is not in the last list/search result; list equipment first or use its complete slug"),
            Self::InvalidHints => f.write_str("invalid item ID-to-slug hints"),
            Self::UnsupportedHintStorage => f.write_str("item hint storage requires a standard absolute per-user cache directory"),
            Self::HintRead(_) => f.write_str("item hint index read failed"),
            Self::HintWrite(_) => f.write_str("item hint index write failed"),
            Self::HintWorker(_) => f.write_str("item hint index worker failed"),
            Self::HintCleanup { .. } => f.write_str("item hint index write and temporary-file cleanup failed"),
        }
    }
}

impl fmt::Debug for SearchError {
    /// Uses the same redacted diagnostic as ordinary output.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Error for SearchError {
    /// Retains typed causes instead of flattening transport and session errors.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::SourceRead(e) => Some(e),
            Self::SessionRead(e) | Self::TooltipRead(e) | Self::LookupRead(e) => Some(e),
            Self::HintRead(e) | Self::HintWrite(e) => Some(e),
            Self::HintWorker(e) => Some(e),
            Self::HintCleanup { cause, .. } => Some(cause),
            _ => None,
        }
    }
}

/// Searches one equipment website page without changing the API item reader.
///
/// # Errors
///
/// Rejects invalid input, unsupported filters, malformed pages, and access failures.
pub async fn equipment(
    session: &Session,
    query: &EquipmentSearchQuery,
) -> Result<Value, SearchError> {
    query.validate()?;
    let url = query.url(WEBSITE)?;
    tokio::time::timeout(Duration::from_secs(60), async {
        let value = read(session, &url, |body, _| {
            website::list(body, &url, query.filters()?)
        })
        .await?;
        hints::remember(session, value).await
    })
    .await
    .map_err(|_| SearchError::TimedOut)?
}

/// Searches one magic-item page and replaces public hints for homebrew-only results.
///
/// # Errors
///
/// Preserves typed input, source, session, completeness, hint-write, and bound failures.
pub async fn magic_items(
    session: &Session,
    query: &MagicItemSearchQuery,
) -> Result<Value, SearchError> {
    query.validate()?;
    let url = query.url(WEBSITE)?;
    tokio::time::timeout(Duration::from_secs(60), async {
        let value = read(session, &url, |body, _| {
            website::list(body, &url, query.filters()?)
        })
        .await?;
        if query.homebrew == query::HomebrewFilter::Only {
            hints::remember_magic(session, value).await
        } else {
            Ok(value)
        }
    })
    .await
    .map_err(|_| SearchError::TimedOut)?
}

/// Checks a complete positive numeric website ID and lowercase hyphenated name.
///
/// # Errors
///
/// Rejects bare IDs, URLs, padding, escapes, and noncanonical keys before session access.
pub fn validate_slug(slug: &str) -> Result<(), SearchError> {
    crate::spell::validate_slug(slug).map_err(|_| SearchError::InvalidInput)
}

/// Checks a canonical positive decimal ID within the website's integer range.
pub(crate) fn numeric_id(id: &str) -> bool {
    id.parse::<u64>()
        .is_ok_and(|number| number > 0 && number.to_string() == id)
}

/// Accepts a numeric magic-item ID or an existing complete website slug.
///
/// # Errors
///
/// Rejects malformed keys before session or credential access.
pub fn validate_magic_item_key(key: &str) -> Result<(), SearchError> {
    validate_item_key(key)
}

/// Checks a canonical numeric website ID or complete item slug before session access.
///
/// # Errors
///
/// Rejects URLs, compound API keys, padding, escapes, and invalid numeric ranges.
pub fn validate_item_key(key: &str) -> Result<(), SearchError> {
    if numeric_id(key) {
        Ok(())
    } else {
        validate_slug(key)
    }
}

/// Reads one checked magic-item description, not upstream API JSON.
///
/// The optional adapter presentation of `raw_html` preserves the selected detail
/// subtree. Returned HTML is untrusted data and must never be executed.
/// Numeric IDs use exact homebrew last-result hints when present; otherwise the
/// existing official lookup applies. Full slugs do not read hints. Every selected
/// page still requires fresh access and canonical identity checks.
///
/// # Errors
///
/// Rejects invalid keys, identity mismatches, unsupported markup, and access failures.
pub async fn show_magic_item(session: &Session, key: &str) -> Result<Value, SearchError> {
    validate_magic_item_key(key)?;
    session.supported().map_err(SearchError::SessionRead)?;
    tokio::time::timeout(Duration::from_secs(60), async {
        let hint = if numeric_id(key) {
            hints::resolve_magic(session, key).await?
        } else {
            None
        };
        show_magic_item_key(session, hint.as_deref().unwrap_or(key)).await
    })
    .await
    .map_err(|_| SearchError::TimedOut)?
}

/// Reads a checked indexed slug or the existing stateless official lookup.
async fn show_magic_item_key(session: &Session, key: &str) -> Result<Value, SearchError> {
    let mut url = reqwest::Url::parse(&format!("{WEBSITE}/magic-items/{key}"))
        .map_err(|_| SearchError::InvalidInput)?;
    if numeric_id(key) {
        url.set_path(&format!("/magic-items/{key}/tooltip"));
        url.query_pairs_mut()
            .append_pair("callback", TOOLTIP_CALLBACK);
    }
    read(session, &url, |body, target| {
        let slug = target
            .path()
            .strip_prefix("/magic-items/")
            .ok_or(SearchError::InvalidResponse)?;
        website::show(body, slug, true)
    })
    .await
}

/// Reads a complete equipment slug or a public hint from the last successful list/search.
///
/// Hints select only a checked website identity, never access. Every show uses a fresh
/// session and one canonical cookie GET. Returned HTML must never be executed.
///
/// # Errors
///
/// Rejects invalid input, missing/malformed hints, access failures, and unsafe detail.
pub async fn show_equipment(session: &Session, key: &str) -> Result<Value, SearchError> {
    validate_item_key(key)?;
    session.supported().map_err(SearchError::SessionRead)?;
    tokio::time::timeout(Duration::from_secs(60), async {
        let slug = if numeric_id(key) {
            hints::resolve(session, key).await?
        } else {
            key.to_owned()
        };
        let url = reqwest::Url::parse(&format!("{WEBSITE}/equipment/{slug}"))
            .map_err(|_| SearchError::InvalidInput)?;
        read(session, &url, |body, _| website::show(body, &slug, false)).await
    })
    .await
    .map_err(|_| SearchError::TimedOut)?
}

/// Pins one identity and deadline for a page or the bounded numeric lookup pipeline.
async fn read(
    session: &Session,
    url: &reqwest::Url,
    parse: impl FnOnce(&[u8], &reqwest::Url) -> Result<Value, SearchError>,
) -> Result<Value, SearchError> {
    session.supported().map_err(SearchError::SessionRead)?;
    let session = session.read_scope();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    tokio::time::timeout_at(deadline, async {
        let (client, origin) = source_client(&session)?;
        session
            .account_id()
            .await
            .map_err(SearchError::SessionRead)?;
        let target = if query::tooltip_url(url) {
            resolve_magic_id(&session, &client, &origin, url).await?
        } else {
            url.clone()
        };
        let bytes = read_page(&session, &client, &origin, &target).await?;
        let value = parse(&bytes, &target)?;
        if serde_json::to_vec(&value)
            .map_err(|_| SearchError::InvalidResponse)?
            .len()
            > MAX_RESULT_BYTES
        {
            return Err(SearchError::LimitExceeded);
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(SearchError::TimedOut);
        }
        Ok(value)
    })
    .await
    .map_err(|_| SearchError::TimedOut)?
}

/// Reads a guarded page without another auth exchange or automatic retry.
async fn read_page(
    session: &Session,
    client: &HttpClient,
    origin: &str,
    url: &reqwest::Url,
) -> Result<zeroize::Zeroizing<Vec<u8>>, SearchError> {
    let target = url.as_str().replacen(WEBSITE, origin, 1);
    session
        .get_item_search_html(client, &target)
        .await
        .map_err(|error| {
            if error.kind() == crate::auth::session::SessionErrorKind::NotFound
                && (url.path().starts_with("/magic-items/")
                    || url.path().starts_with("/equipment/"))
            {
                SearchError::MissingRecord
            } else {
                SearchError::SessionRead(error)
            }
        })
}

/// Uses a name only as a search hint, selecting the exact ID from one checked page.
async fn resolve_magic_id(
    session: &Session,
    client: &HttpClient,
    origin: &str,
    url: &reqwest::Url,
) -> Result<reqwest::Url, SearchError> {
    let id = url
        .path()
        .strip_prefix("/magic-items/")
        .and_then(|path| path.strip_suffix("/tooltip"))
        .ok_or(SearchError::InvalidInput)?;
    let bytes = read_page(session, client, origin, url)
        .await
        .map_err(|error| match error {
            SearchError::SessionRead(cause) => SearchError::TooltipRead(cause),
            other => other,
        })?;
    let query = MagicItemSearchQuery {
        name: Some(tooltip::name(&bytes, id)?),
        partnered_content: Some(crate::monster::query::PartneredContent::Any),
        ..MagicItemSearchQuery::default()
    };
    query.validate()?;
    let listing = query.url(WEBSITE)?;
    let bytes =
        read_page(session, client, origin, &listing)
            .await
            .map_err(|error| match error {
                SearchError::SessionRead(cause) => SearchError::LookupRead(cause),
                other => other,
            })?;
    let value = website::list(&bytes, &listing, query.filters()?)?;
    lookup_url(
        value["entries"]
            .as_array()
            .ok_or(SearchError::InvalidResponse)?,
        id,
    )
}

/// Copies a checked row's actual link, never joining identities by displayed name.
fn lookup_url(entries: &[Value], id: &str) -> Result<reqwest::Url, SearchError> {
    let row = entries
        .iter()
        .find(|row| row["id"].as_str() == Some(id))
        .ok_or(SearchError::MissingLookup)?;
    let slug = row["slug"].as_str().ok_or(SearchError::InvalidResponse)?;
    validate_slug(slug).map_err(|_| SearchError::InvalidResponse)?;
    let url = reqwest::Url::parse(
        row["source_url"]
            .as_str()
            .ok_or(SearchError::InvalidResponse)?,
    )
    .map_err(|_| SearchError::InvalidResponse)?;
    if url.as_str() != format!("{WEBSITE}/magic-items/{slug}")
        || slug.split_once('-').map(|(number, _)| number) != Some(id)
    {
        return Err(SearchError::InvalidResponse);
    }
    Ok(url)
}
/// Uses a fixed website origin or the session owner's compiled item fixture.
fn source_client(session: &Session) -> Result<(HttpClient, String), SearchError> {
    #[cfg(any(test, feature = "session-fixture"))]
    if let Some(source) = &session.item_fixture {
        return Ok((source.client.clone(), source.origin.clone()));
    }
    #[cfg(not(any(test, feature = "session-fixture")))]
    let _ = session;
    Ok((
        HttpClient::single_attempt(&[WEBSITE]).map_err(SearchError::SourceRead)?,
        WEBSITE.to_owned(),
    ))
}
