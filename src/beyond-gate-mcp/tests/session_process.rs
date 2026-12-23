//! Self-spawning CLI/MCP parity checks with actual shared synthetic session exchanges.
//!
//! Fixture selectors belong only to this test executable, never product commands.

use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Output, Stdio},
    sync::mpsc,
    time::Duration,
};

use beyond_gate_core::auth::session::fixture::{self, Scenario};
use beyond_gate_core::{
    auth::session::Session, background::fixture as background_fixture,
    character_campaign::fixture as character_campaign_fixture,
    class_catalog::fixture as class_fixture, library::fixture as library_fixture,
    monster::fixture as monster_fixture, species::fixture as species_fixture,
};
use rmcp::{ServiceExt, transport::stdio};
use serde_json::{Value, json};

/// Maps fixed non-secret test labels to compiled invented scenarios.
fn scenario(name: &str) -> Scenario {
    match name {
        "absent" => Scenario::Absent,
        "rejected" => Scenario::Rejected,
        "expired" => Scenario::Expired,
        "invalid" => Scenario::Invalid,
        "profile" => Scenario::UnknownProfile,
        "locked" => Scenario::Locked,
        "unavailable" => Scenario::Unavailable,
        "ambiguous" => Scenario::Ambiguous,
        "malformed" => Scenario::Malformed,
        "rate-limited" => Scenario::RateLimited,
        "waiting" => Scenario::Waiting,
        "valid" => Scenario::Valid,
        _ => panic!("unknown synthetic scenario"),
    }
}

/// Selects fixed invented source cases only in this self-spawning test executable.
fn session(name: &str) -> Session {
    stored_session(name.strip_prefix("process-").unwrap_or(name))
        .with_environment_value(std::env::var_os("BEYOND_GATE_COBALT_SESSION"))
}

/// Builds existing mock services independently of the selected credential source.
fn stored_session(name: &str) -> Session {
    if let Some(name) = name.strip_prefix("equipment-") {
        use beyond_gate_core::item_catalog::fixture::{self, Scenario};
        let scenario = match name {
            "normal" | "roundtrip" | "homebrew-roundtrip" => Scenario::Normal,
            "empty" => Scenario::Empty,
            "magic-only" => Scenario::MagicOnly,
            "equipment-only" => Scenario::EquipmentOnly,
            "bad-filter" => Scenario::BadFilterMetadata,
            "denied" => Scenario::Denied,
            "rejected" => Scenario::Rejected,
            "expired" => Scenario::Expired,
            "malformed" => Scenario::Malformed,
            "ignored-page" => Scenario::IgnoredPage,
            "incomplete" => Scenario::Incomplete,
            "duplicate" => Scenario::Duplicate,
            "invalid-source" => Scenario::InvalidSource,
            "bad-magic" => Scenario::BadMagic,
            "unsupported" => Scenario::Unsupported,
            "oversized" => Scenario::Oversized,
            "detail-identity" => Scenario::DetailIdentity,
            "detail-challenge" => Scenario::DetailChallenge,
            "detail-unsafe" => Scenario::DetailUnsafe,
            "detail-layout" => Scenario::DetailLayout,
            "detail-result-oversized" => Scenario::DetailResultOversized,
            "waiting" => Scenario::Waiting,
            _ => panic!("unknown synthetic item scenario"),
        };
        return fixture::session(scenario).expect("invented item service");
    }
    if let Some(name) = name.strip_prefix("feat-") {
        use beyond_gate_core::feat::fixture::{self, Scenario};
        let scenario = match name {
            "normal" => Scenario::Normal,
            "empty" => Scenario::Empty,
            "denied" => Scenario::Denied,
            "rejected" => Scenario::Rejected,
            "expired" => Scenario::Expired,
            "malformed" => Scenario::Malformed,
            "incomplete" => Scenario::Incomplete,
            "duplicate" => Scenario::Duplicate,
            "invalid-source" => Scenario::InvalidSource,
            "unsupported" => Scenario::Unsupported,
            "oversized" => Scenario::Oversized,
            "waiting" => Scenario::Waiting,
            _ => panic!("unknown synthetic feat scenario"),
        };
        return fixture::session(scenario).expect("invented feat service");
    }
    if let Some(name) = name.strip_prefix("spell-") {
        use beyond_gate_core::spell::fixture::{self, Scenario};
        let scenario = match name {
            "normal" => Scenario::Normal,
            "next" => Scenario::Next,
            "missing-next-href" => Scenario::MissingNextHref,
            "empty" => Scenario::Empty,
            "denied" => Scenario::Denied,
            "rejected" => Scenario::Rejected,
            "expired" => Scenario::Expired,
            "missing" => Scenario::Missing,
            "malformed" => Scenario::Malformed,
            "incomplete" => Scenario::Incomplete,
            "duplicate" => Scenario::Duplicate,
            "limit" => Scenario::TooManyRecords,
            "oversized" => Scenario::Oversized,
            "unsupported" => Scenario::Unsupported,
            "wrong-identity" => Scenario::WrongIdentity,
            "wrong-canonical" => Scenario::WrongCanonical,
            "missing-markers" => Scenario::MissingMarkers,
            "unsafe-detail" => Scenario::UnsafeDetail,
            "waiting" => Scenario::Waiting,
            "redirect" => Scenario::Redirect,
            _ => panic!("unknown synthetic spell scenario"),
        };
        return fixture::session(scenario).expect("invented spell service");
    }
    let species_source = match name {
        "species-normal" => Some(species_fixture::Scenario::Normal),
        "species-empty" => Some(species_fixture::Scenario::Empty),
        "species-denied" => Some(species_fixture::Scenario::Denied),
        "species-rejected" => Some(species_fixture::Scenario::Rejected),
        "species-expired" => Some(species_fixture::Scenario::Expired),
        "species-malformed" => Some(species_fixture::Scenario::Malformed),
        "species-incomplete" => Some(species_fixture::Scenario::Incomplete),
        "species-unsupported" => Some(species_fixture::Scenario::Unsupported),
        "species-duplicate" => Some(species_fixture::Scenario::Duplicate),
        "species-limit" => Some(species_fixture::Scenario::TooManyRecords),
        "species-oversized" => Some(species_fixture::Scenario::Oversized),
        "species-waiting" => Some(species_fixture::Scenario::Waiting),
        _ => None,
    };
    if let Some(source) = species_source {
        return species_fixture::session(source).expect("invented species service");
    }
    let background_source = match name {
        "background-normal" => Some(background_fixture::Scenario::Normal),
        "background-empty" => Some(background_fixture::Scenario::Empty),
        "background-denied" => Some(background_fixture::Scenario::Denied),
        "background-rejected" => Some(background_fixture::Scenario::Rejected),
        "background-expired" => Some(background_fixture::Scenario::Expired),
        "background-malformed" => Some(background_fixture::Scenario::Malformed),
        "background-incomplete" => Some(background_fixture::Scenario::Incomplete),
        "background-duplicate" => Some(background_fixture::Scenario::Duplicate),
        "background-invalid-source" => Some(background_fixture::Scenario::InvalidSource),
        "background-unsupported" => Some(background_fixture::Scenario::Unsupported),
        "background-oversized" => Some(background_fixture::Scenario::Oversized),
        "background-waiting" => Some(background_fixture::Scenario::Waiting),
        "background-wide-table" => Some(background_fixture::Scenario::WideTable),
        _ => None,
    };
    if let Some(source) = background_source {
        return background_fixture::session(source).expect("invented background services");
    }
    let monster_source = match name {
        "monster-normal" => Some(monster_fixture::Scenario::Normal),
        "monster-empty" => Some(monster_fixture::Scenario::Empty),
        "monster-denied" => Some(monster_fixture::Scenario::Denied),
        "monster-rejected" => Some(monster_fixture::Scenario::Rejected),
        "monster-expired" => Some(monster_fixture::Scenario::Expired),
        "monster-denied-code" => Some(monster_fixture::Scenario::DeniedCode),
        "monster-code-two" => Some(monster_fixture::Scenario::CodeTwo),
        "monster-code-three" => Some(monster_fixture::Scenario::CodeThree),
        "monster-mixed" => Some(monster_fixture::Scenario::MixedAccess),
        "monster-missing-access" => Some(monster_fixture::Scenario::MissingAccess),
        "monster-malformed" => Some(monster_fixture::Scenario::Malformed),
        "monster-incomplete" => Some(monster_fixture::Scenario::Incomplete),
        "monster-changed" => Some(monster_fixture::Scenario::ChangedIdentity),
        "monster-config-denied" => Some(monster_fixture::Scenario::ConfigurationDenied),
        "monster-invalid-config" => Some(monster_fixture::Scenario::InvalidConfiguration),
        "monster-oversized" => Some(monster_fixture::Scenario::Oversized),
        "monster-waiting" => Some(monster_fixture::Scenario::Waiting),
        "monster-wide-table" => Some(monster_fixture::Scenario::WideTable),
        _ => None,
    };
    if let Some(source) = monster_source {
        return monster_fixture::session(source).expect("invented monster services");
    }
    let class_source = match name {
        "class-normal" => Some(class_fixture::Scenario::Normal),
        "class-ambiguous" => Some(class_fixture::Scenario::Ambiguous),
        "class-empty" => Some(class_fixture::Scenario::Empty),
        "class-denied" => Some(class_fixture::Scenario::Denied),
        "class-malformed" => Some(class_fixture::Scenario::Malformed),
        "class-incomplete" => Some(class_fixture::Scenario::Incomplete),
        "class-expired" => Some(class_fixture::Scenario::Expired),
        "class-rejected" => Some(class_fixture::Scenario::Rejected),
        "class-waiting" => Some(class_fixture::Scenario::Waiting),
        "class-wide-table" => Some(class_fixture::Scenario::WideTable),
        _ => None,
    };
    if let Some(source) = class_source {
        return class_fixture::session(source).expect("invented class services");
    }
    let character_source = match name {
        "character-normal" => Some(character_campaign_fixture::Scenario::Normal),
        "character-denied-roster" => Some(character_campaign_fixture::Scenario::DeniedRoster),
        "character-incomplete" => Some(character_campaign_fixture::Scenario::IncompleteCharacters),
        "character-malformed-campaigns" => {
            Some(character_campaign_fixture::Scenario::MalformedCampaigns)
        }
        "character-missing-campaign" => Some(character_campaign_fixture::Scenario::MissingCampaign),
        "character-changed" => Some(character_campaign_fixture::Scenario::ChangedCharacter),
        _ => None,
    };
    if let Some(source) = character_source {
        return character_campaign_fixture::session(source).expect("invented source services");
    }
    let source = match name {
        "library-normal" => Some(library_fixture::Scenario::Normal),
        "library-lost" => Some(library_fixture::Scenario::SharingLost),
        "library-empty" => Some(library_fixture::Scenario::Empty),
        "library-absent" => Some(library_fixture::Scenario::Absent),
        "library-rejected" => Some(library_fixture::Scenario::Rejected),
        "library-expired" => Some(library_fixture::Scenario::Expired),
        "library-waiting" => Some(library_fixture::Scenario::Waiting),
        "library-malformed" => Some(library_fixture::Scenario::Malformed),
        "library-incomplete" => Some(library_fixture::Scenario::Incomplete),
        "library-oversized" => Some(library_fixture::Scenario::Oversized),
        "library-denied" => Some(library_fixture::Scenario::Denied),
        "library-rate-limited" => Some(library_fixture::Scenario::RateLimited),
        "library-invalid-config" => Some(library_fixture::Scenario::InvalidConfiguration),
        "library-invalid-title" => Some(library_fixture::Scenario::InvalidTitle),
        "library-hidden-evidence" => Some(library_fixture::Scenario::InvalidHiddenEvidence),
        "library-unmatched-ownership" => Some(library_fixture::Scenario::UnmatchedOwnership),
        "library-outside-web-catalog" => Some(library_fixture::Scenario::OutsideWebCatalog),
        "library-invalid-outside-evidence" => {
            Some(library_fixture::Scenario::InvalidOutsideEvidence)
        }
        "book-redirect" => Some(library_fixture::Scenario::BookRedirect),
        "book-rejected" => Some(library_fixture::Scenario::BookRejected),
        "book-denied" => Some(library_fixture::Scenario::BookDenied),
        "book-preview" => Some(library_fixture::Scenario::BookPreview),
        "book-changed" => Some(library_fixture::Scenario::BookChanged),
        "book-moved" => Some(library_fixture::Scenario::BookMoved),
        "book-malformed" => Some(library_fixture::Scenario::BookMalformed),
        "book-oversized" => Some(library_fixture::Scenario::BookOversized),
        "book-waiting" => Some(library_fixture::Scenario::BookWaiting),
        "book-wrong-media" => Some(library_fixture::Scenario::BookWrongMedia),
        _ => None,
    };
    match source {
        Some(source) => library_fixture::session(source).expect("invented library services"),
        None => fixture::session(scenario(name)).expect("invented auth service"),
    }
}

/// Runs source parity with explicit JSON for shows unless another format is selected.
fn cli(name: &str, arguments: &[&str]) -> Output {
    let mut arguments = arguments.to_vec();
    if arguments.get(1) == Some(&"show")
        && !arguments
            .iter()
            .any(|value| matches!(*value, "-o" | "--output" | "--format"))
    {
        arguments.extend(["--output", "json"]);
    }
    let mut command = Command::new(std::env::current_exe().expect("test executable"));
    command.args(["--cli-child", name]).args(arguments);
    process_environment(&mut command, name);
    command.output().expect("CLI child")
}

/// Supplies invented environment material only to explicitly selected test children.
fn process_environment(command: &mut Command, name: &str) {
    command.env_remove("BEYOND_GATE_COBALT_SESSION");
    if name.starts_with("process-") {
        command.env("BEYOND_GATE_COBALT_SESSION", "invented-process-cookie");
    }
}

/// Exchanges protocol messages with the actual rmcp stdio server until validation completes.
fn mcp(name: &str, arguments: Value, cancel: bool) -> (Output, Vec<Value>) {
    mcp_tool(name, "auth_validate", arguments, cancel)
}

/// Calls an actual registered tool while preserving protocol-only stdout and bounded waits.
fn mcp_tool(name: &str, tool: &str, arguments: Value, cancel: bool) -> (Output, Vec<Value>) {
    let mut command = Command::new(std::env::current_exe().expect("test executable"));
    command.args(["--mcp-child", name]);
    process_environment(&mut command, name);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("MCP child");
    let mut stdin = child.stdin.take().expect("stdin");
    let reader = BufReader::new(child.stdout.take().expect("stdout"));
    let (send, receive) = mpsc::channel();
    let reader_worker = std::thread::spawn(move || {
        for line in reader.lines() {
            let message: Value = serde_json::from_str(&line.expect("protocol output"))
                .expect("protocol-only stdout");
            if send.send(message).is_err() {
                break;
            }
        }
    });
    for message in [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
            "protocolVersion":"2026-07-28","capabilities":{},
            "clientInfo":{"name":"session-fixture","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}),
    ] {
        writeln!(stdin, "{message}").expect("protocol input");
    }
    let call = json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{
        "name":tool,"arguments":arguments}});
    if matches!(name, "equipment-roundtrip" | "equipment-homebrew-roundtrip") {
        let (tool, arguments) = if name == "equipment-homebrew-roundtrip" {
            ("magic_item_list", json!({"homebrew":"only"}))
        } else {
            ("equipment_list", json!({}))
        };
        writeln!(stdin, "{}", json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":tool,"arguments":arguments}})).expect("list protocol input");
    } else {
        writeln!(stdin, "{call}").expect("tool protocol input");
    }
    if cancel {
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":3}})
        )
        .expect("cancel notification");
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":4,"method":"tools/list","params":{}})
        )
        .expect("post-cancel request");
    }
    stdin.flush().expect("flush");
    let mut messages = Vec::new();
    loop {
        let message = match receive.recv_timeout(Duration::from_secs(10)) {
            Ok(message) => message,
            Err(error) => {
                child.kill().expect("stop this stalled test child");
                let output = child.wait_with_output().expect("reap test child");
                panic!(
                    "bounded MCP response wait failed ({name}/{tool}): {error}; {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        };
        if matches!(name, "equipment-roundtrip" | "equipment-homebrew-roundtrip")
            && message["id"] == 5
        {
            assert_eq!(message["result"]["isError"], false);
            let listed: Value = serde_json::from_str(
                message["result"]["content"][0]["text"]
                    .as_str()
                    .expect("list text"),
            )
            .expect("list JSON");
            assert_eq!(
                listed["entries"][0]["id"],
                if name == "equipment-homebrew-roundtrip" {
                    "900101"
                } else {
                    "900001"
                }
            );
            writeln!(stdin, "{call}").expect("numeric show protocol input");
            stdin.flush().expect("flush numeric show");
        }
        let done = message["id"] == if cancel { 4 } else { 3 };
        messages.push(message);
        if done {
            break;
        }
    }
    drop(stdin);
    loop {
        match receive.recv_timeout(Duration::from_secs(10)) {
            Ok(message) => messages.push(message),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(error) => {
                child.kill().expect("stop this stalled test child");
                child.wait().expect("reap test child");
                panic!("bounded MCP EOF wait failed ({name}/{tool}): {error}");
            }
        }
    }
    reader_worker.join().expect("protocol reader");
    let output = child.wait_with_output().expect("MCP EOF");
    (output, messages)
}

/// Repeats actual adapter reads through environment selection rather than saved input.
fn process_input_contracts() {
    for (name, tool, input, args) in [
        (
            "process-valid",
            "auth_validate",
            json!({}),
            vec!["auth", "validate"],
        ),
        (
            "process-character-normal",
            "character_list",
            json!({}),
            vec!["character", "list", "-o", "json"],
        ),
        (
            "process-character-normal",
            "character_show",
            json!({"id":"42"}),
            vec!["character", "show", "42"],
        ),
        (
            "process-character-normal",
            "campaign_list",
            json!({}),
            vec!["campaign", "list", "-o", "json"],
        ),
        (
            "process-character-normal",
            "campaign_show",
            json!({"id":"8"}),
            vec!["campaign", "show", "8"],
        ),
        (
            "process-library-normal",
            "book_list",
            json!({}),
            vec!["book", "list", "-o", "json"],
        ),
        (
            "process-library-normal",
            "book_outline",
            json!({"book_id":"1"}),
            vec!["book", "outline", "1", "-o", "json"],
        ),
        (
            "process-species-normal",
            "species_list",
            json!({}),
            vec!["species", "list", "-o", "json"],
        ),
        (
            "process-equipment-normal",
            "equipment_list",
            json!({}),
            vec!["equipment", "list", "-o", "json"],
        ),
        (
            "process-equipment-normal",
            "magic_item_list",
            json!({}),
            vec!["magic-item", "list", "-o", "json"],
        ),
        (
            "process-class-normal",
            "class_list",
            json!({}),
            vec!["class", "list", "-o", "json"],
        ),
        (
            "process-monster-normal",
            "monster_list",
            json!({}),
            vec!["monster", "list", "-o", "json"],
        ),
        (
            "process-background-normal",
            "background_list",
            json!({}),
            vec!["background", "list", "-o", "json"],
        ),
        (
            "process-feat-normal",
            "feat_list",
            json!({}),
            vec!["feat", "list", "-o", "json"],
        ),
        (
            "process-spell-normal",
            "spell_list",
            json!({}),
            vec!["spell", "list", "-o", "json"],
        ),
    ] {
        let output = cli(name, &args);
        assert!(
            output.status.success(),
            "process CLI {tool}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let cli_value: Value = serde_json::from_slice(&output.stdout).expect("CLI JSON");
        let (output, messages) = mcp_tool(name, tool, input, false);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("result")["result"];
        assert_eq!(result["isError"], false, "process MCP {tool}: {result}");
        let mcp_value: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().expect("JSON text"))
                .expect("MCP JSON");
        assert_eq!(cli_value, mcp_value, "process source parity: {tool}");
    }
}

/// Checks real process success/failure, strict empty inputs, and equal adapter results.
fn contracts() {
    for (name, category) in [
        ("valid", None),
        ("absent", Some("session_absent")),
        ("rejected", Some("session_rejected")),
        ("expired", Some("session_expired")),
        ("invalid", Some("invalid_material")),
        ("profile", Some("unsupported_contract")),
        ("locked", Some("storage_access")),
        ("unavailable", Some("storage_unavailable")),
        ("ambiguous", Some("ambiguous_entry")),
        ("malformed", Some("validation_unavailable")),
        ("rate-limited", Some("validation_unavailable")),
    ] {
        let cli = cli(name, &["auth", "validate"]);
        let (output, messages) = mcp(name, json!({}), false);
        assert!(output.status.success());
        assert!(
            output.stderr.is_empty(),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result = &messages
            .iter()
            .find(|value| value["id"] == 3)
            .expect("result")["result"];
        let text = result["content"][0]["text"].as_str().expect("result text");
        if let Some(category) = category {
            assert_eq!(cli.status.code(), Some(1));
            assert!(cli.stdout.is_empty());
            assert_eq!(result["isError"], true);
            assert!(text.starts_with(category));
            assert_eq!(
                String::from_utf8_lossy(&cli.stderr).trim(),
                format!("error: {text}")
            );
        } else {
            assert!(
                cli.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&cli.stderr)
            );
            assert!(cli.stderr.is_empty());
            let data: Value = serde_json::from_str(text).expect("MCP safe data");
            assert_eq!(
                data,
                serde_json::from_slice::<Value>(&cli.stdout).expect("CLI data")
            );
            assert_eq!(
                data,
                json!({"validation":"service_validated","expiry":"unknown","bearer_expiry":"future"})
            );
        }
        for private in ["invented-session", "invented-private", "c3ludGhldGlj"] {
            assert!(!text.contains(private));
            assert!(!String::from_utf8_lossy(&cli.stderr).contains(private));
            assert!(!String::from_utf8_lossy(&cli.stdout).contains(private));
        }
    }
    let (_, messages) = mcp("valid", json!({"unexpected":true}), false);
    assert_eq!(
        messages
            .iter()
            .find(|value| value["id"] == 3)
            .expect("input rejected")["result"]["isError"],
        true
    );
    let listed = &messages
        .iter()
        .find(|value| value["id"] == 2)
        .expect("list")["result"]["tools"];
    let tool = listed
        .as_array()
        .expect("tools")
        .iter()
        .find(|tool| tool["name"] == "auth_validate")
        .expect("auth tool");
    assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    assert!(
        tool["inputSchema"]["properties"]
            .as_object()
            .is_none_or(|properties| properties.is_empty())
    );
    assert_eq!(
        cli("valid", &["auth", "validate", "--cookie", "invented"])
            .status
            .code(),
        Some(2)
    );
    let logout = cli("valid", &["auth", "logout"]);
    assert!(logout.status.success());
    assert!(
        String::from_utf8_lossy(&logout.stdout).contains("Upstream revocation is not implemented")
    );
    let (output, messages) = mcp("waiting", json!({}), true);
    assert!(output.status.success());
    assert!(
        output.stderr.is_empty(),
        "waiting: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    if let Some(message) = messages.iter().find(|value| value["id"] == 3) {
        assert_eq!(message["result"]["isError"], true);
        assert_eq!(message["result"]["content"][0]["text"], "cancelled");
    }
    assert!(
        messages
            .iter()
            .any(|value| value["id"] == 4 && value["result"]["tools"].is_array())
    );
}

/// Checks library transport, complete output, evidence parity, strict inputs, and error streams.
fn library_contracts() {
    for name in [
        "library-normal",
        "library-lost",
        "library-empty",
        "library-absent",
        "library-rejected",
        "library-expired",
        "library-malformed",
        "library-incomplete",
        "library-oversized",
        "library-denied",
        "library-rate-limited",
        "library-invalid-config",
        "library-invalid-title",
        "library-hidden-evidence",
        "library-unmatched-ownership",
        "library-outside-web-catalog",
        "library-invalid-outside-evidence",
    ] {
        let cli = cli(name, &["book", "list", "--format", "json"]);
        let (output, messages) = mcp_tool(name, "book_list", json!({}), false);
        assert!(output.status.success());
        assert!(
            output.stderr.is_empty(),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("library result")["result"];
        let text = result["content"][0]["text"]
            .as_str()
            .expect("library result text");
        if matches!(
            name,
            "library-normal" | "library-lost" | "library-empty" | "library-outside-web-catalog"
        ) {
            assert!(
                cli.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&cli.stderr)
            );
            assert!(cli.stderr.is_empty());
            let data: Value = serde_json::from_str(text).expect("MCP complete data");
            assert_eq!(
                data,
                serde_json::from_slice::<Value>(&cli.stdout).expect("CLI complete data")
            );
            match name {
                "library-normal" | "library-outside-web-catalog" => {
                    assert_eq!(data.as_array().expect("books").len(), 5);
                    assert_eq!(data[0]["title"], "Invented volume 1");
                    assert!(
                        data.as_array()
                            .expect("books")
                            .iter()
                            .all(|book| !matches!(book["id"].as_str(), Some("6" | "7" | "8")))
                    );
                    assert_eq!(data[0]["access"], "purchased");
                    assert_eq!(data[1]["access"], "shared");
                    assert_eq!(data[2]["access"], "purchased_and_shared");
                    assert_eq!(data[3]["access"], "unknown");
                    assert_eq!(data[4]["access"], "unknown");
                    assert_eq!(
                        data[1]["evidence"],
                        json!([{"kind":"shared_with_account","state":"granted"}])
                    );
                }
                "library-lost" => {
                    assert_eq!(data[0]["access"], "purchased");
                    assert_eq!(data[1]["access"], "unknown");
                }
                _ => assert_eq!(data, json!([])),
            }
        } else {
            assert_eq!(cli.status.code(), Some(1));
            assert!(cli.stdout.is_empty());
            assert_eq!(result["isError"], true);
            if name == "library-unmatched-ownership" {
                assert_eq!(text, "Library ownership has no matching source metadata.");
            }
            if name == "library-invalid-outside-evidence" {
                assert_eq!(text, "Library access evidence is invalid.");
            }
            assert_eq!(
                String::from_utf8_lossy(&cli.stderr).trim(),
                format!("error: {text}")
            );
        }
        for private in ["invented-session", "invented-private", "c3ludGhldGlj"] {
            assert!(!text.contains(private));
            assert!(!String::from_utf8_lossy(&cli.stderr).contains(private));
        }
    }
    let table = cli("library-normal", &["book", "list", "--format", "tsv"]);
    assert!(table.status.success());
    assert!(table.stderr.is_empty());
    let table = String::from_utf8_lossy(&table.stdout);
    assert!(table.starts_with("id\ttitle\taccess\tsource_url\n"));
    assert!(table.contains(
        "2\tInvented volume 2\tshared\thttps://www.dndbeyond.com/sources/dnd/invented-2"
    ));
    let table = cli("library-normal", &["book", "list"]);
    assert!(table.status.success());
    assert!(!table.stdout.contains(&b'\t'));
    assert_eq!(
        String::from_utf8_lossy(&table.stdout)
            .lines()
            .next()
            .expect("table header")
            .split_whitespace()
            .collect::<Vec<_>>(),
        ["id", "title", "access", "source_url"]
    );
    let (output, messages) = mcp_tool(
        "library-normal",
        "book_list",
        json!({"url":"https://foreign.invalid"}),
        false,
    );
    assert!(output.status.success());
    assert_eq!(
        messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("input failure")["result"]["isError"],
        true
    );
    let (output, messages) = mcp_tool("library-waiting", "book_list", json!({}), true);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    if let Some(message) = messages.iter().find(|message| message["id"] == 3) {
        assert_eq!(message["result"]["isError"], true);
        assert_eq!(message["result"]["content"][0]["text"], "cancelled");
    }
}

/// Extracts one actual tool result, checking process streams before interpreting its data.
fn tool_result(output: &Output, messages: &[Value]) -> Value {
    assert!(output.status.success());
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    messages
        .iter()
        .find(|message| message["id"] == 3)
        .expect("tool result")["result"]
        .clone()
}

/// Checks real CLI/MCP source parsing, bounded continuation, access loss, and safe failures.
fn book_contracts(process_input: bool) {
    let run_cli = |name: &str, args: &[&str]| {
        let name = if process_input {
            format!("process-{name}")
        } else {
            name.to_owned()
        };
        self::cli(&name, args)
    };
    let run_mcp = |name: &str, tool: &str, input: Value, cancel: bool| {
        let name = if process_input {
            format!("process-{name}")
        } else {
            name.to_owned()
        };
        self::mcp_tool(&name, tool, input, cancel)
    };
    let arguments = ["book", "outline", "1", "--format", "json"];
    let outline = run_cli("library-normal", &arguments);
    assert!(
        outline.status.success(),
        "{}",
        String::from_utf8_lossy(&outline.stderr)
    );
    assert!(outline.stderr.is_empty());
    let outline: Value = serde_json::from_slice(&outline.stdout).expect("CLI outline");
    let (output, messages) = run_mcp(
        "library-normal",
        "book_outline",
        json!({"book_id":"1"}),
        false,
    );
    let result = tool_result(&output, &messages);
    assert_eq!(
        serde_json::from_str::<Value>(result["content"][0]["text"].as_str().expect("text"))
            .expect("MCP outline"),
        outline
    );
    let id = outline["entries"][1]["id"]
        .as_str()
        .expect("opaque section ID");
    assert_eq!(outline["entries"].as_array().expect("entries").len(), 3);
    let mut token: Option<String> = None;
    let mut complete_text = String::new();
    for index in 0..10 {
        let mut arguments = vec!["book", "read", "1", id];
        if let Some(token) = &token {
            arguments.extend(["--continuation", token]);
        }
        let cli = run_cli("library-normal", &arguments);
        assert!(
            cli.status.success(),
            "{}",
            String::from_utf8_lossy(&cli.stderr)
        );
        assert!(cli.stderr.is_empty());
        let cli: Value = serde_json::from_slice(&cli.stdout).expect("CLI section");
        let mut arguments = json!({"book_id":"1","section_id":id});
        if let Some(token) = &token {
            arguments["continuation"] = json!(token);
        }
        let (output, messages) = run_mcp("library-normal", "book_read", arguments, false);
        let result = tool_result(&output, &messages);
        let mcp: Value = serde_json::from_str(result["content"][0]["text"].as_str().expect("text"))
            .expect("MCP section");
        assert_eq!(cli, mcp);
        let text = cli["text"].as_str().expect("section text");
        assert!(text.len() <= 4096);
        complete_text.push_str(text);
        token = cli["next_cursor"].as_str().map(str::to_owned);
        if index == 0 {
            let token = token.as_deref().expect("nonterminal chunk");
            assert!(token.len() <= 16384);
            for name in [
                "book-changed",
                "book-moved",
                "book-denied",
                "book-preview",
                "book-malformed",
            ] {
                let cli = run_cli(name, &["book", "read", "1", id, "--continuation", token]);
                let (output, messages) = run_mcp(
                    name,
                    "book_read",
                    json!({"book_id":"1","section_id":id,"continuation":token}),
                    false,
                );
                let result = tool_result(&output, &messages);
                assert_eq!(cli.status.code(), Some(1));
                assert!(cli.stdout.is_empty());
                assert_eq!(result["isError"], true);
                assert_eq!(
                    String::from_utf8_lossy(&cli.stderr).trim(),
                    format!(
                        "error: {}",
                        result["content"][0]["text"].as_str().expect("safe error")
                    )
                );
            }
        }
        if cli["is_complete"] == true {
            assert!(token.is_none());
            break;
        }
    }
    assert!(
        token.is_none(),
        "explicit bounded continuations must reach a terminal result"
    );
    assert!(complete_text.starts_with("An invented opening\n"));
    assert!(complete_text.contains("An invented sidebar"));
    assert!(!complete_text.contains("Adjacent topic"));
    assert_eq!(
        complete_text,
        format!(
            "An invented opening\n{}\nAn invented sidebar\nA useful invented note.\n",
            "An invented lantern glows \u{754c}. "
                .repeat(240)
                .trim_end()
        )
    );
    for name in [
        "book-redirect",
        "book-rejected",
        "book-oversized",
        "book-wrong-media",
    ] {
        let cli = run_cli(name, &["book", "read", "1", id]);
        let (output, messages) = run_mcp(
            name,
            "book_read",
            json!({"book_id":"1","section_id":id}),
            false,
        );
        let result = tool_result(&output, &messages);
        assert_eq!(cli.status.code(), Some(1));
        assert!(cli.stdout.is_empty());
        assert_eq!(result["isError"], true);
        assert_eq!(
            String::from_utf8_lossy(&cli.stderr).trim(),
            format!(
                "error: {}",
                result["content"][0]["text"].as_str().expect("safe error")
            )
        );
    }
    for arguments in [
        json!({"book_id":"1","unexpected":true}),
        json!({"book_id":"1","section_id":id,"continuation":"bad-token"}),
        json!({"book_id":"1","section_id":id,"continuation":"x".repeat(16385)}),
    ] {
        let (output, messages) = run_mcp("library-normal", "book_read", arguments, false);
        assert_eq!(tool_result(&output, &messages)["isError"], true);
    }
    let table = run_cli(
        "library-normal",
        &["book", "outline", "1", "--format", "tsv", "--no-headers"],
    );
    assert!(table.status.success());
    assert!(!table.stdout.starts_with(b"id\t"));
    assert_eq!(String::from_utf8_lossy(&table.stdout).lines().count(), 3);
    let (output, messages) = run_mcp(
        "book-waiting",
        "book_read",
        json!({"book_id":"1","section_id":id}),
        true,
    );
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    if let Some(message) = messages.iter().find(|message| message["id"] == 3) {
        assert_eq!(message["result"]["isError"], true);
        assert_eq!(message["result"]["content"][0]["text"], "cancelled");
    }
}

/// Checks real CLI/MCP process parity through shared synthetic resource operations.
fn character_campaign_contracts() {
    for (tool, arguments, command) in [
        (
            "character_list",
            json!({}),
            vec!["character", "list", "--output", "json"],
        ),
        (
            "character_show",
            json!({"id":"42"}),
            vec!["character", "show", "42"],
        ),
        (
            "campaign_list",
            json!({}),
            vec!["campaign", "list", "--output", "json"],
        ),
        (
            "campaign_list",
            json!({"active_only":true}),
            vec!["campaign", "list", "--active-only", "--output", "json"],
        ),
        (
            "campaign_show",
            json!({"id":"8"}),
            vec!["campaign", "show", "8"],
        ),
    ] {
        let cli = cli("character-normal", &command);
        assert!(
            cli.status.success(),
            "CLI {tool}: {}",
            String::from_utf8_lossy(&cli.stderr)
        );
        assert!(cli.stderr.is_empty());
        let cli_value: Value = serde_json::from_slice(&cli.stdout).expect("CLI JSON data");

        let (output, messages) = mcp_tool("character-normal", tool, arguments, false);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("tool result")["result"];
        assert_eq!(result["isError"], false, "{tool}: {result}");
        let text = result["content"][0]["text"].as_str().expect("MCP JSON");
        let mcp_value: Value = serde_json::from_str(text).expect("MCP JSON data");
        assert_eq!(mcp_value, cli_value, "{tool} CLI/MCP output differs");
    }

    let (output, messages) = mcp_tool(
        "character-normal",
        "campaign_list",
        json!({"active_only":"yes"}),
        false,
    );
    assert!(output.status.success());
    assert_eq!(
        messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("strict active-only response")["result"]["isError"],
        true
    );
}

/// Rejects padded amplification while preserving complete compact metadata formats.
fn class_table_limit_contracts() {
    for options in [vec![], vec!["--no-headers"], vec!["--format", "table"]] {
        let mut arguments = vec!["class", "list"];
        arguments.extend(options);
        let output = cli("class-wide-table", &arguments);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&output.stderr)
                .contains("Table presentation exceeds the 8388608-byte limit")
        );
    }
    let output = cli("class-wide-table", &["class", "list", "-o", "json"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let rows: Value = serde_json::from_slice(&output.stdout).expect("complete metadata");
    let rows = rows.as_array().expect("metadata list");
    assert_eq!(rows.len(), 1_000);
    assert_eq!(rows.last().expect("long name")["name"], "x".repeat(9_000));
    for options in [
        vec!["--output", "tsv"],
        vec!["--format", "tsv", "--no-headers"],
    ] {
        let mut arguments = vec!["class", "list"];
        arguments.extend(options);
        let output = cli("class-wide-table", &arguments);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(output.stdout.len() < 1024 * 1024);
        let text = String::from_utf8(output.stdout).expect("UTF-8 TSV");
        assert!(text.contains(&"x".repeat(9_000)));
        assert_eq!(
            text.lines().count(),
            if arguments.contains(&"--no-headers") {
                1_000
            } else {
                1_001
            }
        );
    }
}

/// Checks each reviewed metadata workflow through actual CLI and MCP child processes.
fn class_contracts() {
    for (tool, arguments, command) in [
        (
            "class_list",
            json!({}),
            vec!["class", "list", "--output", "json"],
        ),
        (
            "class_list",
            json!({"name":"Fighter"}),
            vec!["class", "list", "--name", "Fighter", "--output", "json"],
        ),
        (
            "class_list",
            json!({"name":"fight"}),
            vec!["class", "list", "-n", "fight", "--output", "json"],
        ),
        (
            "class_show",
            json!({"id":"2190879"}),
            vec!["class", "show", "2190879"],
        ),
        (
            "class_show",
            json!({"id":"10"}),
            vec!["class", "show", "10"],
        ),
        (
            "class_list",
            json!({"kind":"subclass"}),
            vec!["subclass", "list", "--output", "json"],
        ),
        (
            "class_list",
            json!({"kind":"subclass","name":"Champion"}),
            vec!["subclass", "list", "--name", "Champion", "--output", "json"],
        ),
        (
            "class_list",
            json!({"kind":"subclass","class_id":"2190879"}),
            vec![
                "subclass",
                "list",
                "--class-id",
                "2190879",
                "--output",
                "json",
            ],
        ),
        (
            "class_list",
            json!({"kind":"subclass","class_id":"10","name":"Champion"}),
            vec![
                "subclass",
                "list",
                "--class-id",
                "10",
                "--name",
                "Champion",
                "--output",
                "json",
            ],
        ),
        (
            "class_show",
            json!({"kind":"subclass","id":"7001","class_id":"2190879"}),
            vec!["subclass", "show", "7001", "--class-id", "2190879"],
        ),
        (
            "class_show",
            json!({"kind":"subclass","id":"7001"}),
            vec!["subclass", "show", "7001"],
        ),
    ] {
        let cli = cli("class-normal", &command);
        assert!(
            cli.status.success(),
            "{command:?}: {}",
            String::from_utf8_lossy(&cli.stderr)
        );
        assert!(cli.stderr.is_empty());
        let cli_value: Value = serde_json::from_slice(&cli.stdout).expect("CLI metadata");
        let (output, messages) = mcp_tool("class-normal", tool, arguments, false);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("result")["result"];
        assert_eq!(result["isError"], false, "{tool}: {result}");
        let text = result["content"][0]["text"]
            .as_str()
            .expect("metadata JSON");
        assert!(!text.contains("DISCARDED"));
        assert_eq!(
            serde_json::from_str::<Value>(text).expect("JSON metadata"),
            cli_value
        );
        let tools = messages
            .iter()
            .find(|message| message["id"] == 2)
            .expect("tools")["result"]["tools"]
            .as_array()
            .expect("tools");
        for name in ["class_list", "class_show"] {
            let schema = &tools
                .iter()
                .find(|tool| tool["name"] == name)
                .expect("class tool")["inputSchema"];
            assert_eq!(schema["additionalProperties"], false);
            assert!(
                !schema["required"]
                    .as_array()
                    .is_some_and(|required| required.contains(&json!("kind")))
            );
            assert_eq!(schema["properties"]["class_id"]["type"], "string");
        }
    }
    for (tool, arguments) in [
        ("class_list", json!({"id":"10"})),
        ("class_list", json!({"class_id":"10"})),
        ("class_list", json!({"kind":"other"})),
        ("class_list", json!({"name":null})),
        ("class_list", json!({"name":""})),
        ("class_list", json!({"kind":"subclass","class_id":null})),
        ("class_list", json!({"unknown":true})),
        ("class_show", json!({"id":"10","name":"Fighter"})),
        ("class_show", json!({"id":"10","class_id":"10"})),
        ("class_show", json!({"id":10})),
        ("class_show", json!({"id":"01"})),
        ("class_show", json!({"id":"18446744073709551616"})),
        ("class_show", json!({})),
    ] {
        let (output, messages) = mcp_tool("absent", tool, arguments, false);
        assert!(output.status.success());
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("invalid input response")["result"];
        assert_eq!(result["isError"], true, "{tool}: {result}");
        assert!(!result.to_string().contains("session_absent"));
    }
    for (scenario, command, tool, arguments, expected) in [
        (
            "class-ambiguous",
            vec!["subclass", "show", "7001"],
            "class_show",
            json!({"kind":"subclass","id":"7001"}),
            "ambiguous",
        ),
        (
            "class-denied",
            vec!["subclass", "list", "--output", "json"],
            "class_list",
            json!({"kind":"subclass"}),
            "access_denied",
        ),
        (
            "class-malformed",
            vec!["class", "list", "--output", "json"],
            "class_list",
            json!({}),
            "invalid class catalog metadata",
        ),
        (
            "class-incomplete",
            vec!["class", "list", "--output", "json"],
            "class_list",
            json!({}),
            "complete terminal",
        ),
        (
            "class-expired",
            vec!["class", "list", "--output", "json"],
            "class_list",
            json!({}),
            "session_expired",
        ),
        (
            "class-rejected",
            vec!["class", "list", "--output", "json"],
            "class_list",
            json!({}),
            "session_rejected",
        ),
        (
            "class-normal",
            vec!["class", "show", "999"],
            "class_show",
            json!({"id":"999"}),
            "not found",
        ),
    ] {
        let cli = cli(scenario, &command);
        assert_eq!(cli.status.code(), Some(1));
        assert!(cli.stdout.is_empty());
        assert!(String::from_utf8_lossy(&cli.stderr).contains(expected));
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("failure result")["result"];
        assert_eq!(result["isError"], true);
        assert!(
            result["content"][0]["text"]
                .as_str()
                .expect("failure")
                .contains(expected)
        );
    }
    let output = cli("class-empty", &["class", "list", "-o", "json"]);
    assert!(output.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).expect("empty array"),
        json!([])
    );
    let output = cli(
        "class-normal",
        &["class", "list", "--format", "tsv", "--no-headers"],
    );
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).lines().count(), 2);
    let output = cli("class-normal", &["class", "list"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("source_ids"));
    let (output, _) = mcp_tool("class-waiting", "class_list", json!({}), true);
    assert!(output.status.success());
}

/// Checks species data parity, strict tool schemas, and typed shared failures.
fn species_contracts() {
    for (scenario, tool, arguments, command) in [
        (
            "species-normal",
            "species_list",
            json!({}),
            vec!["species", "list", "--output", "json"],
        ),
        (
            "species-normal",
            "species_show",
            json!({"id":"18"}),
            vec!["species", "show", "18"],
        ),
    ] {
        let cli = cli(scenario, &command);
        assert!(
            cli.status.success(),
            "{command:?}: {}",
            String::from_utf8_lossy(&cli.stderr)
        );
        assert!(cli.stderr.is_empty());
        let cli_value: Value = serde_json::from_slice(&cli.stdout).expect("CLI JSON");
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("tool result")["result"];
        assert_eq!(result["isError"], false, "{result}");
        let text = result["content"][0]["text"].as_str().expect("JSON text");
        assert_eq!(
            serde_json::from_str::<Value>(text).expect("MCP JSON"),
            cli_value
        );
        if tool == "species_show" {
            assert_eq!(
                cli_value["raw"]["future_definition"]["nested"],
                json!([true, null, 3])
            );
            assert_eq!(cli_value["is_subrace"], true);
            assert_eq!(cli_value["is_legacy"], true);
        }
        let tools = messages
            .iter()
            .find(|message| message["id"] == 2)
            .expect("tool discovery")["result"]["tools"]
            .as_array()
            .expect("tools");
        for name in ["species_list", "species_show"] {
            let schema = &tools
                .iter()
                .find(|candidate| candidate["name"] == name)
                .expect("species tool");
            assert_eq!(schema["inputSchema"]["additionalProperties"], false);
            assert_eq!(schema["annotations"]["readOnlyHint"], true);
            assert_eq!(schema["annotations"]["destructiveHint"], false);
        }
        let show_schema = &tools
            .iter()
            .find(|candidate| candidate["name"] == "species_show")
            .expect("species show");
        assert_eq!(
            show_schema["inputSchema"]["properties"]["id"]["pattern"],
            "^[1-9][0-9]{0,19}$"
        );
    }

    for (tool, arguments) in [
        ("species_list", json!({"id":"17"})),
        ("species_list", json!({"unknown":true})),
        ("species_show", json!({"id":17})),
        ("species_show", json!({"id":"01"})),
        ("species_show", json!({"id":"18446744073709551616"})),
        ("species_show", json!({"id":"18","unknown":true})),
    ] {
        let (output, messages) = mcp_tool("species-normal", tool, arguments, false);
        assert!(output.status.success());
        let response = messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("response");
        assert!(
            response.get("error").is_some() || response["result"]["isError"] == true,
            "{response}"
        );
    }

    for (scenario, command, tool, arguments, expected) in [
        (
            "species-empty",
            vec!["species", "list", "--output", "json"],
            "species_list",
            json!({}),
            "incomplete",
        ),
        (
            "species-denied",
            vec!["species", "list", "--output", "json"],
            "species_list",
            json!({}),
            "access_denied",
        ),
        (
            "species-rejected",
            vec!["species", "list", "--output", "json"],
            "species_list",
            json!({}),
            "session_rejected",
        ),
        (
            "species-expired",
            vec!["species", "list", "--output", "json"],
            "species_list",
            json!({}),
            "session_expired",
        ),
        (
            "species-malformed",
            vec!["species", "list", "--output", "json"],
            "species_list",
            json!({}),
            "incomplete",
        ),
        (
            "species-incomplete",
            vec!["species", "list", "--output", "json"],
            "species_list",
            json!({}),
            "unsupported",
        ),
        (
            "species-duplicate",
            vec!["species", "list", "--output", "json"],
            "species_list",
            json!({}),
            "conflicting",
        ),
        (
            "species-unsupported",
            vec!["species", "list", "--output", "json"],
            "species_list",
            json!({}),
            "unsupported",
        ),
        (
            "species-limit",
            vec!["species", "list", "--output", "json"],
            "species_list",
            json!({}),
            "limit exceeded",
        ),
        (
            "species-oversized",
            vec!["species", "list", "--output", "json"],
            "species_list",
            json!({}),
            "authenticated_read_failed",
        ),
        (
            "species-denied",
            vec!["species", "show", "17", "--output", "json"],
            "species_show",
            json!({"id":"17"}),
            "access_denied",
        ),
        (
            "species-rejected",
            vec!["species", "show", "17", "--output", "json"],
            "species_show",
            json!({"id":"17"}),
            "session_rejected",
        ),
        (
            "species-expired",
            vec!["species", "show", "17", "--output", "json"],
            "species_show",
            json!({"id":"17"}),
            "session_expired",
        ),
        (
            "species-malformed",
            vec!["species", "show", "17", "--output", "json"],
            "species_show",
            json!({"id":"17"}),
            "invalid species response",
        ),
        (
            "species-incomplete",
            vec!["species", "show", "17", "--output", "json"],
            "species_show",
            json!({"id":"17"}),
            "incomplete or inconsistent",
        ),
        (
            "species-limit",
            vec!["species", "show", "17", "--output", "json"],
            "species_show",
            json!({"id":"17"}),
            "species result limit exceeded",
        ),
        (
            "species-oversized",
            vec!["species", "show", "17", "--output", "json"],
            "species_show",
            json!({"id":"17"}),
            "authenticated_read_failed",
        ),
        (
            "species-normal",
            vec!["species", "show", "999"],
            "species_show",
            json!({"id":"999"}),
            "not found",
        ),
    ] {
        let cli = cli(scenario, &command);
        assert_eq!(cli.status.code(), Some(1), "{command:?}");
        assert!(cli.stdout.is_empty());
        let diagnostic = String::from_utf8_lossy(&cli.stderr);
        assert!(diagnostic.contains(expected), "{diagnostic}");
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("failure result")["result"];
        assert_eq!(result["isError"], true, "{result}");
        assert!(result.get("structuredContent").is_none(), "{result}");
        assert!(
            result["content"][0]["text"]
                .as_str()
                .expect("error text")
                .contains(expected)
        );
    }
}

/// Checks at most one monster read and one subsequent credential-free detail lookup.
fn assert_monster_routes(routes: &[String]) {
    assert!(routes.len() <= 2, "bounded monster routes: {routes:?}");
    if let Some(first) = routes.first() {
        assert!(first.starts_with("/v1/Monster"), "{routes:?}");
        if let Some(second) = routes.get(1) {
            assert!(first.starts_with("/v1/Monster/"), "{routes:?}");
            assert_eq!(second, "/api/config/json");
        }
    }
}

/// Checks monster metadata parity, protected detail, paging, presentation, and failures.
fn monster_contracts() {
    for (scenario, tool, arguments, command) in [
        (
            "monster-normal",
            "monster_list",
            json!({"homebrew":"exclude"}),
            vec!["monster", "list", "--homebrew", "exclude", "-o", "json"],
        ),
        (
            "monster-normal",
            "monster_list",
            json!({"homebrew":"include","skip":2,"take":2}),
            vec![
                "monster",
                "list",
                "--homebrew",
                "include",
                "--skip",
                "2",
                "--take",
                "2",
                "-o",
                "json",
            ],
        ),
        (
            "monster-normal",
            "monster_list",
            json!({"homebrew":"only","source_ids":[7],"legendary":false}),
            vec![
                "monster",
                "list",
                "--homebrew",
                "only",
                "--source-id",
                "7",
                "--legendary",
                "false",
                "-o",
                "json",
            ],
        ),
        (
            "monster-normal",
            "monster_list",
            json!({"homebrew":"only","name":"missing"}),
            vec![
                "monster",
                "list",
                "--homebrew",
                "only",
                "--name",
                "missing",
                "-o",
                "json",
            ],
        ),
        (
            "monster-normal",
            "monster_show",
            json!({"id":"117"}),
            vec!["monster", "show", "117"],
        ),
        (
            "monster-normal",
            "monster_show",
            json!({"id":"117","raw":true}),
            vec!["monster", "show", "117", "--raw", "-o", "json"],
        ),
        (
            "monster-normal",
            "monster_list",
            json!({}),
            vec!["monster", "list", "-o", "json"],
        ),
        (
            "monster-normal",
            "monster_list",
            json!({"name":"beast & take=100","cr_min":"1/8","cr_max":"24","size_min_id":4,"size_max_id":5,"legendary":false}),
            vec![
                "monster",
                "list",
                "-n",
                "beast & take=100",
                "--cr-min",
                "1/8",
                "--cr-max",
                "24",
                "--size-min-id",
                "4",
                "--size-max-id",
                "5",
                "--legendary",
                "false",
                "--format",
                "json",
            ],
        ),
        (
            "monster-normal",
            "monster_list",
            json!({"skip":2,"take":2}),
            vec![
                "monster", "list", "--skip", "2", "--take", "2", "-o", "json",
            ],
        ),
        (
            "monster-normal",
            "monster_list",
            json!({"take":1}),
            vec!["monster", "list", "--take", "1", "-o", "json"],
        ),
        (
            "monster-normal",
            "monster_list",
            json!({"skip":u32::MAX,"take":100}),
            vec![
                "monster",
                "list",
                "--skip",
                "4294967295",
                "--take",
                "100",
                "-o",
                "json",
            ],
        ),
        (
            "monster-normal",
            "monster_list",
            json!({"name":"missing"}),
            vec!["monster", "list", "--name", "missing", "-o", "json"],
        ),
        (
            "monster-empty",
            "monster_list",
            json!({}),
            vec!["monster", "list", "-o", "json"],
        ),
        (
            "monster-denied-code",
            "monster_list",
            json!({}),
            vec!["monster", "list", "-o", "json"],
        ),
        (
            "monster-code-two",
            "monster_list",
            json!({}),
            vec!["monster", "list", "-o", "json"],
        ),
        (
            "monster-code-three",
            "monster_list",
            json!({}),
            vec!["monster", "list", "-o", "json"],
        ),
        (
            "monster-mixed",
            "monster_list",
            json!({}),
            vec!["monster", "list", "-o", "json"],
        ),
        (
            "monster-normal",
            "monster_list",
            json!({"skip":2,"type_ids":[1],"subtype_ids":[1],"size_min_id":2,"size_max_id":7,"environment_ids":[1],
                "alignment_ids":[1],"sense_ids":[1],"save_proficiency_ids":[1],"skill_proficiency_ids":[1],
                "resistance_ids":[1],"damage_immunity_ids":[1],"condition_immunity_ids":[1],
                "vulnerability_ids":[1],"language_ids":[1],"movement_ids":[1],"tag_ids":[1],
                "source_category_ids":[1],"source_ids":[1,2],"armor_class_min":0,"armor_class_max":99,
                "average_hp_min":1,"average_hp_max":1000,"legendary":true,"has_lair":true}),
            vec![
                "monster",
                "list",
                "--skip",
                "2",
                "--type-id",
                "1",
                "--subtype-id",
                "1",
                "--size-min-id",
                "2",
                "--size-max-id",
                "7",
                "--environment-id",
                "1",
                "--alignment-id",
                "1",
                "--sense-id",
                "1",
                "--save-proficiency-id",
                "1",
                "--skill-proficiency-id",
                "1",
                "--resistance-id",
                "1",
                "--damage-immunity-id",
                "1",
                "--condition-immunity-id",
                "1",
                "--vulnerability-id",
                "1",
                "--language-id",
                "1",
                "--movement-id",
                "1",
                "--tag-id",
                "1",
                "--source-category-id",
                "1",
                "--source-id",
                "1",
                "--source-id",
                "2",
                "--armor-class-min",
                "0",
                "--armor-class-max",
                "99",
                "--average-hp-min",
                "1",
                "--average-hp-max",
                "1000",
                "--legendary",
                "true",
                "--has-lair",
                "true",
                "-o",
                "json",
            ],
        ),
        (
            "monster-normal",
            "monster_show",
            json!({"id":"17"}),
            vec!["monster", "show", "17"],
        ),
        (
            "monster-normal",
            "monster_show",
            json!({"id":"17","raw":true}),
            vec!["monster", "show", "17", "--raw", "--format", "json"],
        ),
        (
            "monster-code-two",
            "monster_show",
            json!({"id":"17"}),
            vec!["monster", "show", "17"],
        ),
        (
            "monster-code-two",
            "monster_show",
            json!({"id":"17","raw":true}),
            vec!["monster", "show", "17", "--raw", "-o", "json"],
        ),
        (
            "monster-config-denied",
            "monster_show",
            json!({"id":"17","raw":true}),
            vec!["monster", "show", "17", "--raw", "-o", "json"],
        ),
        (
            "monster-invalid-config",
            "monster_show",
            json!({"id":"17","raw":true}),
            vec!["monster", "show", "17", "--raw", "-o", "json"],
        ),
    ] {
        let output = cli(scenario, &command);
        assert!(
            output.status.success(),
            "{command:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let cli_value: Value = serde_json::from_slice(&output.stdout).expect("CLI JSON");
        let raw = arguments["raw"] == true;
        let homebrew_detail = arguments["id"] == "117";
        let expected_homebrew_page = match arguments["homebrew"].as_str() {
            Some("exclude") => Some((json!(["17", "18", "19"]), 0, 10, 3, None)),
            Some("include") => Some((json!(["19", "117"]), 2, 2, 5, Some(4))),
            Some("only") if arguments["name"] == "missing" => Some((json!([]), 0, 10, 0, None)),
            Some("only") => Some((json!(["117", "118"]), 0, 10, 2, None)),
            _ => None,
        };
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("response")["result"];
        assert_eq!(result["isError"], false, "{result}");
        let value: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().expect("JSON"))
                .expect("MCP JSON");
        assert_eq!(value, cli_value);
        if let Some((ids, skip, take, total, next_skip)) = expected_homebrew_page {
            let actual_ids: Vec<_> = value["entries"]
                .as_array()
                .expect("entries")
                .iter()
                .map(|entry| &entry["id"])
                .collect();
            assert_eq!(json!(actual_ids), ids, "{command:?}");
            assert_eq!(
                value["pagination"],
                json!({"skip":skip,"take":take,"total":total,"next_skip":next_skip}),
                "{command:?}"
            );
        }
        if tool == "monster_show" {
            assert_eq!(value["access"], "available");
            assert_eq!(
                value["access_code"],
                if scenario == "monster-code-two" { 2 } else { 1 }
            );
            if homebrew_detail {
                assert_eq!(value["id"], "117");
            }
            assert_eq!(value["raw"]["isHomebrew"], homebrew_detail);
            assert_eq!(value["raw"]["stats"][0]["statId"], 1);
            assert_eq!(value["raw"]["stats"][0]["value"], 12);
            assert!(value["raw"]["stats"][0].get("name").is_none());
            if raw {
                assert!(value.get("resolved").is_none());
            } else {
                assert_eq!(value["resolved"]["stats"][0]["name"], "Invented ability");
                assert_eq!(value["resolved"]["stats"][0]["value"], 12);
                assert_eq!(
                    value["resolved"]["environments"][1],
                    json!({
                        "id":999,"name":null,"lookup_status":"unresolved"
                    })
                );
            }
        } else {
            assert!(value.get("resolved").is_none());
        }
        let reported_access = match (tool, scenario) {
            ("monster_list", "monster-denied-code") => Some(([4, 4, 4], ["stat_block_locked"; 3])),
            ("monster_list", "monster-code-two") => Some(([2, 2, 2], ["available"; 3])),
            ("monster_list", "monster-code-three") => Some(([3, 3, 3], ["available"; 3])),
            ("monster_list", "monster-mixed") => {
                Some(([1, 4, 1], ["available", "stat_block_locked", "available"]))
            }
            _ => None,
        };
        if let Some((codes, labels)) = reported_access {
            let entries: Vec<_> = (17..=19)
                .zip(codes)
                .zip(labels)
                .map(|((id, code), label)| {
                    json!({
                        "id":id.to_string(), "name":"Invented Beast",
                        "source_url":format!("https://www.dndbeyond.com/monsters/{id}-invented"),
                        "access_code":code, "access":label
                    })
                })
                .collect();
            assert_eq!(
                value,
                json!({
                    "entries":entries,
                    "pagination":{"skip":0,"take":10,"total":3,"next_skip":null}
                })
            );
        }
        let tools = messages
            .iter()
            .find(|message| message["id"] == 2)
            .expect("discovery")["result"]["tools"]
            .as_array()
            .expect("tools");
        for name in ["monster_list", "monster_show"] {
            let schema = &tools
                .iter()
                .find(|tool| tool["name"] == name)
                .expect("monster tool")["inputSchema"];
            assert_eq!(schema["additionalProperties"], false);
            assert_eq!(
                schema["properties"]["id"]["type"],
                if name == "monster_show" {
                    json!("string")
                } else {
                    Value::Null
                }
            );
            if name == "monster_list" {
                let homebrew = &schema["properties"]["homebrew"];
                assert_eq!(homebrew["default"], "exclude");
                let choices = &schema["$defs"]["HomebrewFilter"]["oneOf"];
                assert_eq!(
                    choices
                        .as_array()
                        .expect("homebrew choices")
                        .iter()
                        .map(|choice| choice["const"].clone())
                        .collect::<Vec<_>>(),
                    vec![json!("exclude"), json!("include"), json!("only")]
                );
                assert_eq!(schema["properties"]["name"]["type"], "string");
                assert_eq!(schema["properties"]["skip"]["minimum"], 0);
                assert_eq!(schema["properties"]["take"]["minimum"], 1);
                assert_eq!(schema["properties"]["take"]["maximum"], 100);
                assert_eq!(schema["properties"]["size_min_id"]["minimum"], 2);
                assert_eq!(schema["properties"]["size_max_id"]["maximum"], 7);
                for removed in ["page", "size_ids", "mythic", "partnered_content"] {
                    assert!(schema["properties"].get(removed).is_none());
                }
            } else {
                assert_eq!(schema["properties"]["raw"]["type"], "boolean");
                assert_eq!(schema["properties"]["raw"]["default"], false);
            }
        }
    }
    for (tool, arguments) in [
        ("monster_list", json!({"unknown":true})),
        ("monster_list", json!({"homebrew":null})),
        ("monster_list", json!({"homebrew":true})),
        ("monster_list", json!({"homebrew":1})),
        ("monster_list", json!({"homebrew":"invalid"})),
        ("monster_list", json!({"homebrew":"Include"})),
        ("monster_list", json!({"id":"17"})),
        ("monster_list", json!({"name":null})),
        ("monster_list", json!({"name":""})),
        ("monster_list", json!({"name":" padded"})),
        ("monster_list", json!({"name":"x".repeat(257)})),
        ("monster_list", json!({"skip":null})),
        ("monster_list", json!({"skip":-1})),
        ("monster_list", json!({"skip":"1"})),
        ("monster_list", json!({"skip":u64::MAX,"take":1})),
        ("monster_list", json!({"take":0})),
        ("monster_list", json!({"take":101})),
        ("monster_list", json!({"take":1.5})),
        ("monster_list", json!({"take":null})),
        ("monster_list", json!({"page":0})),
        ("monster_list", json!({"page":null})),
        ("monster_list", json!({"size_ids":[0]})),
        ("monster_list", json!({"size_ids":[4,4]})),
        ("monster_list", json!({"page":1})),
        ("monster_list", json!({"size_min_id":1})),
        ("monster_list", json!({"size_max_id":8})),
        ("monster_list", json!({"size_min_id":5,"size_max_id":4})),
        ("monster_list", json!({"size_min_id":null})),
        ("monster_list", json!({"mythic":false})),
        ("monster_list", json!({"partnered_content":"no"})),
        ("monster_list", json!({"legendary":null})),
        (
            "monster_list",
            json!({"armor_class_min":2,"armor_class_max":1}),
        ),
        ("monster_list", json!({"cr_min":"24","cr_max":"23"})),
        ("monster_list", json!({"partnered_content":"invalid"})),
        ("monster_show", json!({"id":17})),
        ("monster_show", json!({"id":null})),
        ("monster_show", json!({"id":"01"})),
        ("monster_show", json!({"id":"0"})),
        ("monster_show", json!({"id":"18446744073709551616"})),
        ("monster_show", json!({"id":"17","name":"beast"})),
        ("monster_show", json!({"id":"117","homebrew":"only"})),
        ("monster_show", json!({"id":"17","raw":null})),
        ("monster_show", json!({"id":"17","raw":"true"})),
        ("monster_show", json!({"id":"17","raw":1})),
        ("monster_show", json!({})),
    ] {
        let (output, messages) = mcp_tool("absent", tool, arguments, false);
        assert!(output.status.success());
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("invalid response")["result"];
        assert_eq!(result["isError"], true, "{result}");
        assert!(!result.to_string().contains("session_absent"));
    }
    for (scenario, expected) in [
        ("monster-denied", "access_denied"),
        ("monster-rejected", "session_rejected"),
        ("monster-expired", "session_expired"),
        ("monster-missing-access", "invalid monster response"),
        ("monster-malformed", "invalid monster response"),
        ("monster-oversized", "authenticated_read_failed"),
    ] {
        for (command, tool, arguments) in [
            (
                vec!["monster", "list", "-o", "json"],
                "monster_list",
                json!({}),
            ),
            (
                vec!["monster", "show", "17"],
                "monster_show",
                json!({"id":"17"}),
            ),
        ] {
            let output = cli(scenario, &command);
            assert_eq!(output.status.code(), Some(1), "{scenario}");
            assert!(output.stdout.is_empty());
            assert!(
                String::from_utf8_lossy(&output.stderr).contains(expected),
                "{scenario}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            let (output, messages) = mcp_tool(scenario, tool, arguments, false);
            assert!(output.status.success());
            let result = &messages
                .iter()
                .find(|message| message["id"] == 3)
                .expect("failure")["result"];
            assert_eq!(result["isError"], true);
            assert!(
                result["content"][0]["text"]
                    .as_str()
                    .expect("error")
                    .contains(expected),
                "{scenario}: {result}"
            );
        }
    }
    for (scenario, command, tool, arguments, expected, exit_code) in [
        (
            "monster-denied",
            vec!["monster", "show", "117"],
            "monster_show",
            json!({"id":"117"}),
            "access_denied",
            1,
        ),
        (
            "monster-denied-code",
            vec!["monster", "show", "117", "--raw"],
            "monster_show",
            json!({"id":"117","raw":true}),
            "monster access denied",
            1,
        ),
        (
            "monster-code-three",
            vec!["monster", "show", "117"],
            "monster_show",
            json!({"id":"117"}),
            "not supported",
            1,
        ),
        (
            "monster-missing-access",
            vec!["monster", "list", "--homebrew", "only", "-o", "json"],
            "monster_list",
            json!({"homebrew":"only"}),
            "invalid monster response",
            1,
        ),
        (
            "monster-changed",
            vec!["monster", "show", "117"],
            "monster_show",
            json!({"id":"117"}),
            "invalid monster response",
            1,
        ),
        (
            "monster-normal",
            vec!["monster", "show", "99"],
            "monster_show",
            json!({"id":"99"}),
            "not found",
            1,
        ),
        (
            "monster-changed",
            vec!["monster", "show", "17"],
            "monster_show",
            json!({"id":"17"}),
            "invalid monster response",
            1,
        ),
        (
            "monster-incomplete",
            vec!["monster", "list", "-o", "json"],
            "monster_list",
            json!({}),
            "incomplete",
            1,
        ),
        (
            "monster-mixed",
            vec!["monster", "show", "17"],
            "monster_show",
            json!({"id":"17"}),
            "monster access denied",
            1,
        ),
        (
            "monster-denied-code",
            vec!["monster", "show", "17"],
            "monster_show",
            json!({"id":"17"}),
            "monster access denied",
            1,
        ),
        (
            "monster-denied-code",
            vec!["monster", "show", "17", "--raw"],
            "monster_show",
            json!({"id":"17","raw":true}),
            "monster access denied",
            1,
        ),
        (
            "monster-code-three",
            vec!["monster", "show", "17"],
            "monster_show",
            json!({"id":"17"}),
            "not supported",
            1,
        ),
    ] {
        let output = cli(scenario, &command);
        assert_eq!(output.status.code(), Some(exit_code));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
        let (_, messages) = mcp_tool(scenario, tool, arguments, false);
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("failure")["result"];
        assert_eq!(result["isError"], true);
        assert!(
            result["content"][0]["text"]
                .as_str()
                .expect("error")
                .contains(expected)
        );
    }
    for (scenario, expected) in [
        ("monster-config-denied", "monster source read failed"),
        (
            "monster-invalid-config",
            "invalid monster lookup configuration",
        ),
    ] {
        let output = cli(scenario, &["monster", "show", "17", "-o", "json"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
        let (output, messages) = mcp_tool(scenario, "monster_show", json!({"id":"17"}), false);
        assert!(output.status.success());
        let result = &messages
            .iter()
            .find(|message| message["id"] == 3)
            .expect("lookup error")["result"];
        assert_eq!(result["isError"], true);
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
        assert!(
            result["content"][0]["text"]
                .as_str()
                .expect("error")
                .contains(expected)
        );
    }
    for (format, headers) in [
        ("table", true),
        ("table", false),
        ("tsv", true),
        ("tsv", false),
    ] {
        let mut command = vec!["monster", "list", "-o", format];
        if !headers {
            command.push("--no-headers");
        }
        let output = cli("monster-mixed", &command);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).expect("table/TSV");
        assert!(text.contains("Invented Beast"));
        assert!(text.contains("stat_block_locked"));
        assert!(!text.contains("Synthetic action only."));
        assert!(
            text.lines()
                .any(|line| line.split_whitespace().any(|field| field == "4"))
        );
        assert_eq!(
            text.lines().count(),
            if headers {
                4 + usize::from(format == "table")
            } else {
                3
            }
        );
        if headers {
            let columns: Vec<_> = text
                .lines()
                .next()
                .expect("headers")
                .split_whitespace()
                .collect();
            let mut expected = vec!["id", "name", "source_url", "access", "access_code"];
            if format == "tsv" {
                expected.extend(["skip", "take", "total", "next_skip"]);
            }
            assert_eq!(columns, expected);
        }
        let output = cli("monster-normal", &["monster", "show", "17", "-o", format]);
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("Synthetic action only."));
        assert!(String::from_utf8_lossy(&output.stdout).contains("Invented ability"));
    }
    for format in ["table", "tsv", "text", "markdown"] {
        let output = cli(
            "monster-config-denied",
            &["monster", "show", "17", "--raw", "-o", format],
        );
        assert!(
            output.status.success(),
            "{format}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).expect("raw detail");
        assert!(text.contains("Synthetic action only"), "{format}: {text}");
        assert!(!text.contains("resolved"));
        assert!(!text.contains("Invented ability"));
    }
    let output = cli("monster-wide-table", &["monster", "list"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("8388608-byte limit"));
    for format in ["json", "tsv"] {
        let output = cli("monster-wide-table", &["monster", "list", "-o", format]);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
    }
    for tool in ["monster_list", "monster_show"] {
        let (output, messages) = mcp_tool(
            "monster-waiting",
            tool,
            if tool == "monster_show" {
                json!({"id":"17"})
            } else {
                json!({})
            },
            true,
        );
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(messages.iter().any(|message| message["id"] == 4));
        assert!(
            !messages
                .iter()
                .any(|message| message["id"] == 3 && message["result"]["isError"] == false)
        );
    }
}

/// Requires actual CLI/MCP background data, strict schemas, errors, presentation, and cancellation parity.
fn background_contracts() {
    for (scenario, tool, arguments, command) in [
        (
            "background-normal",
            "background_list",
            json!({}),
            vec!["background", "list", "-o", "json"],
        ),
        (
            "background-normal",
            "background_list",
            json!({"name":"beast & take=100","skill_ids":[240,241],"tag_ids":[7],"source_ids":[7],"source_category_ids":[8],"partnered_content":"any"}),
            vec![
                "background",
                "list",
                "-n",
                "beast & take=100",
                "--skill-id",
                "240",
                "--skill-id",
                "241",
                "--tag-id",
                "7",
                "--source-id",
                "7",
                "--source-category-id",
                "8",
                "--partnered-content",
                "any",
                "--format",
                "json",
            ],
        ),
        (
            "background-empty",
            "background_list",
            json!({}),
            vec!["background", "list", "-o", "json"],
        ),
        (
            "background-normal",
            "background_show",
            json!({"id":"17"}),
            vec!["background", "show", "17"],
        ),
    ] {
        let output = cli(scenario, &command);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let cli_value: Value = serde_json::from_slice(&output.stdout).expect("CLI JSON");
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages.iter().find(|m| m["id"] == 3).expect("response")["result"];
        assert_eq!(result["isError"], false, "{result}");
        let value: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().expect("text"))
                .expect("MCP JSON");
        assert_eq!(value, cli_value);
        if tool == "background_show" {
            assert_eq!(value["raw"]["future"]["nested"], json!([true, null, 3]));
            assert_eq!(value["sources"][0]["future"], true);
        } else {
            assert!(
                value
                    .as_array()
                    .expect("metadata")
                    .iter()
                    .all(|v| v.get("raw").is_none())
            );
        }
        let tools = messages.iter().find(|m| m["id"] == 2).expect("discovery")["result"]["tools"]
            .as_array()
            .expect("tools");
        for name in ["background_list", "background_show"] {
            let tool = tools
                .iter()
                .find(|t| t["name"] == name)
                .expect("background tool");
            let schema = &tool["inputSchema"];
            assert_eq!(schema["additionalProperties"], false);
            assert_eq!(tool["annotations"]["readOnlyHint"], true);
            if name == "background_list" {
                assert_eq!(schema["properties"]["name"]["type"], "string");
                assert_eq!(schema["properties"]["skill_ids"]["type"], "array");
                assert_eq!(schema["properties"]["skill_ids"]["maxItems"], 50);
                assert_eq!(schema["properties"]["skill_ids"]["uniqueItems"], true);
                assert!(schema["properties"].get("page").is_none());
                assert!(schema["properties"].get("skip").is_none());
            } else {
                assert_eq!(schema["properties"]["id"]["type"], "string");
            }
        }
    }
    for (tool, arguments) in [
        ("background_list", json!({"page":1})),
        ("background_list", json!({"name":null})),
        ("background_list", json!({"skill_ids":null})),
        ("background_list", json!({"skill_ids":[0]})),
        ("background_list", json!({"skill_ids":[7,7]})),
        ("background_list", json!({"name":" padded"})),
        ("background_list", json!({"partnered_content":"false"})),
        ("background_show", json!({"id":"01"})),
        ("background_show", json!({"id":17})),
        ("background_show", json!({"id":"17","unknown":true})),
    ] {
        let (output, messages) = mcp_tool("background-normal", tool, arguments, false);
        assert!(output.status.success());
        let result = messages.iter().find(|m| m["id"] == 3).expect("response");
        assert!(
            result.get("error").is_some() || result["result"]["isError"] == true,
            "{result}"
        );
    }
    for (scenario, tool, arguments, command, diagnostic) in [
        (
            "background-denied",
            "background_show",
            json!({"id":"17"}),
            vec!["background", "show", "17"],
            "access_denied",
        ),
        (
            "background-rejected",
            "background_show",
            json!({"id":"17"}),
            vec!["background", "show", "17"],
            "session_rejected",
        ),
        (
            "background-expired",
            "background_show",
            json!({"id":"17"}),
            vec!["background", "show", "17"],
            "session_expired",
        ),
        (
            "background-malformed",
            "background_show",
            json!({"id":"17"}),
            vec!["background", "show", "17"],
            "invalid background response",
        ),
        (
            "background-incomplete",
            "background_show",
            json!({"id":"17"}),
            vec!["background", "show", "17"],
            "not complete",
        ),
        (
            "background-duplicate",
            "background_show",
            json!({"id":"17"}),
            vec!["background", "show", "17"],
            "conflicting",
        ),
        (
            "background-invalid-source",
            "background_show",
            json!({"id":"17"}),
            vec!["background", "show", "17"],
            "invalid background response",
        ),
        (
            "background-unsupported",
            "background_show",
            json!({"id":"17"}),
            vec!["background", "show", "17"],
            "unsupported",
        ),
        (
            "background-oversized",
            "background_show",
            json!({"id":"17"}),
            vec!["background", "show", "17"],
            "BodyTooLarge",
        ),
        (
            "background-normal",
            "background_show",
            json!({"id":"999"}),
            vec!["background", "show", "999"],
            "not found",
        ),
        (
            "background-denied",
            "background_list",
            json!({}),
            vec!["background", "list", "-o", "json"],
            "access_denied",
        ),
        (
            "background-incomplete",
            "background_list",
            json!({}),
            vec!["background", "list", "-o", "json"],
            "unsupported",
        ),
        (
            "background-normal",
            "background_list",
            json!({"skill_ids":[999]}),
            vec!["background", "list", "--skill-id", "999", "-o", "json"],
            "invalid background input",
        ),
    ] {
        let output = cli(scenario, &command);
        assert_eq!(
            output.status.code(),
            Some(if diagnostic == "invalid background input" {
                2
            } else {
                1
            })
        );
        assert!(output.stdout.is_empty());
        let cli_error = String::from_utf8(output.stderr).expect("diagnostic");
        assert!(cli_error.contains(diagnostic), "{cli_error}");
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        let result = &messages.iter().find(|m| m["id"] == 3).expect("response")["result"];
        assert_eq!(result["isError"], true, "{result}");
        let error = result["content"][0]["text"].as_str().expect("error");
        assert!(error.contains(diagnostic), "{error}");
        assert!(cli_error.contains(error));
    }
    for (action, format) in [
        ("list", "table"),
        ("list", "tsv"),
        ("show", "table"),
        ("show", "tsv"),
    ] {
        let mut args = vec!["background", action];
        if action == "show" {
            args.push("17");
        }
        args.extend(["-o", format]);
        let output = cli("background-normal", &args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8(output.stdout).expect("text");
        assert!(text.contains("Invented Origin"));
        assert!(text.contains("source_url"));
        args.push("--no-headers");
        let output = cli("background-normal", &args);
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).expect("text");
        if action == "list" {
            assert!(!text.contains("source_url"));
        }
    }
    for (tool, args) in [
        ("background_list", json!({})),
        ("background_show", json!({"id":"17"})),
    ] {
        let (output, messages) = mcp_tool("background-waiting", tool, args, true);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(messages.iter().any(|m| m["id"] == 4));
        assert!(
            !messages
                .iter()
                .any(|m| m["id"] == 3 && m["result"]["isError"] == false)
        );
    }
}

/// Checks background padded-table bounds separately from complete JSON/TSV output.
fn background_table_limit_contracts() {
    let output = cli(
        "background-wide-table",
        &["background", "list", "-o", "json"],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(rows.as_array().expect("rows").len(), 1000);
    for extra in [vec![], vec!["--no-headers"]] {
        let mut args = vec!["background", "list", "-o", "table"];
        args.extend(extra);
        let output = cli("background-wide-table", &args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("limit"));
    }
    let output = cli(
        "background-wide-table",
        &["background", "list", "-o", "tsv", "--no-headers"],
    );
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout)
            .expect("TSV")
            .lines()
            .count(),
        1000
    );
    let output = cli(
        "background-normal",
        &["background", "show", "17", "-o", "tsv"],
    );
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("TSV");
    assert_eq!(text.lines().count(), 2);
    assert!(!text.contains('\u{1b}'));
    assert!(text.contains("\\\\t"));
}

/// Checks equipment HTML parity, public numeric hints, strict inputs, and cancellation.
fn equipment_contracts() {
    for (scenario, command, tool, arguments) in [
        (
            "equipment-normal",
            vec!["equipment", "list", "-o", "json"],
            "equipment_list",
            json!({}),
        ),
        (
            "equipment-normal",
            vec!["equipment", "list", "--page", "2", "-o", "json"],
            "equipment_list",
            json!({"page":2}),
        ),
        (
            "equipment-normal",
            vec!["equipment", "list", "--page", "3", "-o", "json"],
            "equipment_list",
            json!({"page":3}),
        ),
        (
            "equipment-normal",
            vec!["equipment", "list", "--name", "absent", "-o", "json"],
            "equipment_list",
            json!({"name":"absent"}),
        ),
        (
            "equipment-empty",
            vec!["equipment", "list", "-o", "json"],
            "equipment_list",
            json!({}),
        ),
        (
            "equipment-normal",
            vec!["equipment", "show", "900001-invented-item", "-o", "json"],
            "equipment_show",
            json!({"id":"900001-invented-item"}),
        ),
        (
            "equipment-roundtrip",
            vec!["equipment", "show", "900001", "-o", "json"],
            "equipment_show",
            json!({"id":"900001"}),
        ),
        (
            "equipment-normal",
            vec![
                "equipment",
                "show",
                "900001-invented-item",
                "--include-raw-html",
                "-o",
                "json",
            ],
            "equipment_show",
            json!({"slug":"900001-invented-item","include_raw_html":true}),
        ),
    ] {
        let output = cli(scenario, &command);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let cli_value: Value = serde_json::from_slice(&output.stdout).expect("CLI JSON");
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages.iter().find(|m| m["id"] == 3).expect("response")["result"];
        assert_eq!(result["isError"], false, "{result}");
        let value: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().expect("text"))
                .expect("MCP JSON");
        assert_eq!(value, cli_value);
        if tool == "equipment_show" {
            assert_eq!(value["id"], "900001");
            assert_eq!(value["slug"], "900001-invented-item");
            assert!(
                value["raw"]["description_html"]
                    .as_str()
                    .expect("description")
                    .contains("Complete second paragraph")
            );
            assert!(!value.to_string().contains("Outside action"));
        }
        let tools = messages.iter().find(|m| m["id"] == 2).expect("tools")["result"]["tools"]
            .as_array()
            .expect("tool array");
        for name in ["equipment_list", "equipment_show"] {
            let schema = &tools
                .iter()
                .find(|t| t["name"] == name)
                .expect("equipment tool")["inputSchema"];
            assert_eq!(schema["additionalProperties"], false);
            assert_eq!(
                tools
                    .iter()
                    .find(|tool| tool["name"] == name)
                    .expect("equipment annotations")["annotations"]["readOnlyHint"],
                name != "equipment_list"
            );
            if name == "equipment_show" {
                assert!(
                    schema["required"]
                        .as_array()
                        .expect("required")
                        .contains(&json!("id"))
                );
                assert_eq!(
                    schema["properties"]["id"]["pattern"],
                    "^[1-9][0-9]*(-[a-z0-9]+(-[a-z0-9]+)*)?$"
                );
                assert!(schema["properties"].get("page").is_none());
                assert_eq!(schema["properties"]["include_raw_html"]["default"], false);
            } else {
                assert_eq!(schema["properties"]["page"]["minimum"], 1);
                assert_eq!(schema["properties"]["page"]["maximum"], 1_000_000);
                assert_eq!(
                    schema["properties"].as_object().expect("properties").len(),
                    8
                );
                let search_schema = &tools
                    .iter()
                    .find(|t| t["name"] == "equipment_search")
                    .expect("search tool")["inputSchema"];
                assert_eq!(schema["properties"], search_schema["properties"]);
            }
        }
    }
    for (tool, args) in [
        ("equipment_list", json!({"page":null})),
        ("equipment_list", json!({"page":0})),
        ("equipment_list", json!({"page":1_000_001})),
        ("equipment_list", json!({"page_size":1})),
        ("equipment_list", json!({"skip":0})),
        ("equipment_list", json!({"name":null})),
        ("equipment_list", json!({"cost_min":3,"cost_max":2})),
        ("equipment_list", json!({"weight_min":-1})),
        ("equipment_list", json!({"source_ids":[44,44]})),
        ("equipment_list", json!({"source_category_ids":[0]})),
        ("equipment_show", json!({"id":"900001","page":1})),
        ("equipment_show", json!({"id":"7:17"})),
        ("equipment_show", json!({"id":900001})),
        ("equipment_show", json!({"id":"0900001"})),
        (
            "equipment_show",
            json!({"id":"900001","slug":"900001-invented-item"}),
        ),
        (
            "equipment_show",
            json!({"id":"900001","include_raw_html":null}),
        ),
        ("equipment_show", json!({"id":"17","page":1})),
        ("equipment_show", json!({"id":"7:017","page":1})),
        (
            "equipment_show",
            json!({"id":"7:17","page":1,"access":true}),
        ),
    ] {
        let (output, messages) = mcp_tool("absent", tool, args, false);
        assert!(output.status.success());
        let response = messages.iter().find(|m| m["id"] == 3).expect("response");
        assert!(response.get("error").is_some() || response["result"]["isError"] == true);
        assert!(!response.to_string().contains("session_absent"));
    }
    for (scenario, id, diagnostic) in [
        ("equipment-denied", "900001-invented-item", "access_denied"),
        (
            "equipment-rejected",
            "900001-invented-item",
            "session_rejected",
        ),
        (
            "equipment-expired",
            "900001-invented-item",
            "session_expired",
        ),
        (
            "equipment-malformed",
            "900001-invented-item",
            "invalid item search response",
        ),
        (
            "equipment-detail-identity",
            "900001-invented-item",
            "invalid item search response",
        ),
        (
            "equipment-detail-layout",
            "900001-invented-item",
            "invalid item search response",
        ),
        (
            "equipment-detail-unsafe",
            "900001-invented-item",
            "unsupported",
        ),
        (
            "equipment-detail-challenge",
            "900001-invented-item",
            "browser challenge",
        ),
        (
            "equipment-detail-result-oversized",
            "900001-invented-item",
            "limit exceeded",
        ),
        (
            "equipment-unsupported",
            "900001-invented-item",
            "browser challenge",
        ),
        (
            "equipment-oversized",
            "900001-invented-item",
            "authenticated_read_failed",
        ),
        ("equipment-normal", "900001", "last list/search result"),
        ("equipment-normal", "900002-missing", "record not found"),
    ] {
        let output = cli(scenario, &["equipment", "show", id]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let cli_error = String::from_utf8(output.stderr).expect("diagnostic");
        assert!(cli_error.contains(diagnostic), "{cli_error}");
        let (output, messages) = mcp_tool(scenario, "equipment_show", json!({"id":id}), false);
        assert!(output.status.success());
        let result = &messages.iter().find(|m| m["id"] == 3).expect("response")["result"];
        assert_eq!(result["isError"], true, "{result}");
        let error = result["content"][0]["text"].as_str().expect("error");
        assert!(error.contains(diagnostic), "{error}");
        assert!(cli_error.contains(error));
    }
    for (tool, args) in [
        ("equipment_list", json!({})),
        ("equipment_show", json!({"id":"900001-invented-item"})),
    ] {
        let (output, messages) = mcp_tool("equipment-waiting", tool, args, true);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(messages.iter().any(|m| m["id"] == 4));
        assert!(
            !messages
                .iter()
                .any(|m| m["id"] == 3 && m["result"]["isError"] == false)
        );
    }
}

/// Checks website list/detail parity, homebrew hints, strict schemas, and cancellation.
fn magic_item_contracts() {
    for (scenario, command, tool, arguments) in [
        (
            "equipment-normal",
            vec![
                "magic-item",
                "list",
                "--homebrew",
                "only",
                "--type-id",
                "9",
                "-o",
                "json",
            ],
            "magic_item_list",
            json!({"homebrew":"only","type_ids":[9]}),
        ),
        (
            "equipment-normal",
            vec![
                "magic-item",
                "search",
                "--homebrew",
                "only",
                "--name",
                "absent",
                "-o",
                "json",
            ],
            "magic_item_search",
            json!({"homebrew":"only","name":"absent"}),
        ),
        (
            "equipment-normal",
            vec![
                "magic-item",
                "list",
                "--homebrew",
                "only",
                "--page",
                "2",
                "-o",
                "json",
            ],
            "magic_item_list",
            json!({"homebrew":"only","page":2}),
        ),
        (
            "equipment-homebrew-roundtrip",
            vec!["magic-item", "show", "900101", "-o", "json"],
            "magic_item_show",
            json!({"id":"900101"}),
        ),
        (
            "equipment-normal",
            vec!["magic-item", "show", "900101-invented-dagger", "-o", "json"],
            "magic_item_show",
            json!({"id":"900101-invented-dagger"}),
        ),
        (
            "equipment-normal",
            vec!["magic-item", "list", "-o", "json"],
            "magic_item_list",
            json!({}),
        ),
        (
            "equipment-normal",
            vec![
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
            ],
            "magic_item_list",
            json!({"name":"Invented dagger","type_ids":[9],"rarity_ids":[2],
                "tag_ids":[7],"attunement":"yes"}),
        ),
        (
            "equipment-normal",
            vec!["magic-item", "list", "-o", "json", "--name", "absent"],
            "magic_item_list",
            json!({"name":"absent"}),
        ),
        (
            "equipment-normal",
            vec!["magic-item", "list", "--page", "2", "-o", "json"],
            "magic_item_list",
            json!({"page":2}),
        ),
        (
            "equipment-normal",
            vec!["magic-item", "list", "--page", "3", "-o", "json"],
            "magic_item_list",
            json!({"page":3}),
        ),
        (
            "equipment-magic-only",
            vec!["magic-item", "list", "-o", "json"],
            "magic_item_list",
            json!({}),
        ),
        (
            "equipment-equipment-only",
            vec!["magic-item", "list", "-o", "json"],
            "magic_item_list",
            json!({}),
        ),
        (
            "equipment-normal",
            vec!["magic-item", "show", "900001-invented-dagger"],
            "magic_item_show",
            json!({"slug":"900001-invented-dagger"}),
        ),
        (
            "equipment-normal",
            vec!["magic-item", "show", "900001"],
            "magic_item_show",
            json!({"id":"900001"}),
        ),
        (
            "equipment-normal",
            vec![
                "magic-item",
                "show",
                "900001-invented-dagger",
                "--include-raw-html",
            ],
            "magic_item_show",
            json!({"slug":"900001-invented-dagger","include_raw_html":true}),
        ),
    ] {
        let output = cli(scenario, &command);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let cli_value: Value = serde_json::from_slice(&output.stdout).expect("CLI JSON");
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages.iter().find(|m| m["id"] == 3).expect("response")["result"];
        assert_eq!(result["isError"], false, "{result}");
        let value: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().expect("text"))
                .expect("MCP JSON");
        assert_eq!(value, cli_value);
        if tool == "magic_item_list" && !value["entries"].as_array().expect("entries").is_empty() {
            assert_eq!(
                value["entries"][0]["notes"],
                if value["filters"]["homebrew"] == "only" {
                    ""
                } else {
                    "Invented bonus & versatile"
                }
            );
        }
        if tool == "magic_item_show" {
            assert_eq!(
                value.get("raw_html").is_some(),
                command.contains(&"--include-raw-html")
            );
            assert!(
                value["raw"]["description_html"]
                    .as_str()
                    .expect("description")
                    .contains("Complete second paragraph")
            );
            assert!(!value.to_string().contains("Outside UI"));
        }
        let tools = messages.iter().find(|m| m["id"] == 2).expect("tools")["result"]["tools"]
            .as_array()
            .expect("tools array");
        for name in ["magic_item_list", "magic_item_search", "magic_item_show"] {
            let tool = tools
                .iter()
                .find(|t| t["name"] == name)
                .expect("magic tool");
            assert_eq!(
                tool["annotations"]["readOnlyHint"],
                name == "magic_item_show"
            );
            assert_eq!(tool["annotations"]["destructiveHint"], false);
            let schema = &tool["inputSchema"];
            assert_eq!(schema["additionalProperties"], false);
            if name != "magic_item_show" {
                assert_eq!(schema["properties"]["homebrew"]["default"], "exclude");
                assert_eq!(
                    schema["$defs"]["HomebrewFilter"]["oneOf"]
                        .as_array()
                        .expect("catalog choices")
                        .iter()
                        .map(|choice| choice["const"].clone())
                        .collect::<Vec<_>>(),
                    vec![json!("exclude"), json!("only")]
                );
                assert_eq!(schema["properties"]["page"]["minimum"], 1);
                assert_eq!(schema["properties"]["page"]["maximum"], 1_000_000);
                for field in ["type_ids", "rarity_ids", "tag_ids"] {
                    assert_eq!(schema["properties"][field]["maxItems"], 50);
                    assert_eq!(schema["properties"][field]["uniqueItems"], true);
                }
            } else {
                assert!(
                    schema["required"]
                        .as_array()
                        .expect("required")
                        .contains(&json!("id"))
                );
                assert!(schema["properties"].get("page").is_none());
                assert!(schema["properties"].get("slug").is_none());
            }
        }
    }
    for (tool, args) in [
        ("magic_item_list", json!({"homebrew":"include"})),
        ("magic_item_list", json!({"homebrew":null})),
        (
            "magic_item_search",
            json!({"homebrew":"only","source_ids":[7]}),
        ),
        (
            "magic_item_list",
            json!({"homebrew":"only","source_category_ids":[1]}),
        ),
        (
            "magic_item_list",
            json!({"homebrew":"only","partnered_content":"no"}),
        ),
        ("magic_item_list", json!({"name":null})),
        ("magic_item_list", json!({"types":null})),
        ("magic_item_list", json!({"tags":[1]})),
        ("magic_item_list", json!({"rarities":["Rare","rare"]})),
        ("magic_item_list", json!({"type_ids":[9,9]})),
        ("magic_item_list", json!({"source_ids":[0]})),
        ("magic_item_list", json!({"effect_subtype_id":312})),
        ("magic_item_list", json!({"attunement":true})),
        ("magic_item_list", json!({"name":" padded"})),
        ("magic_item_list", json!({"page":0})),
        ("magic_item_list", json!({"unknown":1})),
        ("magic_item_show", json!({"id":"7:18"})),
        ("magic_item_show", json!({"slug":"0900001"})),
        ("magic_item_show", json!({"id":null})),
        (
            "magic_item_show",
            json!({"id":"900001","slug":"900001-invented-dagger"}),
        ),
        (
            "magic_item_show",
            json!({"slug":"900001-invented-dagger","page":1}),
        ),
        (
            "magic_item_show",
            json!({"slug":"900001-invented-dagger","include_raw_html":null}),
        ),
        (
            "magic_item_show",
            json!({"slug":"900001-invented-dagger","unknown":true}),
        ),
        ("magic_item_show", json!({"id":"18","page":1})),
        (
            "magic_item_show",
            json!({"id":"7:18","page":1,"tags":["Utility"]}),
        ),
    ] {
        let (output, messages) = mcp_tool("absent", tool, args, false);
        assert!(output.status.success());
        let response = messages.iter().find(|m| m["id"] == 3).expect("response");
        assert!(response.get("error").is_some() || response["result"]["isError"] == true);
        assert!(!response.to_string().contains("session_absent"));
    }
    for (scenario, id, diagnostic) in [
        (
            "equipment-denied",
            "900101-invented-dagger",
            "access_denied",
        ),
        (
            "equipment-detail-identity",
            "900001-invented-dagger",
            "invalid item search response",
        ),
        (
            "equipment-detail-layout",
            "900001-invented-dagger",
            "invalid item search response",
        ),
        (
            "equipment-detail-challenge",
            "900001-invented-dagger",
            "challenge",
        ),
        (
            "equipment-detail-unsafe",
            "900001-invented-dagger",
            "unsupported",
        ),
        (
            "equipment-detail-result-oversized",
            "900001-invented-dagger",
            "limit exceeded",
        ),
        (
            "equipment-denied",
            "900001-invented-dagger",
            "access_denied",
        ),
        (
            "equipment-rejected",
            "900001-invented-dagger",
            "session_rejected",
        ),
        (
            "equipment-expired",
            "900001-invented-dagger",
            "session_expired",
        ),
        (
            "equipment-malformed",
            "900001-invented-dagger",
            "invalid item search response",
        ),
        (
            "equipment-unsupported",
            "900001-invented-dagger",
            "challenge",
        ),
        (
            "equipment-oversized",
            "900001-invented-dagger",
            "authenticated_read_failed",
        ),
        ("equipment-normal", "900002-missing", "not found"),
    ] {
        let output = cli(scenario, &["magic-item", "show", id]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let cli_error = String::from_utf8(output.stderr).expect("CLI error");
        let (output, messages) = mcp_tool(scenario, "magic_item_show", json!({"slug":id}), false);
        assert!(output.status.success());
        let result = &messages.iter().find(|m| m["id"] == 3).expect("response")["result"];
        assert_eq!(result["isError"], true);
        let error = result["content"][0]["text"].as_str().expect("error");
        assert!(error.contains(diagnostic), "{error}");
        assert!(cli_error.contains(error));
    }
    let (output, messages) = mcp_tool(
        "equipment-denied",
        "magic_item_list",
        json!({"homebrew":"only"}),
        false,
    );
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let denied = &messages.iter().find(|m| m["id"] == 3).expect("response")["result"];
    assert_eq!(denied["isError"], true);
    assert!(
        denied["content"][0]["text"]
            .as_str()
            .expect("error")
            .contains("access_denied")
    );
    let (output, messages) = mcp_tool(
        "equipment-bad-filter",
        "magic_item_list",
        json!({"name":"absent"}),
        false,
    );
    assert!(output.status.success());
    assert_eq!(
        messages.iter().find(|m| m["id"] == 3).expect("response")["result"]["isError"],
        true
    );
    for (tool, args) in [
        ("magic_item_list", json!({})),
        ("magic_item_show", json!({"slug":"900001-invented-dagger"})),
    ] {
        let (output, messages) = mcp_tool("equipment-waiting", tool, args, true);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(messages.iter().any(|m| m["id"] == 4));
        assert!(
            !messages
                .iter()
                .any(|m| m["id"] == 3 && m["result"]["isError"] == false)
        );
    }
}

/// Checks shared feat CLI/MCP data, strict schemas, safe errors, and cancellation.
fn feat_contracts() {
    for (scenario, command, tool, arguments) in [
        (
            "feat-normal",
            vec!["feat", "list", "-o", "json"],
            "feat_list",
            json!({}),
        ),
        (
            "feat-empty",
            vec!["feat", "list", "-o", "json"],
            "feat_list",
            json!({}),
        ),
        (
            "feat-normal",
            vec!["feat", "show", "18"],
            "feat_show",
            json!({"id":"18"}),
        ),
        (
            "feat-normal",
            vec![
                "feat",
                "list",
                "-n",
                "literal & take=10",
                "--prerequisite-subtype-id",
                "240",
                "--tag-id",
                "7",
                "--tag-id",
                "8",
                "--source-id",
                "7",
                "--source-category-id",
                "8",
                "--partnered-content",
                "any",
                "-o",
                "json",
            ],
            "feat_list",
            json!({"name":"literal & take=10","prerequisite_subtype_id":240,"tag_ids":[7,8],
                "source_ids":[7],"source_category_ids":[8],"partnered_content":"any"}),
        ),
    ] {
        let output = cli(scenario, &command);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let cli_value: Value = serde_json::from_slice(&output.stdout).expect("CLI JSON");
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages.iter().find(|m| m["id"] == 3).expect("response")["result"];
        assert_eq!(result["isError"], false, "{result}");
        let value: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().expect("text"))
                .expect("MCP JSON");
        assert_eq!(value, cli_value);
        if tool == "feat_show" {
            assert_eq!(value["raw"]["future"]["nested"], json!([true, null, 3]));
            assert_eq!(value["repeatable_parent_id"], "17");
        } else {
            assert!(
                value
                    .as_array()
                    .expect("rows")
                    .iter()
                    .all(|v| v.get("raw").is_none())
            );
        }
        let tools = messages.iter().find(|m| m["id"] == 2).expect("discovery")["result"]["tools"]
            .as_array()
            .expect("tools");
        for name in ["feat_list", "feat_show"] {
            let tool = tools.iter().find(|t| t["name"] == name).expect("feat tool");
            let schema = &tool["inputSchema"];
            assert_eq!(schema["additionalProperties"], false);
            assert_eq!(tool["annotations"]["readOnlyHint"], true);
            if name == "feat_list" {
                assert_eq!(
                    schema["properties"]["prerequisite_subtype_id"]["type"],
                    "integer"
                );
                assert_eq!(schema["properties"]["tag_ids"]["maxItems"], 50);
                assert_eq!(schema["properties"]["tag_ids"]["uniqueItems"], true);
            } else {
                assert_eq!(schema["properties"]["id"]["pattern"], "^[1-9][0-9]{0,19}$");
            }
        }
    }
    for (tool, arguments) in [
        ("feat_list", json!({"page":1})),
        ("feat_list", json!({"name":null})),
        ("feat_list", json!({"tag_ids":null})),
        ("feat_list", json!({"tag_ids":[0]})),
        ("feat_list", json!({"tag_ids":[7,7]})),
        ("feat_list", json!({"name":" padded"})),
        ("feat_list", json!({"prerequisite_subtype_id":null})),
        ("feat_list", json!({"prerequisite_subtype_id":[7,8]})),
        ("feat_list", json!({"prerequisite_subtype_id":0})),
        ("feat_list", json!({"partnered_content":"false"})),
        ("feat_show", json!({"id":"01"})),
        ("feat_show", json!({"id":17})),
        ("feat_show", json!({"id":"17","unknown":true})),
    ] {
        let (output, messages) = mcp_tool("absent", tool, arguments, false);
        assert!(output.status.success());
        let response = messages.iter().find(|m| m["id"] == 3).expect("response");
        assert!(response.get("error").is_some() || response["result"]["isError"] == true);
        assert!(!response.to_string().contains("session_absent"));
    }
    for (scenario, action, id, diagnostic) in [
        ("feat-denied", "show", "17", "access_denied"),
        ("feat-rejected", "show", "17", "session_rejected"),
        ("feat-expired", "show", "17", "session_expired"),
        ("feat-malformed", "show", "17", "invalid feat response"),
        ("feat-incomplete", "show", "17", "not complete"),
        ("feat-duplicate", "show", "17", "conflicting"),
        ("feat-invalid-source", "show", "17", "invalid feat response"),
        ("feat-unsupported", "show", "17", "unsupported"),
        ("feat-oversized", "show", "17", "BodyTooLarge"),
        ("feat-normal", "show", "999", "not found"),
        ("feat-denied", "list", "", "access_denied"),
        ("feat-incomplete", "list", "", "unsupported"),
    ] {
        let (command, tool, arguments) = if action == "show" {
            (vec!["feat", action, id], "feat_show", json!({"id":id}))
        } else {
            (vec!["feat", action, "-o", "json"], "feat_list", json!({}))
        };
        let output = cli(scenario, &command);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let cli_error = String::from_utf8(output.stderr).expect("diagnostic");
        assert!(cli_error.contains(diagnostic), "{cli_error}");
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        let result = &messages.iter().find(|m| m["id"] == 3).expect("response")["result"];
        assert_eq!(result["isError"], true, "{result}");
        let error = result["content"][0]["text"].as_str().expect("error");
        assert!(error.contains(diagnostic), "{error}");
        assert!(cli_error.contains(error));
    }
    for (tool, args) in [("feat_list", json!({})), ("feat_show", json!({"id":"17"}))] {
        let (output, messages) = mcp_tool("feat-waiting", tool, args, true);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(messages.iter().any(|m| m["id"] == 4));
        assert!(
            !messages
                .iter()
                .any(|m| m["id"] == 3 && m["result"]["isError"] == false)
        );
    }
}

/// Checks spell CLI/MCP parity, strict inputs, no partial output, and cancellation.
fn spell_contracts() {
    for (scenario, command, tool, arguments) in [
        (
            "spell-normal",
            vec!["spell", "list", "-o", "json"],
            "spell_list",
            json!({}),
        ),
        (
            "spell-empty",
            vec!["spell", "list", "-o", "json"],
            "spell_list",
            json!({}),
        ),
        (
            "spell-next",
            vec![
                "spell",
                "list",
                "--class-id",
                "17",
                "--class-id",
                "18",
                "--level",
                "0",
                "--level",
                "9",
                "--verbal",
                "false",
                "--concentration",
                "true",
                "--ritual",
                "false",
                "-o",
                "json",
            ],
            "spell_list",
            json!({"class_ids":[17,18],"levels":[0,9],"verbal":false,"concentration":true,"ritual":false}),
        ),
        (
            "spell-normal",
            vec!["spell", "list", "--page", "2", "--level", "9", "-o", "json"],
            "spell_list",
            json!({"page":2,"levels":[9]}),
        ),
        (
            "spell-normal",
            vec![
                "spell",
                "list",
                "--school-id",
                "9",
                "--school-id",
                "10",
                "-o",
                "json",
            ],
            "spell_list",
            json!({"school_ids":[9,10]}),
        ),
        (
            "spell-normal",
            vec!["spell", "show", "900001-invented-spell"],
            "spell_show",
            json!({"slug":"900001-invented-spell"}),
        ),
        (
            "spell-normal",
            vec![
                "spell",
                "show",
                "900001-invented-spell",
                "--include-raw-html",
            ],
            "spell_show",
            json!({"slug":"900001-invented-spell","include_raw_html":true}),
        ),
        (
            "spell-normal",
            vec!["spell", "show", "900001-invented-spell"],
            "spell_show",
            json!({"slug":"900001-invented-spell","include_raw_html":false}),
        ),
    ] {
        let cli = cli(scenario, &command);
        assert!(
            cli.status.success(),
            "{}",
            String::from_utf8_lossy(&cli.stderr)
        );
        assert!(cli.stderr.is_empty());
        let cli_value: Value = serde_json::from_slice(&cli.stdout).expect("CLI JSON");
        let (output, messages) = mcp_tool(scenario, tool, arguments, false);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages.iter().find(|m| m["id"] == 3).expect("response")["result"];
        assert_ne!(result["isError"], true, "{result}");
        let mcp_value: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().expect("text"))
                .expect("MCP JSON");
        assert_eq!(cli_value, mcp_value);
        if tool == "spell_show" {
            assert_eq!(mcp_value["raw"]["casting_time"], "1 invented action");
            assert_eq!(
                mcp_value["raw"]["description_html"],
                "<p>Synthetic <strong>spell</strong> detail.</p>"
            );
            if command.contains(&"--include-raw-html") {
                assert!(
                    mcp_value["raw_html"]
                        .as_str()
                        .expect("HTML")
                        .contains("data-future")
                );
            } else {
                assert!(mcp_value.get("raw_html").is_none());
            }
        }
    }
    for (scenario, action) in [
        ("denied", "list"),
        ("rejected", "list"),
        ("expired", "list"),
        ("malformed", "list"),
        ("incomplete", "list"),
        ("missing-next-href", "list"),
        ("duplicate", "list"),
        ("limit", "list"),
        ("oversized", "list"),
        ("redirect", "list"),
        ("missing", "show"),
        ("unsupported", "show"),
        ("wrong-identity", "show"),
        ("wrong-canonical", "show"),
        ("missing-markers", "show"),
        ("unsafe-detail", "show"),
    ] {
        let scenario = format!("spell-{scenario}");
        let command = if action == "list" {
            vec!["spell", "list", "-o", "json"]
        } else {
            vec!["spell", "show", "900001-invented-spell"]
        };
        let cli = cli(&scenario, &command);
        assert_eq!(cli.status.code(), Some(1), "{scenario}");
        assert!(cli.stdout.is_empty(), "{scenario}");
        let (output, messages) = mcp_tool(
            &scenario,
            if action == "list" {
                "spell_list"
            } else {
                "spell_show"
            },
            if action == "list" {
                json!({})
            } else {
                json!({"slug":"900001-invented-spell"})
            },
            false,
        );
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let result = &messages
            .iter()
            .find(|m| m["id"] == 3)
            .expect("error response")["result"];
        assert_eq!(result["isError"], true);
        assert_eq!(
            String::from_utf8_lossy(&cli.stderr).trim(),
            format!(
                "error: {}",
                result["content"][0]["text"].as_str().expect("error")
            )
        );
    }
    for (tool, arguments) in [
        ("spell_list", json!({"unknown":1})),
        ("spell_list", json!({"name":null})),
        ("spell_list", json!({"verbal":null})),
        ("spell_list", json!({"class_ids":[17,17]})),
        ("spell_list", json!({"levels":[10]})),
        ("spell_list", json!({"levels":[0,0]})),
        ("spell_list", json!({"school_ids":[2]})),
        ("spell_list", json!({"school_ids":[11]})),
        ("spell_list", json!({"page":0})),
        ("spell_show", json!({"slug":"17"})),
        ("spell_show", json!({"slug":"01-invented"})),
        ("spell_show", json!({"slug":"17-a%2fb"})),
        (
            "spell_show",
            json!({"slug":"https://www.dndbeyond.com/spells/17-a"}),
        ),
        ("spell_show", json!({"slug":"17-a","unknown":1})),
        ("spell_show", json!({"slug":"17-a","include_raw_html":null})),
        (
            "spell_show",
            json!({"slug":"17-a","include_raw_html":"true"}),
        ),
    ] {
        let (output, messages) = mcp_tool("absent", tool, arguments, false);
        assert!(output.status.success());
        let result = &messages
            .iter()
            .find(|m| m["id"] == 3)
            .expect("strict response")["result"];
        assert_eq!(result["isError"], true);
        assert!(!result.to_string().contains("session_absent"));
    }
    for format in ["table", "tsv"] {
        let output = cli("spell-normal", &["spell", "list", "-o", format]);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(String::from_utf8_lossy(&output.stdout).contains("next_page"));
        let output = cli(
            "spell-normal",
            &["spell", "list", "-o", format, "--no-headers"],
        );
        assert!(output.status.success());
        assert!(!String::from_utf8_lossy(&output.stdout).contains("next_page"));
    }
    for (tool, args) in [
        ("spell_list", json!({})),
        ("spell_show", json!({"slug":"900001-invented-spell"})),
    ] {
        let (output, messages) = mcp_tool("spell-waiting", tool, args, true);
        assert!(output.status.success());
        assert!(messages.iter().any(|m| m["id"] == 4));
        assert!(
            !messages
                .iter()
                .any(|m| m["id"] == 3 && m["result"]["isError"] == false)
        );
    }
}

/// Selects a synthetic child before running parent checks; no native entry is accessed.
fn main() {
    let mut arguments = std::env::args().skip(1);
    match arguments.next().as_deref() {
        Some("--spell-contracts") => spell_contracts(),
        Some("--monster-contracts") => monster_contracts(),
        Some("--equipment-contracts") => equipment_contracts(),
        Some("--magic-item-contracts") => magic_item_contracts(),
        Some("--cli-child") => {
            let name = arguments.next().expect("scenario");
            let session = session(&name);
            if matches!(
                name.as_str(),
                "equipment-roundtrip" | "equipment-homebrew-roundtrip"
            ) {
                let mut listed = Vec::new();
                let mut errors = Vec::new();
                let list = if name == "equipment-homebrew-roundtrip" {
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
                    &mut std::io::empty(),
                    &mut listed,
                    &mut errors,
                );
                assert_eq!(code, 0, "synthetic list-to-show setup failed");
                assert!(errors.is_empty());
            }
            let args = std::iter::once("beyond-gate".to_owned()).chain(arguments);
            let code = beyond_gate_cli::run_with_session_input(
                args,
                &beyond_gate_cli::LiveReads,
                &session,
                &mut std::io::empty(),
                &mut std::io::stdout().lock(),
                &mut std::io::stderr().lock(),
            );
            if name
                .strip_prefix("process-")
                .unwrap_or(&name)
                .starts_with("monster-")
            {
                let routes = monster_fixture::routes(&session);
                assert_monster_routes(&routes);
            }
            drop(session);
            std::process::exit(code);
        }
        Some("--mcp-child") => {
            let name = arguments.next().expect("scenario");
            let session = session(&name);
            let routes = name
                .strip_prefix("process-")
                .unwrap_or(&name)
                .starts_with("monster-")
                .then(|| monster_fixture::route_log(&session));
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("runtime");
            runtime.block_on(async {
                let service = beyond_gate_mcp::BeyondGateServer::with_session(session)
                    .serve(stdio())
                    .await
                    .expect("serve");
                service.waiting().await.expect("EOF");
            });
            if let Some(routes) = routes {
                let routes = routes.lock().expect("source paths");
                assert_monster_routes(&routes);
            }
        }
        _ => {
            process_input_contracts();
            contracts();
            library_contracts();
            book_contracts(false);
            book_contracts(true);
            character_campaign_contracts();
            class_table_limit_contracts();
            class_contracts();
            species_contracts();
            monster_contracts();
            background_contracts();
            background_table_limit_contracts();
            spell_contracts();
            feat_contracts();
            equipment_contracts();
            magic_item_contracts();
            item_search_contracts();
        }
    }
}

/// Checks all equipment and magic list filters and retained website search parity.
fn item_search_contracts() {
    let equipment_args = json!({"name":"Invented dagger","cost_min":2.0,"cost_max":2.0,"weight_min":2.0,"weight_max":2.0,
                "source_ids":[44],"source_category_ids":[1]});
    let magic_args = json!({"homebrew":"exclude","name":"Invented dagger","type_ids":[9],"rarity_ids":[2,3],"tag_ids":[7],"magic_bonuses":[1],
                "effect_type_id":1,"effect_subtype_id":312,"weapon_subtype_ids":[9],"armor_subtype_ids":[1],"condition_ids":[1],
                "attached_spell_ids":[2618844],"source_ids":[44],"source_category_ids":[1],
                "attunement":"yes","charges":"yes","partnered_content":"any"});
    for (command, tool, args) in [
        (
            vec![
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
            ],
            "equipment_list",
            equipment_args,
        ),
        (
            vec![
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
            ],
            "magic_item_list",
            magic_args,
        ),
        (
            vec!["magic-item", "search", "-o", "json"],
            "magic_item_search",
            json!({}),
        ),
        (
            vec!["equipment", "search", "--page", "2", "-o", "json"],
            "equipment_search",
            json!({"page":2}),
        ),
    ] {
        let output = cli("equipment-normal", &command);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let value: Value = serde_json::from_slice(&output.stdout).expect("CLI JSON");
        if tool == "magic_item_list" || tool == "equipment_list" {
            assert_eq!(value["filters"], args);
            let mut search = command.clone();
            search[1] = "search";
            let output = cli("equipment-normal", &search);
            assert!(output.status.success());
            assert_eq!(
                value,
                serde_json::from_slice::<Value>(&output.stdout).expect("search JSON")
            );
        }
        let (output, messages) = mcp_tool("equipment-normal", tool, args, false);
        let result = tool_result(&output, &messages);
        assert_eq!(result["isError"], false);
        let mcp: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().expect("MCP JSON"))
                .expect("result");
        assert_eq!(value, mcp);
    }
    for tool in ["equipment_list", "equipment_search", "magic_item_search"] {
        let (output, messages) = mcp_tool("equipment-empty", tool, json!({}), false);
        let result = tool_result(&output, &messages);
        let value: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().expect("JSON"))
                .expect("result");
        assert_eq!(value["entries"], json!([]));
        for args in [
            json!({"page":0}),
            json!({"name":null}),
            json!({"unknown":1}),
            json!({"source_ids":[1,1]}),
            json!({"source_ids":[0]}),
        ] {
            let (output, messages) = mcp_tool("equipment-normal", tool, args, false);
            assert!(output.status.success());
            let response = messages.iter().find(|m| m["id"] == 3).expect("response");
            assert!(response.get("error").is_some() || response["result"]["isError"] == true);
        }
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
            let (output, messages) =
                mcp_tool(&format!("equipment-{scenario}"), tool, json!({}), false);
            let result = tool_result(&output, &messages);
            assert_eq!(result["isError"], true, "{scenario}");
        }
    }
    let (output, messages) = mcp_tool(
        "equipment-normal",
        "magic_item_search",
        json!({"effect_type_id":1,"effect_subtype_id":51}),
        false,
    );
    let result = tool_result(&output, &messages);
    assert_eq!(result["isError"], true);
}
