//! Self-spawning offline contract checks; child arguments exist only in this test.
//!
//! The child uses the shipped parser and runner with original synthetic core
//! inputs. No fixture mode is compiled into the product binary.

mod import_process;

use std::{
    io::{self, Write},
    process::{Command, Output},
};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use beyond_gate_cli::ReadOperations;
use beyond_gate_core::{
    auth::session::Session,
    book::{
        self, BookError, BookOutline, OutlineEntryRecord, OutlineRecord, SectionChunk,
        SectionRecord, SectionRequest,
    },
    character_campaign::{
        self, Campaign, CampaignPage, CampaignRecord, CampaignSnapshot, Character,
        CharacterCampaignError, CharacterPage, CharacterRecord, CharacterSnapshot,
    },
    library::{
        self, AccessEvidence, AccessState, BookRecord, LibraryError, LibraryPage, LibrarySnapshot,
    },
};
use serde_json::{Value, json};

/// Canonical live-shaped identity for an invented section, not source content.
const SECTION: &str = "s-0000000000000000000000000000000000000000000000000000000000000000";
/// A second valid identity for cursor scope rejection.
const OTHER_SECTION: &str = "s-1111111111111111111111111111111111111111111111111111111111111111";

/// Exercises duplicate names, missing names, Unicode case, and literal punctuation.
const FILTER_NAMES: [Option<&str>; 4] = [
    Some("Invented \u{c9}lan [Guard]"),
    None,
    Some("Different"),
    Some("Invented \u{c9}lan [Guard]"),
];

/// Selects synthetic source behavior only in this integration-test executable.
struct Fixtures {
    scenario: String,
}

impl Fixtures {
    /// Supplies original text with no account data or proprietary content.
    fn text(&self) -> String {
        match self.scenario.as_str() {
            "empty" => String::new(),
            "exact" => "x".repeat(book::MAX_SECTION_BYTES),
            "unicode" => "\u{754c}".repeat(2_000),
            _ => "x".repeat(5_000),
        }
    }

    /// Checks the current synthetic access state before a section or outline load.
    fn access(&self) -> Result<AccessState, BookError> {
        match self.scenario.as_str() {
            "denied" => Ok(AccessState::Unavailable),
            "unknown" => Ok(AccessState::Unknown),
            "unavailable" => Err(BookError::Unavailable),
            "unsupported-section" => Err(BookError::UnsupportedSection),
            "malformed" => Err(BookError::InvalidMetadata),
            _ => Ok(AccessState::Granted),
        }
    }
}

impl ReadOperations for Fixtures {
    /// Keeps invented character, campaign, and species reads out of native storage.
    async fn show_html(
        &self,
        session: &Session,
        request: &beyond_gate_core::record_html::Request,
    ) -> Result<beyond_gate_core::record_html::ReadResult, beyond_gate_core::record_html::HtmlError>
    {
        use beyond_gate_core::record_html::{self, HtmlError, ReadResult, Resource};
        let record = match request.resource {
            Resource::Character => {
                let value = self
                    .get_character(session, &request.id)
                    .await
                    .map_err(HtmlError::Character)?;
                json!({"id":value.id(),"name":value.name(),"source_url":value.source_url().map(|url| url.as_str()),"raw":value.raw()})
            }
            Resource::Campaign => {
                let value = self
                    .get_campaign(session, &request.id)
                    .await
                    .map_err(HtmlError::Character)?;
                json!({"id":value.id(),"name":value.name(),"source_url":value.source_url().map(|url| url.as_str()),"character_ids":value.character_ids(),"raw":value.raw()})
            }
            Resource::Species => self
                .show_species(session, &request.id)
                .await
                .map_err(HtmlError::Species)?,
            _ => return record_html::read(session, request).await,
        };
        if request.markdown && request.field.is_none() {
            Ok(ReadResult::metadata(record))
        } else {
            Err(HtmlError::MissingSource)
        }
    }

    /// Supplies synthetic website metadata for two species.
    async fn list_species(
        &self,
        _session: &Session,
    ) -> Result<Value, beyond_gate_core::species::SpeciesError> {
        if self.scenario == "empty" {
            return Err(beyond_gate_core::species::SpeciesError::IncompleteResult);
        }
        if self.scenario == "names" {
            return Ok(Value::Array(
                FILTER_NAMES
                    .iter()
                    .enumerate()
                    .filter_map(|(index, name)| {
                        name.map(|name| json!({
                            "id": (17 + index).to_string(), "name": name,
                            "source": "raw-only", "is_legacy": false,
                            "source_url": format!("https://www.dndbeyond.com/species/{}-invented", 17 + index)
                        }))
                    })
                    .collect(),
            ));
        }
        Ok(json!([
            {"id":"17","name":"Invented Origin","source":"Invented Source",
                "source_url":"https://www.dndbeyond.com/species/17-invented","is_legacy":false},
            {"id":"18","name":"Invented Coastal Origin","source":"Invented Source",
                "source_url":"https://www.dndbeyond.com/species/18-invented","is_legacy":true}
        ]))
    }

    /// Supplies one selected invented record with an unknown nested field.
    async fn show_species(
        &self,
        _session: &Session,
        id: &str,
    ) -> Result<Value, beyond_gate_core::species::SpeciesError> {
        if id != "18" || self.scenario == "empty" {
            return Err(beyond_gate_core::species::SpeciesError::MissingRecord);
        }
        Ok(json!({
            "id":"18","name":"Invented Coastal Origin","is_homebrew":false,
            "is_legacy":true,"is_subrace":true,"base_race_name":"Invented Origin",
            "raw":{"entityRaceId":18,"fullName":"Invented Coastal Origin",
                "isLegacy":true,"isSubRace":true,"future_definition":{"nested":[true,null,3]}}
        }))
    }

    /// Builds validated characters with optional metadata and unknown JSON fields.
    async fn list_characters(
        &self,
        _session: &Session,
    ) -> Result<CharacterSnapshot, CharacterCampaignError> {
        if self.scenario == "malformed" {
            return Err(CharacterCampaignError::InvalidMetadata);
        }
        if self.scenario == "names" {
            return character_campaign::assemble_characters([Ok(CharacterPage {
                cursor: None,
                entries: FILTER_NAMES
                    .iter()
                    .enumerate()
                    .map(|(index, name)| CharacterRecord {
                        id: format!("hero-{index}"),
                        name: name.map(str::to_owned),
                        source_url: None,
                        raw: json!({"preserved": index, "name": "raw-only"}),
                    })
                    .collect(),
                next_cursor: None,
            })]);
        }
        let entries = if self.scenario == "empty" {
            vec![]
        } else {
            vec![
                CharacterRecord {
                    id: "hero".into(),
                    name: Some("Invented \u{754c} hero".into()),
                    source_url: Some("https://example.com/hero".into()),
                    raw: if self.scenario == "html-extensions" {
                        json!({"future": {
                            "description_html": "<form>example</form>",
                            "description": "<form>example</form>"
                        }})
                    } else {
                        json!({"unknown": {"nested": [1, null, {"original": "\u{754c}"}]}, "level": 3})
                    },
                },
                CharacterRecord {
                    id: "unnamed".into(),
                    name: None,
                    source_url: None,
                    raw: json!({"preserved": true}),
                },
            ]
        };
        character_campaign::assemble_characters([Ok(CharacterPage {
            cursor: None,
            entries,
            next_cursor: None,
        })])
    }

    /// Looks up only the explicit synthetic selection.
    async fn get_character(
        &self,
        _session: &Session,
        id: &str,
    ) -> Result<Character, CharacterCampaignError> {
        self.list_characters(_session)
            .await?
            .get(id)
            .cloned()
            .ok_or(CharacterCampaignError::InvalidMetadata)
    }

    /// Preserves synthetic campaign associations and nested source fields.
    async fn list_campaigns(
        &self,
        _session: &Session,
        active_only: bool,
    ) -> Result<CampaignSnapshot, CharacterCampaignError> {
        if self.scenario == "malformed" {
            return Err(CharacterCampaignError::InvalidMetadata);
        }
        if self.scenario == "names" {
            return character_campaign::assemble_campaigns([Ok(CampaignPage {
                cursor: None,
                entries: FILTER_NAMES
                    .iter()
                    .enumerate()
                    .map(|(index, name)| CampaignRecord {
                        id: format!("campaign-{index}"),
                        name: name.map(str::to_owned),
                        source_url: None,
                        character_ids: Some(vec![format!("hero-{index}")]),
                        raw: json!({"active_only": active_only, "name": "raw-only"}),
                    })
                    .collect(),
                next_cursor: None,
            })]);
        }
        let entries = if self.scenario == "empty" {
            vec![]
        } else {
            vec![CampaignRecord {
                id: "campaign".into(),
                name: None,
                source_url: None,
                character_ids: Some(vec!["hero".into(), "hero\\two".into()]),
                raw: if self.scenario == "html-extensions" {
                    json!({"future": {
                        "description_html": "<form>example</form>",
                        "description": "<form>example</form>"
                    }})
                } else {
                    json!({"unknown_campaign": {"items": [true, 2]}})
                },
            }]
        };
        character_campaign::assemble_campaigns([Ok(CampaignPage {
            cursor: None,
            entries,
            next_cursor: None,
        })])
    }

    /// Selects one synthetic campaign without inferring character visibility.
    async fn get_campaign(
        &self,
        _session: &Session,
        id: &str,
    ) -> Result<Campaign, CharacterCampaignError> {
        self.list_campaigns(_session, false)
            .await?
            .get(id)
            .cloned()
            .ok_or(CharacterCampaignError::InvalidMetadata)
    }

    /// Assembles independent purchase and sharing evidence without a later grant.
    async fn discover_library(
        &self,
        _session: &beyond_gate_core::auth::session::Session,
    ) -> Result<LibrarySnapshot, LibraryError> {
        if self.scenario == "malformed" {
            return Err(LibraryError::InvalidMetadata);
        }
        if self.scenario == "names" {
            return library::assemble_library([Ok(LibraryPage {
                cursor: None,
                entries: FILTER_NAMES
                    .iter()
                    .enumerate()
                    .filter_map(|(index, name)| {
                        name.map(|name| BookRecord {
                            id: (index + 1).to_string(),
                            title: name.to_owned(),
                            source_url: format!("https://example.com/raw-only-{index}"),
                            evidence: AccessEvidence::Purchased {
                                state: AccessState::Granted,
                            },
                        })
                    })
                    .collect(),
                next_cursor: None,
            })]);
        }
        let evidence = [
            AccessEvidence::Purchased {
                state: AccessState::Granted,
            },
            AccessEvidence::Shared {
                context_id: "campaign".into(),
                state: AccessState::Granted,
            },
        ];
        let mut entries = Vec::new();
        if self.scenario != "empty" {
            for evidence in evidence {
                entries.push(BookRecord {
                    id: "1".into(),
                    title: "An invented book".into(),
                    source_url: "https://example.com/book".into(),
                    evidence,
                });
            }
        }
        library::assemble_library([Ok(LibraryPage {
            cursor: None,
            entries,
            next_cursor: None,
        })])
    }

    /// Uses the actual core outline validation after checking synthetic access.
    async fn get_book_outline(
        &self,
        _session: &beyond_gate_core::auth::session::Session,
        id: &str,
    ) -> Result<BookOutline, BookError> {
        book::assemble_outline(
            id,
            |_| self.access(),
            |selected| {
                Ok(OutlineRecord {
                    book_id: selected.into(),
                    source_url: "https://example.com/book".into(),
                    entries: if self.scenario == "empty" {
                        vec![]
                    } else {
                        vec![OutlineEntryRecord {
                            id: SECTION.into(),
                            title: "An invented opening".into(),
                            parent_id: None,
                            source_url: "https://example.com/book#section".into(),
                        }]
                    },
                })
            },
        )
    }

    /// Uses actual core chunking and fresh access checks, including continuation.
    async fn read_book_section(
        &self,
        _session: &beyond_gate_core::auth::session::Session,
        request: SectionRequest<'_>,
    ) -> Result<SectionChunk, BookError> {
        book::read_section(
            request,
            |_, _| self.access(),
            |book_id, section_id| {
                Ok(SectionRecord {
                    book_id: book_id.into(),
                    section_id: section_id.into(),
                    revision: match self.scenario.as_str() {
                        "changed-revision" => "v2".into(),
                        "huge-cursor" => "r".repeat(20_000),
                        _ => "v1".into(),
                    },
                    source_url: if self.scenario == "changed-url" {
                        "https://example.com/changed#section".into()
                    } else {
                        "https://example.com/book#section".into()
                    },
                    text: self.text(),
                })
            },
        )
    }
}

/// Starts a fresh offline child for each observable stdout/stderr/exit contract.
fn run(scenario: &str, arguments: &[&str]) -> Output {
    Command::new(std::env::current_exe().expect("test path"))
        .args(["--fixture-child", scenario])
        .args(arguments)
        .output()
        .expect("offline child")
}

/// Parses an independently emitted successful JSON document.
fn read_json(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    serde_json::from_slice(&output.stdout).expect("complete JSON result")
}

/// Requires no result bytes on failure and checks that the diagnostic is useful.
#[track_caller]
fn failure(output: Output, code: i32, message: &str) {
    assert_eq!(
        output.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(message),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Checks list fields, raw preservation, optional values, and all header controls.
fn list_contracts() {
    let lists: &[(&[&str], &str)] = &[
        (&["character", "list"], "id\tname\tsource_url\n"),
        (
            &["campaign", "list"],
            "id\tname\tsource_url\tcharacter_ids\n",
        ),
        (&["book", "list"], "id\ttitle\taccess\tsource_url\n"),
        (
            &["book", "outline", "1"],
            "id\ttitle\tparent_id\tsource_url\n",
        ),
    ];
    for (arguments, header) in lists {
        let output = run("normal", arguments);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(!output.stdout.contains(&b'\t'));
        let table = String::from_utf8_lossy(&output.stdout);
        let table_header = table.lines().next().expect("table header");
        assert_eq!(
            table_header.split_whitespace().collect::<Vec<_>>(),
            header.trim_end().split('\t').collect::<Vec<_>>(),
        );
        assert!(table.lines().count() > 1);
        let mut tsv_args = arguments.to_vec();
        tsv_args.extend(["--format", "tsv"]);
        let output = run("normal", &tsv_args);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(String::from_utf8_lossy(&output.stdout).starts_with(header));
        assert_eq!(run("empty", &tsv_args).stdout, header.as_bytes());
        tsv_args.push("--no-headers");
        let output = run("normal", &tsv_args);
        assert!(output.status.success());
        assert!(!String::from_utf8_lossy(&output.stdout).starts_with(header));
        let output = run("empty", &tsv_args);
        assert!(output.status.success());
        assert!(output.stdout.is_empty());
        assert!(output.stderr.is_empty());
        let mut table_args = arguments.to_vec();
        table_args.push("--no-headers");
        assert!(run("empty", &table_args).stdout.is_empty());
        let mut json_args = arguments.to_vec();
        json_args.extend(["--format", "json"]);
        let value = read_json(&run("empty", &json_args));
        if arguments[1] == "outline" {
            assert_eq!(value["entries"], json!([]));
            assert_eq!(value["book_id"], "1");
        } else {
            assert_eq!(value, json!([]));
        }
        json_args.push("--no-headers");
        failure(run("normal", &json_args), 2, "--no-headers");
    }
    let characters = read_json(&run("normal", &["character", "list", "--format", "json"]));
    assert_eq!(
        characters[0]["raw"]["unknown"]["nested"][2]["original"],
        "\u{754c}"
    );
    assert!(characters[1]["name"].is_null());
    assert!(characters[1]["source_url"].is_null());
    let shown = read_json(&run("normal", &["character", "show", "hero", "-o", "json"]));
    assert_eq!(shown, characters[0]);
    let tsv = run("normal", &["character", "list", "--format", "tsv"]);
    assert!(String::from_utf8_lossy(&tsv.stdout).ends_with("unnamed\t\t\n"));
    let campaigns = read_json(&run("normal", &["campaign", "list", "--format", "json"]));
    assert_eq!(campaigns[0]["character_ids"], json!(["hero", "hero\\two"]));
    assert_eq!(
        read_json(&run(
            "normal",
            &["campaign", "show", "campaign", "-o", "json"]
        )),
        campaigns[0]
    );
    for (resource, expected) in [("character", &characters), ("campaign", &campaigns)] {
        for option in ["--output", "-o", "--format"] {
            let value = read_json(&run("normal", &[resource, "list", option, "json"]));
            assert_eq!(&value, expected, "{resource} output option {option}");
        }
    }
    let character_tsv = run("normal", &["character", "show", "hero", "--output", "tsv"]);
    let character_tsv = String::from_utf8_lossy(&character_tsv.stdout);
    assert!(character_tsv.starts_with("id\tname\tsource_url\traw\n"));
    assert!(character_tsv.contains(r#""unknown":{"nested""#));
    let campaign_tsv = run(
        "normal",
        &["campaign", "show", "campaign", "-o", "tsv", "--no-headers"],
    );
    let campaign_tsv = String::from_utf8_lossy(&campaign_tsv.stdout);
    assert!(!campaign_tsv.starts_with("id\t"));
    assert!(campaign_tsv.contains(r#""unknown_campaign""#));
    failure(
        run(
            "normal",
            &[
                "campaign",
                "show",
                "campaign",
                "--output",
                "json",
                "--no-headers",
            ],
        ),
        2,
        "--no-headers",
    );
    let active_campaigns = read_json(&run(
        "normal",
        &["campaign", "list", "--active-only", "--output", "json"],
    ));
    assert_eq!(active_campaigns, campaigns);
    let books = read_json(&run("normal", &["book", "list", "--format", "json"]));
    assert_eq!(books[0]["access"], "purchased_and_shared");
    assert_eq!(books[0]["evidence"][0]["kind"], "purchased");
    assert_eq!(books[0]["evidence"][1]["context_id"], "campaign");
    let outline = read_json(&run(
        "normal",
        &["book", "outline", "1", "--format", "json"],
    ));
    assert_eq!(outline["entries"][0]["id"], SECTION);
    assert!(outline["entries"][0]["parent_id"].is_null());
    for arguments in [
        vec!["character", "list", "--format", "json"],
        vec!["campaign", "list", "--format", "tsv"],
        vec!["book", "list"],
    ] {
        failure(run("malformed", &arguments), 1, "metadata is invalid");
    }
}

/// Checks local filtering across every output format without changing row contents.
fn local_name_filter_contracts() {
    for resource in ["character", "campaign", "species", "book"] {
        let baseline = read_json(&run("names", &[resource, "list", "-o", "json"]));
        let rows = baseline.as_array().expect("unfiltered rows");
        let expected = json!([rows[0], rows[rows.len() - 1]]);
        for name in ["vEnTeD", "\u{e9}LAN", "[gUaRd]"] {
            assert_eq!(
                read_json(&run(
                    "names",
                    &[resource, "list", "--name", name, "-o", "json"]
                )),
                expected,
                "{resource}: {name}"
            );
        }
        assert_eq!(
            read_json(&run(
                "names",
                &[resource, "list", "-n", "Different", "-o", "json"]
            )),
            json!([rows[rows.len() - 2]])
        );
        for name in ["missing", "elan", "Gu.*", "raw-only"] {
            assert_eq!(
                read_json(&run("names", &[resource, "list", "-n", name, "-o", "json"])),
                json!([])
            );
        }
        for format in ["table", "tsv"] {
            for headers in [true, false] {
                let mut args = vec![resource, "list", "-n", "[guard]", "-o", format];
                if !headers {
                    args.push("--no-headers");
                }
                let matched = run("names", &args);
                assert!(matched.status.success());
                assert!(matched.stderr.is_empty());
                let text = String::from_utf8_lossy(&matched.stdout);
                assert_eq!(text.matches("Invented \u{c9}lan [Guard]").count(), 2);
                assert!(!text.contains("Different"));
                let header_lines = if !headers {
                    0
                } else if format == "table" {
                    2
                } else {
                    1
                };
                assert_eq!(text.lines().count(), 2 + header_lines);
                args[3] = "missing";
                let empty = run("names", &args);
                assert!(empty.status.success());
                assert!(empty.stderr.is_empty());
                assert_eq!(
                    String::from_utf8_lossy(&empty.stdout).lines().count(),
                    header_lines
                );
                if headers {
                    assert!(String::from_utf8_lossy(&empty.stdout).starts_with("id"));
                } else {
                    assert!(empty.stdout.is_empty());
                }
            }
        }
    }
    let active = read_json(&run(
        "names",
        &[
            "campaign",
            "list",
            "--active-only",
            "-n",
            "[guard]",
            "-o",
            "json",
        ],
    ));
    assert_eq!(active.as_array().expect("active rows").len(), 2);
    assert!(
        active
            .as_array()
            .expect("active rows")
            .iter()
            .all(|row| row["raw"]["active_only"] == true)
    );
}

/// Checks fixed source validation and request counts before local name selection.
fn local_name_filter_source_contracts() {
    for (resource, scenario) in [
        ("character", "name-source-character"),
        ("campaign", "name-source-campaign"),
        ("species", "name-source-species"),
        ("book", "name-source-book"),
    ] {
        assert!(
            !read_json(&run(
                scenario,
                &[resource, "list", "-n", "Invented", "-o", "json"]
            ))
            .as_array()
            .expect("matched rows")
            .is_empty()
        );
        assert_eq!(
            read_json(&run(
                scenario,
                &[resource, "list", "-n", "missing", "-o", "json"]
            )),
            json!([])
        );
    }
    for (resource, scenario) in [
        ("character", "name-source-character-incomplete"),
        ("campaign", "name-source-campaign-malformed"),
        ("species", "name-source-species-incomplete"),
        ("species", "name-source-species-oversized"),
        ("species", "name-source-species-malformed"),
        ("species", "name-source-species-denied"),
        ("book", "name-source-book-incomplete"),
        ("book", "name-source-book-oversized"),
        ("book", "name-source-book-evidence"),
        ("book", "name-source-book-denied"),
    ] {
        for name in ["Invented", "missing"] {
            failure(
                run(scenario, &[resource, "list", "-n", name, "-o", "json"]),
                1,
                "error:",
            );
        }
    }
}

/// Checks species table/JSON output, selected raw preservation, and missing IDs.
fn species_contracts() {
    let rows = read_json(&run("normal", &["species", "list", "--output", "json"]));
    assert_eq!(rows.as_array().expect("species rows").len(), 2);
    assert_eq!(rows[1]["is_legacy"], true);
    assert_eq!(rows[1]["source"], "Invented Source");
    let shown = read_json(&run("normal", &["species", "show", "18", "-o", "json"]));
    assert_eq!(shown["id"], "18");
    assert_eq!(
        shown["raw"]["future_definition"]["nested"],
        json!([true, null, 3])
    );
    let tsv = run("normal", &["species", "list", "--format", "tsv"]);
    assert!(tsv.status.success());
    let tsv_output = String::from_utf8_lossy(&tsv.stdout);
    assert!(
        tsv_output.starts_with("id\tname\tsource\tsource_url\tis_legacy\n"),
        "{tsv_output}"
    );
    failure(
        run("normal", &["species", "show", "17"]),
        1,
        "species record not found",
    );
    failure(
        run("empty", &["species", "list", "-o", "json"]),
        1,
        "species result is incomplete",
    );
}

/// Reconstructs section text across separate processes with explicit tokens only.
fn section_contracts() {
    for scenario in ["normal", "unicode", "exact", "empty"] {
        let expected = Fixtures {
            scenario: scenario.into(),
        }
        .text();
        let mut text = String::new();
        let mut token: Option<String> = None;
        loop {
            let mut arguments = vec!["book", "read", "1", SECTION];
            if let Some(token) = token.as_deref() {
                arguments.extend(["--continuation", token]);
            }
            let value = read_json(&run(scenario, &arguments));
            let chunk = value["text"].as_str().expect("text");
            assert!(chunk.len() <= book::MAX_SECTION_BYTES);
            assert_eq!(value["max_text_bytes"], 4096);
            assert_eq!(value["book_id"], "1");
            assert_eq!(value["section_id"], SECTION);
            assert_eq!(value["source_url"], "https://example.com/book#section");
            text.push_str(chunk);
            if value["is_complete"] == true {
                assert!(value["next_cursor"].is_null());
                break;
            }
            assert!(!chunk.is_empty());
            token = Some(value["next_cursor"].as_str().expect("token").to_owned());
            assert!(text.len() < expected.len());
        }
        assert_eq!(text, expected);
    }
    let value = read_json(&run("normal", &["book", "read", "1", SECTION]));
    assert_eq!(value["text"].as_str().expect("text").len(), 4096);
    assert_eq!(value["is_complete"], false);
    let token = value["next_cursor"].as_str().expect("continuation");
    cursor_rejections(token);
    for (scenario, diagnostic) in [
        ("denied", "access is denied"),
        ("unknown", "not established"),
        ("changed-revision", "older or changed"),
        ("changed-url", "older or changed"),
        ("unavailable", "unavailable"),
        ("unsupported-section", "does not support"),
        ("malformed", "metadata is invalid"),
    ] {
        failure(
            run(
                scenario,
                &["book", "read", "1", SECTION, "--continuation", token],
            ),
            1,
            diagnostic,
        );
    }
    failure(
        run(
            "normal",
            &["book", "read", "2", SECTION, "--continuation", token],
        ),
        1,
        "scope or position",
    );
    failure(
        run(
            "normal",
            &["book", "read", "1", OTHER_SECTION, "--continuation", token],
        ),
        1,
        "scope or position",
    );
    failure(
        run("huge-cursor", &["book", "read", "1", SECTION]),
        1,
        "16 KiB",
    );
    let invalid = "private-invalid-token";
    let output = run(
        "normal",
        &["book", "read", "1", SECTION, "--continuation", invalid],
    );
    assert!(!String::from_utf8_lossy(&output.stderr).contains(invalid));
    failure(output, 2, "continuation");
    let oversized = "A".repeat(book::MAX_CURSOR_BYTES + 1);
    failure(
        run(
            "normal",
            &["book", "read", "1", SECTION, "--continuation", &oversized],
        ),
        2,
        "16 KiB",
    );
    for scenario in [
        "denied",
        "unknown",
        "unavailable",
        "unsupported-section",
        "malformed",
    ] {
        let output = run(scenario, &["book", "outline", "1"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

/// Exercises wire-bound and source-position failures through fresh CLI processes.
fn cursor_rejections(original: &str) {
    let payload = URL_SAFE_NO_PAD
        .decode(original.strip_prefix("bg1.").expect("version"))
        .expect("base64");
    let original_wire: Value = serde_json::from_slice(&payload).expect("wire JSON");
    for (field, value, code, message) in [
        ("next_byte", json!(0), 2, "scope or position"),
        ("next_byte", json!(5_000), 1, "scope or position"),
        ("next_byte", json!(5_001), 1, "scope or position"),
        ("extra", json!(true), 2, "scope or position"),
        ("revision", json!("changed"), 1, "older or changed"),
    ] {
        let mut wire = original_wire.clone();
        wire[field] = value;
        let token = format!("bg1.{}", URL_SAFE_NO_PAD.encode(wire.to_string()));
        failure(
            run(
                "normal",
                &["book", "read", "1", SECTION, "--continuation", &token],
            ),
            code,
            message,
        );
    }
    let mut wire = original_wire.clone();
    wire["next_byte"] = json!(1);
    let token = format!("bg1.{}", URL_SAFE_NO_PAD.encode(wire.to_string()));
    failure(
        run(
            "unicode",
            &["book", "read", "1", SECTION, "--continuation", &token],
        ),
        1,
        "scope or position",
    );
    let mut wire = original_wire;
    let length = wire.to_string().len();
    wire["revision"] = json!("r".repeat(12_285 - length + 2));
    let token = format!("bg1.{}", URL_SAFE_NO_PAD.encode(wire.to_string()));
    assert_eq!(token.len(), book::MAX_CURSOR_BYTES);
    failure(
        run(
            "normal",
            &["book", "read", "1", SECTION, "--continuation", &token],
        ),
        1,
        "older or changed",
    );
    failure(
        run(
            "normal",
            &[
                "book",
                "read",
                "1",
                SECTION,
                "--continuation",
                &(token + "A"),
            ],
        ),
        2,
        "16 KiB",
    );
    failure(
        run(
            "normal",
            &[
                "book",
                "read",
                "1",
                SECTION,
                "--continuation",
                &original.replacen("bg1.", "bg2.", 1),
            ],
        ),
        2,
        "scope or position",
    );
}

/// Simulates an unavailable output stream without a platform-specific broken pipe.
struct BrokenWriter;

impl Write for BrokenWriter {
    /// Fails every write instead of silently consuming output.
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "synthetic output failure",
        ))
    }

    /// Completes flush without adding another artificial failure.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Accepts result bytes but fails when the runner flushes them.
struct BrokenFlush;

impl Write for BrokenFlush {
    /// Accepts all bytes so only flush behavior determines the result.
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        Ok(bytes.len())
    }

    /// Reports an explicit flush failure rather than a false successful result.
    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("synthetic flush failure"))
    }
}

/// Checks writer failures for results, help, completions, and diagnostics.
fn output_failures() {
    for arguments in [
        vec!["beyond-gate", "character", "list"],
        vec!["beyond-gate", "--help"],
        vec!["beyond-gate", "completions", "powershell"],
    ] {
        let mut stderr = Vec::new();
        let code = beyond_gate_cli::run(
            arguments,
            &Fixtures {
                scenario: "normal".into(),
            },
            &mut BrokenWriter,
            &mut stderr,
        );
        assert_eq!(code, 1);
        assert!(String::from_utf8_lossy(&stderr).contains("could not be written"));
    }
    let mut stderr = Vec::new();
    assert_eq!(
        beyond_gate_cli::run(
            ["beyond-gate", "character", "list"],
            &Fixtures {
                scenario: "normal".into()
            },
            &mut BrokenFlush,
            &mut stderr,
        ),
        1
    );
    assert!(String::from_utf8_lossy(&stderr).contains("could not be written"));
    assert_eq!(
        beyond_gate_cli::run(
            ["beyond-gate", "book", "read", "1", SECTION],
            &Fixtures {
                scenario: "denied".into()
            },
            &mut Vec::new(),
            &mut BrokenWriter,
        ),
        1
    );
}

/// Keeps synthetic character and campaign HTML-named extensions inert in CLI output.
fn html_extension_contracts() {
    for (resource, id) in [("character", "hero"), ("campaign", "campaign")] {
        let output = run("html-extensions", &[resource, "show", id]);
        assert!(output.status.success(), "{resource}: {:?}", output.stderr);
        assert!(output.stderr.is_empty());
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(text.contains("Description HTML: <form>example</form>\n"));
        assert!(text.contains("Description: <form>example</form>\n"));
        let output = run("html-extensions", &[resource, "show", id, "-o", "markdown"]);
        assert!(output.status.success(), "{resource}: {:?}", output.stderr);
        assert!(output.stderr.is_empty());
        let markdown = String::from_utf8_lossy(&output.stdout);
        assert!(markdown.contains("**Description HTML:** &lt;form&gt;example&lt;/form&gt;\n"));
        assert!(markdown.contains("**Description:** &lt;form&gt;example&lt;/form&gt;\n"));
        let value = read_json(&run(
            "html-extensions",
            &[resource, "show", id, "-o", "json"],
        ));
        assert_eq!(
            value["raw"]["future"]["description_html"],
            "<form>example</form>"
        );
        assert_eq!(
            value["raw"]["future"]["description"],
            "<form>example</form>"
        );
    }
}

/// Checks structured spell fields, readable descriptions, and HTML compatibility through the CLI.
fn spell_contracts() {
    let value = read_json(&run(
        "spell-next",
        &[
            "spell",
            "list",
            "--level",
            "0",
            "--class-id",
            "17",
            "-o",
            "json",
        ],
    ));
    assert_eq!(value["entries"][0]["id"], "900001");
    assert_eq!(value["entries"][0]["level"], 0);
    assert_eq!(value["pagination"], json!({"page":1,"next_page":2}));
    let value = read_json(&run("spell-empty", &["spell", "list", "-o", "json"]));
    assert_eq!(value["entries"], json!([]));
    let value = read_json(&run(
        "spell-normal",
        &["spell", "show", "900001-invented-spell", "-o", "json"],
    ));
    assert_eq!(value["raw"]["casting_time"], "1 invented action");
    assert_eq!(
        value["raw"]["description_html"],
        "<p>Synthetic <strong>spell</strong> detail.</p>"
    );
    assert!(value.get("raw_html").is_none());
    let value = read_json(&run(
        "spell-normal",
        &[
            "spell",
            "show",
            "900001-invented-spell",
            "--include-raw-html",
            "-o",
            "json",
        ],
    ));
    assert!(
        value["raw_html"]
            .as_str()
            .expect("HTML")
            .contains("Unknown invented element")
    );
    assert!(
        !value["raw_html"]
            .as_str()
            .expect("HTML")
            .contains("Outside")
    );
    let output = run("spell-normal", &["spell", "show", "900001-invented-spell"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(!text.contains("Raw HTML:"));
    assert!(!text.contains("Unknown invented element"));
    for expected in [
        "Casting time: 1 invented action",
        "Range area: 30 invented feet",
        "Available for: Invented Class",
        "Description HTML:",
        "Synthetic spell detail.",
    ] {
        assert!(text.contains(expected), "{text}");
    }
    assert!(!text.contains("<strong>"));
    let output = run(
        "spell-normal",
        &[
            "spell",
            "show",
            "900001-invented-spell",
            "--include-raw-html",
        ],
    );
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Raw HTML: <section"));
    assert!(text.contains("<p>Synthetic <strong>spell</strong> detail.</p>"));
    for format in ["table", "tsv"] {
        let output = run(
            "spell-normal",
            &["spell", "show", "900001-invented-spell", "-o", format],
        );
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let text = String::from_utf8_lossy(&output.stdout);
        let header = text.lines().next().expect("headers");
        assert!(header.contains("raw"));
        assert!(!header.contains("raw_html"));
        assert!(text.contains("1 invented action"), "{text}");
    }
    failure(
        run("spell-denied", &["spell", "list", "-o", "json"]),
        1,
        "access_denied",
    );
    failure(run("spell-normal", &["spell", "show", "17"]), 2, "slug");
}

/// Checks real feat CLI output against shared invented website and collection sources.
fn feat_contracts() {
    let rows = read_json(&run("feat-normal", &["feat", "list", "-o", "json"]));
    assert_eq!(rows.as_array().expect("rows").len(), 2);
    assert!(rows[0].get("raw").is_none());
    let value = read_json(&run("feat-normal", &["feat", "show", "18", "-o", "json"]));
    assert_eq!(value["is_repeatable"], true);
    assert_eq!(value["repeatable_parent_id"], "17");
    assert_eq!(value["raw"]["future"]["nested"], json!([true, null, 3]));
    assert_eq!(value["sources"][0]["future"], true);
    assert_eq!(
        read_json(&run("feat-empty", &["feat", "list", "-o", "json"])),
        json!([])
    );
    let output = run(
        "feat-normal",
        &["feat", "list", "--format", "tsv", "--no-headers"],
    );
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("TSV");
    assert_eq!(text.lines().count(), 2);
    assert!(!text.contains("source_url"));
    let output = run("feat-normal", &["feat", "show", "18", "--format", "tsv"]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("TSV");
    assert_eq!(text.lines().count(), 2);
    assert!(!text.contains('\u{1b}'));
    failure(
        run("feat-denied", &["feat", "list", "-o", "json"]),
        1,
        "access_denied",
    );
    failure(run("feat-normal", &["feat", "show", "999"]), 1, "not found");
}

/// Keeps JSON pagination while limiting item tables and TSV to useful item columns.
fn paginated_list_contracts() {
    for (scenario, resource, empty_scenario) in [
        ("monster-normal", "monster", "monster-empty"),
        ("spell-next", "spell", "spell-empty"),
        ("equipment-normal", "equipment", "equipment-empty"),
    ] {
        let json = read_json(&run(scenario, &[resource, "list", "-o", "json"]));
        let output = run(scenario, &[resource, "list", "-o", "tsv"]);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).expect("TSV");
        let mut lines = text.lines();
        let header = lines.next().expect("headers");
        let columns: Vec<_> = header.split('\t').collect();
        let rows: Vec<_> = lines.collect();
        assert_eq!(
            rows.len(),
            json["entries"].as_array().expect("entries").len()
        );
        let pagination_fields: &[&str] = if resource == "equipment" {
            let expected = vec!["id", "name", "cost", "weight"];
            assert_eq!(columns, expected);
            assert!(json["source_url"].is_string());
            assert!(json["entries"][0]["slug"].is_string());
            assert!(json["entries"][0].get("filter_type").is_none());
            assert!(json["pagination"].get("source_count").is_none());
            assert_eq!(json["pagination"]["next_page"], 2);
            let output = run(scenario, &[resource, "list"]);
            assert!(output.status.success());
            assert!(output.stderr.is_empty());
            let table = String::from_utf8(output.stdout).expect("table");
            assert_eq!(
                table
                    .lines()
                    .next()
                    .expect("headers")
                    .split_whitespace()
                    .collect::<Vec<_>>(),
                expected
            );
            assert_eq!(table.lines().count(), rows.len() + 2);
            &[]
        } else if resource == "monster" {
            &["skip", "take", "total", "next_skip"]
        } else {
            &["page", "next_page"]
        };
        for field in pagination_fields {
            let index = columns
                .iter()
                .position(|column| column == field)
                .expect("pagination column");
            let value = &json["pagination"][*field];
            let expected = if value.is_null() {
                String::new()
            } else {
                value.to_string()
            };
            for row in &rows {
                assert_eq!(row.split('\t').nth(index).expect("page field"), expected);
            }
        }
        let mut arguments = vec![resource, "list", "-o", "tsv"];
        let output = run(empty_scenario, &arguments);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert_eq!(output.stdout, format!("{header}\n").as_bytes());
        arguments.push("--no-headers");
        let output = run(empty_scenario, &arguments);
        assert!(output.status.success());
        assert!(output.stdout.is_empty());
        assert!(output.stderr.is_empty());
    }
}

/// Checks copyable equipment IDs, complete HTML, and fresh access without API lookup.
fn equipment_contracts() {
    let value = read_json(&run(
        "equipment-normal",
        &["equipment", "list", "-o", "json"],
    ));
    assert_eq!(value["entries"].as_array().expect("entries").len(), 1);
    assert_eq!(value["entries"][0]["id"], "900001");
    assert!(value["pagination"].get("source_count").is_none());
    assert_eq!(value["pagination"]["next_page"], 2);
    let selected = read_json(&run(
        "equipment-roundtrip",
        &["equipment", "show", "900001", "-o", "json"],
    ));
    assert_eq!(selected["id"], value["entries"][0]["id"]);
    assert_eq!(selected["slug"], value["entries"][0]["slug"]);
    assert_eq!(selected["source_url"], value["entries"][0]["source_url"]);
    assert!(
        selected["raw"]["description_html"]
            .as_str()
            .expect("complete HTML")
            .contains("Complete second paragraph")
    );
    assert!(selected.get("raw_html").is_none());
    assert_eq!(
        selected,
        read_json(&run(
            "equipment-normal",
            &["equipment", "show", "900001-invented-item", "-o", "json"]
        ))
    );
    let raw = read_json(&run(
        "equipment-normal",
        &[
            "equipment",
            "show",
            "900001-invented-item",
            "--include-raw-html",
            "-o",
            "json",
        ],
    ));
    assert!(
        raw["raw_html"]
            .as_str()
            .expect("selected subtree")
            .contains("details-container-content-description")
    );
    for format in ["html", "markdown"] {
        let output = run(
            "equipment-roundtrip",
            &["equipment", "show", "900001", "-o", format],
        );
        assert!(output.status.success(), "{:?}", output.stderr);
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).expect("presentation");
        assert!(text.contains("Complete second paragraph"));
        assert!(!text.contains("Outside action"));
    }
    let empty = read_json(&run(
        "equipment-normal",
        &["equipment", "list", "--page", "3", "-o", "json"],
    ));
    assert_eq!(empty["entries"], json!([]));
    assert_eq!(empty["pagination"]["next_page"], Value::Null);
    let empty = read_json(&run(
        "equipment-empty",
        &["equipment", "list", "-o", "json"],
    ));
    assert_eq!(empty["entries"], json!([]));
    assert_eq!(empty["pagination"]["next_page"], Value::Null);
    let output = run(
        "equipment-normal",
        &["equipment", "show", "900001-invented-item", "-o", "tsv"],
    );
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("TSV");
    assert_eq!(text.lines().count(), 2);
    assert!(!text.contains('\u{1b}'));
    failure(
        run("equipment-denied", &["equipment", "list", "-o", "json"]),
        1,
        "access_denied",
    );
    failure(
        run("equipment-normal", &["equipment", "show", "900001"]),
        1,
        "last list/search result",
    );
    failure(
        run("equipment-normal", &["equipment", "show", "900002-missing"]),
        1,
        "record not found",
    );
}

/// Checks server filtering, compact numeric IDs, and checked website detail.
fn magic_item_contracts() {
    let homebrew = read_json(&run(
        "equipment-normal",
        &[
            "magic-item",
            "list",
            "--homebrew",
            "only",
            "--type-id",
            "9",
            "-o",
            "json",
        ],
    ));
    assert_eq!(homebrew["entries"][0]["id"], "900101");
    assert_eq!(homebrew["entries"][0]["notes"], "");
    assert_eq!(homebrew["filters"]["homebrew"], "only");
    let homebrew_detail = read_json(&run(
        "equipment-homebrew-roundtrip",
        &["magic-item", "show", "900101", "-o", "json"],
    ));
    assert_eq!(
        homebrew_detail["source_url"],
        homebrew["entries"][0]["source_url"]
    );
    assert!(homebrew_detail.get("raw_html").is_none());
    assert_eq!(
        homebrew_detail,
        read_json(&run(
            "equipment-normal",
            &["magic-item", "show", "900101-invented-dagger", "-o", "json"]
        ))
    );
    let empty = read_json(&run(
        "equipment-normal",
        &[
            "magic-item",
            "search",
            "--homebrew",
            "only",
            "--name",
            "absent",
            "-o",
            "json",
        ],
    ));
    assert_eq!(empty["entries"], json!([]));
    failure(
        run(
            "equipment-denied",
            &["magic-item", "list", "--homebrew", "only"],
        ),
        1,
        "access_denied",
    );
    failure(
        run(
            "equipment-denied",
            &["magic-item", "show", "900101-invented-dagger"],
        ),
        1,
        "access_denied",
    );
    let arguments = [
        "magic-item",
        "list",
        "-o",
        "json",
        "--name",
        "Invented dagger",
        "--type-id",
        "9",
        "--rarity-id",
        "2",
        "--tag-id",
        "7",
        "--attunement",
        "yes",
    ];
    let value = read_json(&run("equipment-normal", &arguments));
    let mut search = arguments;
    search[1] = "search";
    assert_eq!(value, read_json(&run("equipment-normal", &search)));
    assert_eq!(value["entries"].as_array().expect("entries").len(), 1);
    assert_eq!(value["entries"][0]["id"], "900001");
    assert_eq!(value["entries"][0]["name"], "Invented dagger");
    assert_eq!(value["entries"][0]["notes"], "Invented bonus & versatile");
    assert_eq!(value["filters"]["attunement"], "yes");
    assert!(value["pagination"].get("source_count").is_none());
    assert_eq!(
        value["source_url"],
        concat!(
            "https://www.dndbeyond.com/magic-items?page=1&filter-search=Invented+dagger",
            "&filter-type=9&filter-rarity=2&filter-tags=7",
            "&filter-requires-attunement=t&filter-has-charges=&filter-partnered-content=f"
        )
    );
    let empty = read_json(&run(
        "equipment-normal",
        &["magic-item", "list", "-o", "json", "--name", "absent"],
    ));
    assert_eq!(empty["entries"], json!([]));
    assert_eq!(empty["pagination"]["next_page"], Value::Null);
    for format in ["table", "tsv"] {
        let output = run("equipment-normal", &["magic-item", "list", "-o", format]);
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).expect("list output");
        assert_eq!(
            text.lines()
                .next()
                .expect("header")
                .split_whitespace()
                .collect::<Vec<_>>(),
            ["id", "name", "type", "rarity", "attunement", "notes"]
        );
        assert!(
            text.lines()
                .last()
                .expect("item row")
                .contains("Invented bonus & versatile")
        );
        assert_eq!(text.lines().count(), if format == "table" { 3 } else { 2 });
        assert_eq!(
            text.lines()
                .last()
                .expect("item row")
                .split_whitespace()
                .next(),
            value["entries"][0]["id"].as_str()
        );
    }
    let detail = read_json(&run(
        "equipment-normal",
        &["magic-item", "show", "900001-invented-dagger", "-o", "json"],
    ));
    assert_eq!(detail["slug"], value["entries"][0]["slug"]);
    let numeric_id = value["entries"][0]["id"]
        .as_str()
        .expect("listed numeric ID");
    let numeric = read_json(&run(
        "equipment-normal",
        &["magic-item", "show", numeric_id, "-o", "json"],
    ));
    assert_eq!(numeric, detail);
    assert!(detail.get("raw_html").is_none());
    assert!(
        detail["raw"]["description_html"]
            .as_str()
            .expect("description")
            .contains("Complete second paragraph")
    );
    let explicit = read_json(&run(
        "equipment-normal",
        &[
            "magic-item",
            "show",
            "900001-invented-dagger",
            "--include-raw-html",
            "-o",
            "json",
        ],
    ));
    assert!(
        explicit["raw_html"]
            .as_str()
            .expect("HTML")
            .contains("invented-note")
    );
    for format in ["html", "markdown"] {
        let output = run(
            "equipment-normal",
            &["magic-item", "show", "900001-invented-dagger", "-o", format],
        );
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(text.contains("Complete second paragraph"));
        assert!(text.contains("Passive extension"));
        assert!(!text.contains("Outside UI"));
        assert!(!text.contains("excluded comment"));
        if format == "html" {
            assert_eq!(
                text,
                format!("{}\n", explicit["raw_html"].as_str().expect("HTML"))
            );
        }
    }
    for action in [
        vec!["magic-item", "list", "-o", "tsv"],
        vec!["magic-item", "show", "900001-invented-dagger", "-o", "tsv"],
    ] {
        let output = run("equipment-normal", &action);
        assert!(output.status.success());
        assert!(!String::from_utf8_lossy(&output.stdout).contains('\u{1b}'));
    }
    failure(
        run(
            "equipment-normal",
            &["magic-item", "show", "900002-missing"],
        ),
        1,
        "not found",
    );
    failure(
        run("equipment-denied", &["magic-item", "list", "-o", "json"]),
        1,
        "access_denied",
    );
}

/// Exercises every list and show with the shipped parser, including the new defaults.
fn readable_output_contracts() {
    let resources: &[(&str, &str, &str, &[&str])] = &[
        ("normal", "character", "hero", &[]),
        ("normal", "campaign", "campaign", &[]),
        ("class-normal", "class", "10", &[]),
        (
            "class-normal",
            "subclass",
            "7001",
            &["--class-id", "2190879"],
        ),
        ("normal", "species", "18", &[]),
        ("monster-normal", "monster", "17", &[]),
        ("background-normal", "background", "17", &[]),
        ("feat-normal", "feat", "18", &[]),
        ("equipment-normal", "equipment", "900001-invented-item", &[]),
        (
            "equipment-normal",
            "magic-item",
            "900001-invented-dagger",
            &[],
        ),
        ("spell-normal", "spell", "900001-invented-spell", &[]),
    ];
    for (scenario, resource, id, extra) in resources {
        let mut list = vec![*resource, "list"];
        list.extend_from_slice(extra);
        let output = run(scenario, &list);
        assert!(
            output.status.success(),
            "{resource}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let text = String::from_utf8_lossy(&output.stdout);
        let mut lines = text.lines();
        let header = lines.next().expect("headers");
        let underlines = lines.next().expect("underlines");
        assert_eq!(
            header.split_whitespace().count(),
            underlines.split_whitespace().count()
        );
        assert!(underlines.chars().all(|value| matches!(value, '-' | ' ')));

        let mut show = vec![*resource, "show", *id];
        show.extend_from_slice(extra);
        let record_id = if matches!(*resource, "spell" | "magic-item" | "equipment") {
            id.split_once('-').expect("spell key").0
        } else {
            id
        };
        let output = run(scenario, &show);
        assert!(
            output.status.success(),
            "{resource}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(
            text.contains(&format!("ID: {record_id}")),
            "{resource}: {text}"
        );
        assert!(text.contains("Name:"), "{resource}: {text}");
        assert!(!text.contains('\u{1b}'));
        for alias in ["--output", "--format", "-o"] {
            let mut markdown = show.clone();
            markdown.extend([alias, "markdown"]);
            let output = run(scenario, &markdown);
            assert!(
                output.status.success(),
                "{resource}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(output.stderr.is_empty());
            assert!(
                String::from_utf8_lossy(&output.stdout).contains(&format!("**ID:** {record_id}"))
            );
        }
    }
    let json = read_json(&run(
        "spell-normal",
        &[
            "spell",
            "show",
            "900001-invented-spell",
            "--include-raw-html",
            "-o",
            "json",
        ],
    ));
    for extra in [vec![], vec!["--html-field", "source_url"]] {
        let mut command = vec!["spell", "show", "900001-invented-spell", "--output", "html"];
        command.extend(extra);
        let output = run("spell-normal", &command);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("{}\n", json["raw_html"].as_str().expect("HTML"))
        );
    }
    for format in ["text", "markdown"] {
        let output = run(
            "spell-normal",
            &["spell", "show", "900001-invented-spell", "-o", format],
        );
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{text}");
        assert_eq!(
            text.contains("Unknown invented element"),
            format == "markdown"
        );
        assert!(!text.contains("Raw HTML:"));
        assert!(!text.contains("**Raw HTML:**"));
        assert!(!text.contains("<section"));
        assert!(!text.contains("Outside"));
    }
    for format in ["text", "markdown", "html"] {
        failure(
            run(
                "spell-denied",
                &["spell", "show", "900001-invented-spell", "-o", format],
            ),
            1,
            "access_denied",
        );
    }
    for alias in ["--output", "--format", "-o"] {
        let output = run(
            "background-normal",
            &[
                "background",
                "show",
                "17",
                alias,
                "html",
                "--html-field",
                "source_url",
            ],
        );
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let html = String::from_utf8_lossy(&output.stdout);
        assert!(html.starts_with("<div class=\"details-container-content\">"));
        assert!(html.contains("Synthetic selected content."));
        assert!(!html.contains("Outside"));
        let output = run(
            "background-normal",
            &["background", "show", "17", alias, "markdown"],
        );
        assert!(output.status.success());
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(text.contains("Synthetic selected content"));
        assert!(text.contains("## Invented feature"));
        assert!(!text.contains("<div"));
    }
    for format in ["html", "markdown"] {
        failure(
            run(
                "background-html-denied",
                &["background", "show", "17", "-o", format],
            ),
            1,
            "access_denied",
        );
    }
}

/// Checks linked-page selection and inline conversion through the shipped command runner.
fn linked_html_contracts() {
    for (scenario, resource, id, extra, required, excluded) in [
        (
            "class-html",
            "class",
            "10",
            vec![],
            "Synthetic primary class introduction.",
            "subclass",
        ),
        (
            "class-html",
            "subclass",
            "7002",
            vec!["--class-id", "10"],
            "Synthetic subclass introduction.",
            "primary class",
        ),
        (
            "feat-normal",
            "feat",
            "18",
            vec![],
            "Synthetic feat paragraph.",
            "Unrelated",
        ),
        (
            "equipment-html",
            "equipment",
            "900001-invented-item",
            vec![],
            "Complete second paragraph",
            "Unrelated",
        ),
        (
            "equipment-html",
            "magic-item",
            "900001-invented-dagger",
            vec![],
            "Synthetic",
            "Unrelated",
        ),
    ] {
        for format in ["html", "markdown"] {
            let mut arguments = vec![resource, "show", id, "-o", format];
            arguments.extend(extra.iter().copied());
            let output = run(scenario, &arguments);
            assert!(
                output.status.success(),
                "{resource}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(output.stderr.is_empty());
            let content = String::from_utf8_lossy(&output.stdout);
            assert!(
                content.contains(required.trim_end_matches('.')),
                "{resource}: {content}"
            );
            assert!(!content.contains(excluded), "{resource}: {content}");
        }
    }
    let output = run(
        "equipment-html",
        &["equipment", "show", "900001-invented-item"],
    );
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Complete second paragraph"));
    assert!(!text.contains("<strong"));
    let json = read_json(&run(
        "equipment-html",
        &["equipment", "show", "900001-invented-item", "-o", "json"],
    ));
    assert!(
        json["raw"]["description_html"]
            .as_str()
            .expect("raw description")
            .contains("Complete second paragraph")
    );
    for format in ["html", "markdown"] {
        failure(
            run("character-html", &["character", "show", "42", "-o", format]),
            1,
            "multiple HTML sources",
        );
        let output = run(
            "character-html",
            &[
                "character",
                "show",
                "42",
                "-o",
                format,
                "--html-field",
                "raw.classes[0].definition.class_features[0].more_details_url",
            ],
        );
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let content = String::from_utf8_lossy(&output.stdout);
        assert!(content.contains("Synthetic primary feature paragraph"));
        assert!(!content.contains("Other primary"));
        failure(
            run(
                "class-missing-fragment",
                &["subclass", "show", "7002", "--class-id", "10", "-o", format],
            ),
            1,
            "missing_fragment",
        );
        failure(
            run("class-html-denied", &["class", "show", "10", "-o", format]),
            1,
            "access_denied",
        );
    }
    failure(
        run(
            "character-html",
            &[
                "character",
                "show",
                "42",
                "-o",
                "html",
                "--html-field",
                "raw.readonly_url",
            ],
        ),
        1,
        "unsupported",
    );
    failure(
        run("normal", &["campaign", "show", "campaign", "-o", "html"]),
        1,
        "no supported HTML source",
    );
    failure(
        run("normal", &["species", "show", "18", "-o", "html"]),
        1,
        "no supported HTML source",
    );
    failure(
        run(
            "class-html",
            &[
                "class",
                "show",
                "10",
                "-o",
                "html",
                "--html-field",
                "raw.description",
            ],
        ),
        2,
        "invalid HTML source",
    );
}

/// Runs parent assertions or a child with the real command runner and synthetic reads.
fn main() {
    let arguments: Vec<_> = std::env::args_os().collect();
    if arguments
        .get(1)
        .is_some_and(|argument| argument == "--import-child")
    {
        let mode = arguments
            .get(2)
            .and_then(|mode| mode.to_str())
            .expect("import mode");
        let form = arguments
            .get(3)
            .and_then(|form| form.to_str())
            .expect("save form");
        std::process::exit(import_process::child(mode, form));
    }
    if arguments
        .get(1)
        .is_some_and(|argument| argument == "--fixture-child")
    {
        let scenario = arguments
            .get(2)
            .expect("scenario")
            .to_string_lossy()
            .into_owned();
        let cli_arguments = std::iter::once(std::ffi::OsString::from("beyond-gate"))
            .chain(arguments.into_iter().skip(3));
        if scenario == "character-html" {
            use beyond_gate_core::character_campaign::fixture::{self, Scenario};
            let session =
                fixture::session(Scenario::HtmlLinks).expect("invented character services");
            std::process::exit(beyond_gate_cli::run_with_session_input(
                cli_arguments,
                &beyond_gate_cli::LiveReads,
                &session,
                &mut io::empty(),
                &mut io::stdout().lock(),
                &mut io::stderr().lock(),
            ));
        }
        if let Some(name) = scenario.strip_prefix("name-source-") {
            use beyond_gate_core::{
                character_campaign::fixture as characters, library::fixture as books,
                species::fixture as species,
            };
            let session = match name {
                "character" | "campaign" => characters::session(characters::Scenario::Normal),
                "character-incomplete" => {
                    characters::session(characters::Scenario::IncompleteCharacters)
                }
                "campaign-malformed" => {
                    characters::session(characters::Scenario::MalformedCampaigns)
                }
                "species" => species::session(species::Scenario::Normal),
                "species-incomplete" => species::session(species::Scenario::Incomplete),
                "species-oversized" => species::session(species::Scenario::TooManyRecords),
                "species-malformed" => species::session(species::Scenario::Malformed),
                "species-denied" => species::session(species::Scenario::Denied),
                "book" => books::session(books::Scenario::Normal),
                "book-incomplete" => books::session(books::Scenario::Incomplete),
                "book-oversized" => books::session(books::Scenario::Oversized),
                "book-evidence" => books::session(books::Scenario::InvalidHiddenEvidence),
                "book-denied" => books::session(books::Scenario::Denied),
                _ => panic!("unknown synthetic name-filter source"),
            }
            .expect("invented list source");
            let code = beyond_gate_cli::run_with_session_input(
                cli_arguments,
                &beyond_gate_cli::LiveReads,
                &session,
                &mut io::empty(),
                &mut io::stdout().lock(),
                &mut io::stderr().lock(),
            );
            if name.starts_with("book") {
                assert_eq!(
                    books::request_count(&session),
                    if matches!(name, "book-incomplete" | "book-oversized") {
                        2
                    } else {
                        3
                    }
                );
            } else if name.starts_with("species") {
                assert_eq!(species::requested_routes(&session), ["/species"]);
            } else {
                assert_eq!(characters::request_count(&session), 1);
            }
            drop(session);
            std::process::exit(code);
        }
        if let Some(name) = scenario.strip_prefix("class-") {
            use beyond_gate_core::class_catalog::fixture::{self, Scenario};
            let source = match name {
                "normal" => Scenario::Normal,
                "html" => Scenario::Html,
                "html-denied" => Scenario::HtmlDenied,
                "missing-fragment" => Scenario::HtmlMissingFragment,
                _ => panic!("unknown synthetic class source"),
            };
            let session = fixture::session(source).expect("invented class service");
            std::process::exit(beyond_gate_cli::run_with_session_input(
                cli_arguments,
                &beyond_gate_cli::LiveReads,
                &session,
                &mut io::empty(),
                &mut io::stdout().lock(),
                &mut io::stderr().lock(),
            ));
        }
        if let Some(name) = scenario.strip_prefix("background-") {
            use beyond_gate_core::background::fixture::{self, Scenario};
            let source = match name {
                "normal" => Scenario::Normal,
                "html-denied" => Scenario::HtmlDenied,
                _ => panic!("unknown synthetic background source"),
            };
            let session = fixture::session(source).expect("invented background service");
            std::process::exit(beyond_gate_cli::run_with_session_input(
                cli_arguments,
                &beyond_gate_cli::LiveReads,
                &session,
                &mut io::empty(),
                &mut io::stdout().lock(),
                &mut io::stderr().lock(),
            ));
        }
        if let Some(name) = scenario.strip_prefix("monster-") {
            use beyond_gate_core::monster::fixture::{self, Scenario};
            let source = match name {
                "normal" => Scenario::Normal,
                "empty" => Scenario::Empty,
                _ => panic!("unknown synthetic monster source"),
            };
            let session = fixture::session(source).expect("invented monster service");
            std::process::exit(beyond_gate_cli::run_with_session_input(
                cli_arguments,
                &beyond_gate_cli::LiveReads,
                &session,
                &mut io::empty(),
                &mut io::stdout().lock(),
                &mut io::stderr().lock(),
            ));
        }
        if let Some(name) = scenario.strip_prefix("equipment-") {
            use beyond_gate_core::item_catalog::fixture::{self, Scenario};
            let source = match name {
                "normal" | "roundtrip" | "homebrew-roundtrip" => Scenario::Normal,
                "html" => Scenario::HtmlInline,
                "magic-only" => Scenario::MagicOnly,
                "empty" => Scenario::Empty,
                "rejected" => Scenario::Rejected,
                "expired" => Scenario::Expired,
                "bad-filter" => Scenario::BadFilterMetadata,
                "malformed" => Scenario::Malformed,
                "incomplete" => Scenario::Incomplete,
                "duplicate" => Scenario::Duplicate,
                "unsupported" => Scenario::Unsupported,
                "oversized" => Scenario::Oversized,
                "detail-identity" => Scenario::DetailIdentity,
                "detail-challenge" => Scenario::DetailChallenge,
                "detail-unsafe" => Scenario::DetailUnsafe,
                "detail-layout" => Scenario::DetailLayout,
                "detail-result-oversized" => Scenario::DetailResultOversized,
                "denied" => Scenario::Denied,
                _ => panic!("unknown synthetic equipment source"),
            };
            let session = fixture::session(source).expect("invented item service");
            if matches!(name, "roundtrip" | "homebrew-roundtrip") {
                let mut listed = Vec::new();
                let mut errors = Vec::new();
                let list = if name == "homebrew-roundtrip" {
                    vec![
                        "beyond-gate",
                        "magic-item",
                        "list",
                        "--homebrew",
                        "only",
                        "-o",
                        "json",
                    ]
                } else {
                    vec!["beyond-gate", "equipment", "list", "-o", "json"]
                };
                let code = beyond_gate_cli::run_with_session_input(
                    list,
                    &beyond_gate_cli::LiveReads,
                    &session,
                    &mut io::empty(),
                    &mut listed,
                    &mut errors,
                );
                assert_eq!(code, 0, "synthetic list-to-show setup failed");
                assert!(errors.is_empty());
                let listed: Value = serde_json::from_slice(&listed).expect("listed identities");
                assert_eq!(
                    listed["entries"][0]["id"],
                    if name == "homebrew-roundtrip" {
                        "900101"
                    } else {
                        "900001"
                    }
                );
            }
            let code = beyond_gate_cli::run_with_session_input(
                cli_arguments,
                &beyond_gate_cli::LiveReads,
                &session,
                &mut io::empty(),
                &mut io::stdout().lock(),
                &mut io::stderr().lock(),
            );
            drop(session);
            std::process::exit(code);
        }
        if let Some(name) = scenario.strip_prefix("feat-") {
            use beyond_gate_core::feat::fixture::{self, Scenario};
            let source = match name {
                "normal" => Scenario::Normal,
                "empty" => Scenario::Empty,
                "denied" => Scenario::Denied,
                _ => panic!("unknown synthetic feat source"),
            };
            let session = fixture::session(source).expect("invented feat service");
            std::process::exit(beyond_gate_cli::run_with_session_input(
                cli_arguments,
                &beyond_gate_cli::LiveReads,
                &session,
                &mut io::empty(),
                &mut io::stdout().lock(),
                &mut io::stderr().lock(),
            ));
        }
        if let Some(name) = scenario.strip_prefix("spell-") {
            use beyond_gate_core::spell::fixture::{self, Scenario};
            let source = match name {
                "next" => Scenario::Next,
                "empty" => Scenario::Empty,
                "denied" => Scenario::Denied,
                "normal" => Scenario::Normal,
                _ => panic!("unknown synthetic spell source"),
            };
            let session = fixture::session(source).expect("invented spell service");
            std::process::exit(beyond_gate_cli::run_with_session_input(
                cli_arguments,
                &beyond_gate_cli::LiveReads,
                &session,
                &mut io::empty(),
                &mut io::stdout().lock(),
                &mut io::stderr().lock(),
            ));
        }
        std::process::exit(beyond_gate_cli::run(
            cli_arguments,
            &Fixtures { scenario },
            &mut io::stdout().lock(),
            &mut io::stderr().lock(),
        ));
    }
    import_process::check();
    list_contracts();
    local_name_filter_contracts();
    local_name_filter_source_contracts();
    species_contracts();
    html_extension_contracts();
    spell_contracts();
    feat_contracts();
    equipment_contracts();
    magic_item_contracts();
    item_search_contracts();
    paginated_list_contracts();
    readable_output_contracts();
    linked_html_contracts();
    section_contracts();
    output_failures();
}

/// Checks all website list filters and retained searches through the parser and core.
fn item_search_contracts() {
    let equipment = [
        "equipment",
        "list",
        "--name",
        "Invented dagger",
        "--cost-min",
        "2",
        "--cost-max",
        "2",
        "--weight-min",
        "2",
        "--weight-max",
        "2",
        "--source-id",
        "44",
        "--source-category-id",
        "1",
        "-o",
        "json",
    ];
    let value = read_json(&run("equipment-normal", &equipment));
    assert_eq!(value["entries"][0]["cost"], "2 GP");
    assert_eq!(value["entries"][0]["name"], "Invented dagger");
    assert_eq!(
        value["filters"],
        json!({"name":"Invented dagger","cost_min":2.0,"cost_max":2.0,"weight_min":2.0,"weight_max":2.0,"source_ids":[44],"source_category_ids":[1]})
    );
    let mut search = equipment;
    search[1] = "search";
    assert_eq!(value, read_json(&run("equipment-normal", &search)));
    let query: std::collections::BTreeSet<_> = value["source_url"]
        .as_str()
        .expect("website URL")
        .split_once('?')
        .expect("query")
        .1
        .split('&')
        .collect();
    assert_eq!(
        query,
        [
            "page=1",
            "filter-search=Invented+dagger",
            "filter-cost-min=2",
            "filter-cost-max=2",
            "filter-weight-min=2",
            "filter-weight-max=2",
            "filter-source=44",
            "filter-source-category=1"
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(value["pagination"]["next_page"], 2);
    assert!(value.to_string().find("Excluded").is_none());
    let magic = [
        "magic-item",
        "list",
        "--name",
        "Invented dagger",
        "--type-id",
        "9",
        "--rarity-id",
        "2",
        "--rarity-id",
        "3",
        "--tag-id",
        "7",
        "--magic-bonus",
        "1",
        "--effect-type-id",
        "1",
        "--effect-subtype-id",
        "312",
        "--weapon-subtype-id",
        "9",
        "--armor-subtype-id",
        "1",
        "--condition-id",
        "1",
        "--attached-spell-id",
        "2618844",
        "--source-id",
        "44",
        "--source-category-id",
        "1",
        "--attunement",
        "yes",
        "--charges",
        "yes",
        "--partnered-content",
        "any",
        "-o",
        "json",
    ];
    let value = read_json(&run("equipment-normal", &magic));
    assert_eq!(value["entries"][0]["type"], "Weapon");
    assert_eq!(
        value["filters"],
        json!({
            "homebrew": "exclude",
            "name": "Invented dagger",
            "type_ids": [9],
            "rarity_ids": [2, 3],
            "tag_ids": [7],
            "magic_bonuses": [1],
            "effect_type_id": 1,
            "effect_subtype_id": 312,
            "weapon_subtype_ids": [9],
            "armor_subtype_ids": [1],
            "condition_ids": [1],
            "attached_spell_ids": [2618844],
            "source_ids": [44],
            "source_category_ids": [1],
            "attunement": "yes",
            "charges": "yes",
            "partnered_content": "any"
        })
    );
    let query: std::collections::BTreeSet<_> = value["source_url"]
        .as_str()
        .expect("website URL")
        .split_once('?')
        .expect("website query")
        .1
        .split('&')
        .collect();
    assert_eq!(
        query,
        [
            "page=1",
            "filter-search=Invented+dagger",
            "filter-type=9",
            "filter-rarity=2",
            "filter-rarity=3",
            "filter-tags=7",
            "filter-magic-bonus=1",
            "filter-effect-type=1",
            "filter-effect-subtype=312",
            "filter-weapon-subtypes=9",
            "filter-armor-subtypes=1",
            "filter-conditions=1",
            "filter-attached-spells=2618844",
            "filter-source=44",
            "filter-source-category=1",
            "filter-requires-attunement=t",
            "filter-has-charges=t",
            "filter-partnered-content=",
        ]
        .into_iter()
        .collect()
    );
    for resource in ["equipment", "magic-item"] {
        let listed = read_json(&run(
            "equipment-normal",
            &[resource, "list", "--page", "2", "-o", "json"],
        ));
        assert_eq!(listed["entries"][0]["id"], "900002");
        assert_eq!(listed["pagination"]["page"], 2);
        assert_eq!(listed["pagination"]["next_page"], Value::Null);
        let invalid = vec![resource, "show", "900002"];
        if resource == "equipment" {
            failure(
                run("equipment-normal", &invalid),
                1,
                "last list/search result",
            );
        } else {
            failure(
                run("equipment-normal", &invalid),
                1,
                "ID not found on the lookup page",
            );
        }
        let empty = read_json(&run("equipment-empty", &[resource, "search", "-o", "json"]));
        assert_eq!(empty["entries"], json!([]));
        assert!(empty["filters"].is_object());
        let next = read_json(&run(
            "equipment-normal",
            &[resource, "search", "--page", "2", "-o", "json"],
        ));
        assert_eq!(next["entries"][0]["id"], "900002");
        let tsv = run("equipment-normal", &[resource, "search", "-o", "tsv"]);
        assert!(tsv.status.success());
        assert_eq!(
            String::from_utf8(tsv.stdout).expect("TSV").lines().count(),
            2
        );
        for scenario in [
            "denied",
            "rejected",
            "expired",
            "malformed",
            "incomplete",
            "duplicate",
            "unsupported",
            "oversized",
        ] {
            for action in ["list", "search"] {
                let output = run(
                    &format!("equipment-{scenario}"),
                    &[resource, action, "-o", "json"],
                );
                assert_eq!(output.status.code(), Some(1), "{scenario}");
                assert!(output.stdout.is_empty(), "{scenario}");
                assert!(!output.stderr.is_empty(), "{scenario}");
            }
        }
    }
    failure(
        run(
            "equipment-normal",
            &["equipment", "search", "--cost-min", "3", "--cost-max", "2"],
        ),
        2,
        "invalid item search input",
    );
    failure(
        run(
            "equipment-normal",
            &["magic-item", "search", "--effect-subtype-id", "312"],
        ),
        2,
        "invalid item search input",
    );
    failure(
        run(
            "equipment-normal",
            &[
                "magic-item",
                "search",
                "--effect-type-id",
                "1",
                "--effect-subtype-id",
                "51",
            ],
        ),
        2,
        "invalid item search input",
    );
    failure(
        run(
            "equipment-bad-filter",
            &["equipment", "search", "--source-id", "44"],
        ),
        1,
        "incomplete",
    );
}
