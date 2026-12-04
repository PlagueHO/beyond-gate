//! CLI parsing and presentation for shared reads, with an offline test boundary.
//!
//! Resource reads use the shared core session. Class/subclass reads expose
//! metadata only. Synthetic source selection belongs only to test processes.

mod browser_setup;
mod command;
mod error;
mod hidden_input;
mod logo;
mod mcp;
mod output;

#[cfg(windows)]
mod login;

/// Presents one pairing key only on an interactive, owned terminal screen.
pub mod pairing;

use std::{
    ffi::OsString,
    io::{self, BufRead, Write},
};

use beyond_gate_core::{
    auth::{
        self, SessionStatus,
        establishment::{
            EstablishmentError, LoginControl, SavedSession, SessionEstablishmentInput,
            establish_session,
        },
        input::{SESSION_ENV_VAR, SessionSource},
        session::Session,
    },
    background::{self, BackgroundError, BackgroundQuery},
    book::{self, BookError, BookOutline, SectionChunk, SectionCursor, SectionRequest},
    character_campaign::{
        self, Campaign, CampaignSnapshot, Character, CharacterCampaignError, CharacterSnapshot,
    },
    class_catalog::{self, ClassCatalogError, ClassKind},
    feat::{self, FeatError, FeatQuery},
    item_catalog::{self, ItemError, ItemKind, ItemQuery},
    item_search::{self, EquipmentSearchQuery, MagicItemSearchQuery, SearchError},
    library::{self, LibraryError, LibrarySnapshot},
    monster::{self, MonsterError},
    species::{self, SpeciesError},
    spell::{self, SpellError, SpellQuery},
};
use clap::ArgMatches;
use clap_complete::Shell;
use serde_json::{Value, json};

pub use command::command;
use error::Failure;
use output::ListOptions;

/// Maximum catalog table bytes, including escaped cells, padding, and framing.
const MAX_CATALOG_TABLE_BYTES: usize = 8 * 1024 * 1024;

/// Defers a validated resource operation until its session source is selected.
type PreparedRead<'a> = Box<dyn FnOnce(&Session) -> Result<Vec<u8>, Failure> + 'a>;

/// Selects supplied input for an explicit protected save, never a browser fallback.
enum SaveInput {
    Prompt,
    Environment,
}

/// Supplies shared resource reads and explicit login/import saves for the command runner.
///
/// Production uses [`LiveReads`]. Tests supply synthetic core results without
/// adding account credentials, fixture flags, or environment modes to the CLI.
pub trait ReadOperations {
    /// Searches one equipment website page using the shared bounded reader.
    ///
    /// # Errors
    ///
    /// Preserves typed selector, access, markup, and pagination failures.
    fn search_equipment<'a>(
        &self,
        session: &'a Session,
        query: &'a EquipmentSearchQuery,
    ) -> impl std::future::Future<Output = Result<Value, SearchError>> {
        item_search::equipment(session, query)
    }

    /// Searches one magic-item website page without API fallback or continuation.
    ///
    /// # Errors
    ///
    /// Preserves typed source, session, input, and unsupported-filter failures.
    fn search_magic_items<'a>(
        &self,
        session: &'a Session,
        query: &'a MagicItemSearchQuery,
    ) -> impl std::future::Future<Output = Result<Value, SearchError>> {
        item_search::magic_items(session, query)
    }

    /// Validates supplied login/import input and performs its single protected save.
    ///
    /// Tests can inject a loopback service and synthetic store without product
    /// fixture arguments or native credential access.
    ///
    /// # Errors
    ///
    /// Preserves the shared validation, cancellation, and uncertain-save errors.
    fn establish_session(
        &self,
        input: SessionEstablishmentInput,
        control: LoginControl,
    ) -> impl std::future::Future<Output = Result<SavedSession, EstablishmentError>> {
        establish_session(input, control)
    }

    /// Reads one canonical magic website detail through the shared cookie reader.
    ///
    /// # Errors
    ///
    /// Preserves input, access, identity, content, and source failures.
    fn show_magic_item<'a>(
        &self,
        session: &'a Session,
        slug: &'a str,
    ) -> impl std::future::Future<Output = Result<Value, SearchError>> {
        item_search::show_magic_item(session, slug)
    }

    /// Reads one validated mixed source page through the shared equipment core.
    ///
    /// # Errors
    ///
    /// Preserves source, session, input, classification, and page failures.
    fn list_equipment<'a>(
        &self,
        session: &'a Session,
        query: &'a ItemQuery,
    ) -> impl std::future::Future<Output = Result<Value, ItemError>> {
        item_catalog::list(session, query)
    }

    /// Reads checked equipment HTML through a complete slug or last-result public hint.
    ///
    /// # Errors
    ///
    /// Preserves hint, identity, content, access, and source failures.
    fn show_equipment<'a>(
        &self,
        session: &'a Session,
        key: &'a str,
    ) -> impl std::future::Future<Output = Result<Value, SearchError>> {
        item_search::show_equipment(session, key)
    }

    /// Reads one explicit spell page through the shared core.
    ///
    /// # Errors
    ///
    /// Preserves typed input, access, session, response, and limit failures.
    fn list_spells<'a>(
        &self,
        session: &'a Session,
        query: &'a SpellQuery,
    ) -> impl std::future::Future<Output = Result<Value, SpellError>> {
        spell::list(session, query)
    }

    /// Reads structured spell fields and their selected untrusted HTML through the shared core.
    ///
    /// # Errors
    ///
    /// Preserves typed missing, unsupported, denied, session, and limit failures.
    fn show_spell<'a>(
        &self,
        session: &'a Session,
        slug: &'a str,
    ) -> impl std::future::Future<Output = Result<Value, SpellError>> {
        spell::show(session, slug)
    }

    /// Reads bounded feat metadata through the shared website contract.
    ///
    /// # Errors
    ///
    /// Preserves typed input, access, malformed, incomplete, and limit failures.
    fn list_feats<'a>(
        &self,
        session: &'a Session,
        query: &'a FeatQuery,
    ) -> impl std::future::Future<Output = Result<Value, FeatError>> {
        feat::list(session, query)
    }

    /// Delegates fresh checked collection selection to the shared feat reader.
    ///
    /// # Errors
    ///
    /// Preserves missing, malformed, incomplete, access, and source failures.
    fn show_feat<'a>(
        &self,
        session: &'a Session,
        id: &'a str,
    ) -> impl std::future::Future<Output = Result<Value, FeatError>> {
        feat::show(session, id)
    }

    /// Lists species metadata from the fixed bounded public website page.
    ///
    /// # Errors
    ///
    /// Returns shared malformed, incomplete, duplicate, access, session, or limit failures.
    fn list_species(
        &self,
        session: &Session,
    ) -> impl std::future::Future<Output = Result<Value, SpeciesError>> {
        species::list(session)
    }
    /// Shows one selected species with unchanged raw source fields.
    ///
    /// # Errors
    ///
    /// Returns shared invalid-input, missing, access, session, or source failures.
    fn show_species(
        &self,
        session: &Session,
        id: &str,
    ) -> impl std::future::Future<Output = Result<Value, SpeciesError>> {
        species::show(session, id)
    }
    /// Reads background metadata with the shared verified website filters.
    ///
    /// # Errors
    ///
    /// Returns shared source, session, input, completeness, or limit failures.
    fn list_backgrounds(
        &self,
        session: &Session,
        query: &BackgroundQuery,
    ) -> impl std::future::Future<Output = Result<Value, BackgroundError>> {
        background::list(session, query)
    }
    /// Selects one unchanged background from a fresh complete source collection.
    ///
    /// # Errors
    ///
    /// Returns shared missing, denied, incomplete, source, or bound failures.
    fn show_background(
        &self,
        session: &Session,
        id: &str,
    ) -> impl std::future::Future<Output = Result<Value, BackgroundError>> {
        background::show(session, id)
    }
    /// Resolves one checked record and at most one supported HTML page.
    ///
    /// # Errors
    ///
    /// Preserves source selection, access, session, identity, and limit failures.
    fn show_html<'a>(
        &self,
        session: &'a Session,
        request: &'a beyond_gate_core::record_html::Request,
    ) -> impl std::future::Future<
        Output = Result<
            beyond_gate_core::record_html::ReadResult,
            beyond_gate_core::record_html::HtmlError,
        >,
    > {
        beyond_gate_core::record_html::read(session, request)
    }
    /// Reads one explicit monster page with shared access and continuation semantics.
    ///
    /// # Errors
    ///
    /// Returns shared input, session, source, access, pagination, or bound failures.
    fn list_monsters(
        &self,
        session: &Session,
        query: &monster::MonsterQuery,
    ) -> impl std::future::Future<Output = Result<Value, MonsterError>> {
        monster::list(session, query)
    }
    /// Reads one selected raw monster after a fresh source grant.
    ///
    /// # Errors
    ///
    /// Returns shared missing, denied, unsupported-access, source, or input failures.
    fn show_monster(
        &self,
        session: &Session,
        id: &str,
        raw: bool,
    ) -> impl std::future::Future<Output = Result<Value, MonsterError>> {
        monster::show(session, id, raw)
    }
    /// Lists metadata only, preserving the shared catalog failures.
    ///
    /// # Errors
    ///
    /// Returns invalid input, discovery, source, session, or bound failures.
    fn list_classes(
        &self,
        session: &Session,
        kind: ClassKind,
        name: Option<&str>,
        class_id: Option<&str>,
    ) -> impl std::future::Future<Output = Result<Value, ClassCatalogError>> {
        class_catalog::list(session, kind, name, class_id)
    }
    /// Shows one metadata projection, never a raw definition.
    ///
    /// # Errors
    ///
    /// Returns shared discovery, missing-record, or ambiguity failures.
    fn show_class(
        &self,
        session: &Session,
        kind: ClassKind,
        id: &str,
        class_id: Option<&str>,
    ) -> impl std::future::Future<Output = Result<Value, ClassCatalogError>> {
        class_catalog::show(session, kind, id, class_id)
    }
    /// Lists characters, or returns the typed shared failure.
    ///
    /// # Errors
    ///
    /// Returns source, validation, access, or unsupported-operation failures.
    fn list_characters(
        &self,
        session: &Session,
    ) -> impl std::future::Future<Output = Result<CharacterSnapshot, CharacterCampaignError>> {
        character_campaign::list_characters(session)
    }
    /// Reads one explicitly selected character without interpreting its rules.
    ///
    /// # Errors
    ///
    /// Returns the shared read failure without an empty-result fallback.
    fn get_character(
        &self,
        session: &Session,
        id: &str,
    ) -> impl std::future::Future<Output = Result<Character, CharacterCampaignError>> {
        character_campaign::get_character(session, id)
    }
    /// Lists campaigns while preserving their supplied character associations.
    ///
    /// # Errors
    ///
    /// Returns the shared discovery failure without partial results.
    fn list_campaigns(
        &self,
        session: &Session,
        active_only: bool,
    ) -> impl std::future::Future<Output = Result<CampaignSnapshot, CharacterCampaignError>> {
        character_campaign::list_campaigns(session, active_only)
    }
    /// Reads one explicitly selected campaign.
    ///
    /// # Errors
    ///
    /// Returns the shared read failure without an empty-result fallback.
    fn get_campaign(
        &self,
        session: &Session,
        id: &str,
    ) -> impl std::future::Future<Output = Result<Campaign, CharacterCampaignError>> {
        character_campaign::get_campaign(session, id)
    }
    /// Lists library metadata without granting later book access.
    ///
    /// # Errors
    ///
    /// Returns the shared discovery failure without partial results.
    fn discover_library(
        &self,
        session: &Session,
    ) -> impl std::future::Future<Output = Result<LibrarySnapshot, LibraryError>> {
        library::discover_library(session)
    }
    /// Reads navigation for one book after its source checks current access.
    ///
    /// # Errors
    ///
    /// Returns the shared outline failure without partial navigation.
    fn get_book_outline(
        &self,
        session: &Session,
        id: &str,
    ) -> impl std::future::Future<Output = Result<BookOutline, BookError>> {
        book::get_book_outline(session, id)
    }
    /// Reads one bounded chunk after a fresh access check, never auto-continuing.
    ///
    /// # Errors
    ///
    /// Returns the shared access, source, or continuation failure.
    fn read_book_section(
        &self,
        session: &Session,
        request: SectionRequest<'_>,
    ) -> impl std::future::Future<Output = Result<SectionChunk, BookError>> {
        book::read_book_section(session, request)
    }
}

/// Starts the MCP server or registers it with one supported local client.
fn execute_mcp(
    matches: &ArgMatches,
    stdin: &mut impl BufRead,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32 {
    let Some((action, arguments)) = matches.subcommand() else {
        return report(
            &Failure::Usage("Select `mcp start` or `mcp install`."),
            stderr,
        );
    };
    match action {
        "start" => match mcp::start_server() {
            Ok(status) => status.code().unwrap_or(1),
            Err(error) => report(&Failure::Mcp(error), stderr),
        },
        "install" => {
            let client = match arguments.get_one::<String>("client").map(String::as_str) {
                Some("vscode") => mcp::Client::Vscode,
                Some("claude-code") => mcp::Client::ClaudeCode,
                Some("copilot-cli") => mcp::Client::CopilotCli,
                _ => {
                    return report(&Failure::Usage("Select a supported MCP client."), stderr);
                }
            };
            let executable = match mcp::companion_executable() {
                Ok(path) => path,
                Err(error) => return report(&Failure::Mcp(error), stderr),
            };
            let preview_only = arguments.get_flag("dry-run");
            match mcp::install(client, &executable, preview_only, stdin, stdout) {
                Ok(()) => match stdout.flush() {
                    Ok(()) => 0,
                    Err(error) => report(&Failure::Output(error), stderr),
                },
                Err(error) => report(&Failure::Mcp(error), stderr),
            }
        }
        _ => report(
            &Failure::Usage("Select `mcp start` or `mcp install`."),
            stderr,
        ),
    }
}

/// Delegates resource operations to the core's explicit live-read boundary.
pub struct LiveReads;

impl ReadOperations for LiveReads {}

/// Enumerates only the supported local auth operations.
#[derive(Clone, Copy)]
enum AuthAction {
    Login,
    Status,
    Logout,
    Validate,
}

/// Converts clap's validated nested command into a local auth action.
fn auth_action(matches: &ArgMatches) -> Option<AuthAction> {
    match matches.subcommand_matches("auth")?.subcommand_name()? {
        "login" => Some(AuthAction::Login),
        "status" => Some(AuthAction::Status),
        "logout" => Some(AuthAction::Logout),
        "validate" => Some(AuthAction::Validate),
        _ => None,
    }
}

/// Describes local presence without implying upstream usability or expiry.
fn status_message(status: SessionStatus) -> &'static str {
    match status {
        SessionStatus::Absent => "absent: no local Beyond Gate session is stored.",
        SessionStatus::StoredUnverified => {
            "stored-unverified: local session material exists; upstream usability is not checked; expiry is unknown."
        }
        SessionStatus::ProvidedUnverified => {
            "provided-unverified: process-only input; upstream usability is not checked; expiry is unknown."
        }
    }
}

/// Parses and executes one command, keeping result data separate from diagnostics.
///
/// Returns 0 on success, 1 on operation/output failure, 2 on invalid usage, or
/// the child status for `mcp start`.
/// Help, version, completions, and resource parsing never open native storage.
/// Explicit authentication commands and book list can access protected credentials.
/// Output failures return 1, including when stderr itself cannot be written.
/// The no-argument logo includes ANSI styles; the native entry point adapts stderr
/// to terminal capabilities. Custom callers can use anstream to strip those styles.
pub fn run<I, T>(
    arguments: I,
    reads: &impl ReadOperations,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let mut stdin = io::stdin().lock();
    run_with_input(arguments, reads, &mut stdin, stdout, stderr)
}

/// Parses and executes one command with an explicit input stream.
///
/// The input stream is used only by local setup confirmation. All other
/// commands keep their existing storage and output behavior.
pub fn run_with_input<I, T>(
    arguments: I,
    reads: &impl ReadOperations,
    stdin: &mut impl BufRead,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    run_with_session_input(
        arguments,
        reads,
        &Session::from_environment(),
        stdin,
        stdout,
        stderr,
    )
}

/// Runs the shipped parser and presentation with an explicitly owned core session.
///
/// Tests can supply a synthetic core session without fixture flags or credentials
/// in product arguments. Construction does not open storage or contact a service.
pub fn run_with_session_input<I, T>(
    arguments: I,
    reads: &impl ReadOperations,
    session: &Session,
    stdin: &mut impl BufRead,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let arguments: Vec<OsString> = arguments.into_iter().map(Into::into).collect();
    let no_arguments = arguments.len() <= 1;
    let matches = match command().try_get_matches_from(&arguments) {
        Ok(matches) => matches,
        Err(error) => {
            let code = if error.exit_code() == 0 { 0 } else { 2 };
            if code != 0
                && let Some(message) = safe_auth_usage(&arguments)
            {
                return report(&Failure::Usage(message), stderr);
            }
            let bytes = error.to_string();
            let result = if error.use_stderr() {
                if no_arguments {
                    logo::write(stderr).and_then(|()| write_output(stderr, bytes.as_bytes()))
                } else {
                    write_output(stderr, bytes.as_bytes())
                }
            } else {
                write_output(stdout, bytes.as_bytes())
            };
            return match result {
                Ok(()) => code,
                Err(error) => report(&error, stderr),
            };
        }
    };
    if matches.get_flag("auth-prompt") {
        let allowed = matches!(auth_action(&matches), Some(AuthAction::Validate))
            || matches!(
                matches.subcommand_name(),
                Some(
                    "character"
                        | "campaign"
                        | "book"
                        | "class"
                        | "subclass"
                        | "monster"
                        | "spell"
                        | "equipment"
                        | "magic-item"
                        | "feat"
                        | "background"
                        | "species"
                )
            );
        if !allowed {
            let message = if matches!(auth_action(&matches), Some(AuthAction::Login)) {
                "Use auth login --prompt to validate and save hidden input. --auth-prompt is process-only and is not valid for login."
            } else {
                "--auth-prompt is only valid for a resource read or auth validate."
            };
            return report(&Failure::Usage(message), stderr);
        }
    }
    if let Some(input) = supplied_save_input(&matches) {
        return match save_supplied_session(input, reads, stderr)
            .and_then(|bytes| write_output(stdout, &bytes))
        {
            Ok(()) => 0,
            Err(error) => report(&error, stderr),
        };
    }
    if let Some(("mcp", arguments)) = matches.subcommand() {
        return execute_mcp(arguments, stdin, stdout, stderr);
    }
    if let Some(arguments) = matches.subcommand_matches("auth")
        && matches!(arguments.subcommand_name(), Some("install" | "uninstall"))
    {
        return match browser_setup::run(arguments, stdin, stdout) {
            Ok(()) => 0,
            Err(error) => report(&Failure::BrowserSetup(error), stderr),
        };
    }
    let result = if matches.get_flag("auth-prompt") {
        let prepared: Result<PreparedRead<'_>, Failure> =
            if matches!(auth_action(&matches), Some(AuthAction::Validate)) {
                Ok(Box::new(|selected| execute(&matches, reads, selected)))
            } else {
                prepare_resource(&matches, reads)
            };
        prepared.and_then(|operation| {
            let selected = session.prompt_source(hidden_input::read(stderr)?);
            operation(&selected)
        })
    } else {
        execute(&matches, reads, session)
    };
    match result.and_then(|bytes| write_output(stdout, &bytes)) {
        Ok(()) => 0,
        Err(error) => report(&error, stderr),
    }
}

/// Omits rejected credential arguments from authentication usage diagnostics.
fn safe_auth_usage(arguments: &[OsString]) -> Option<&'static str> {
    if arguments.iter().skip(1).any(|argument| {
        argument == "--auth-key" || argument.to_string_lossy().starts_with("--auth-key=")
    }) {
        return Some(
            "Credential-value arguments such as --auth-key are not supported. Use auth login --prompt or auth login --from-env.",
        );
    }
    let mut path = arguments
        .iter()
        .skip(1)
        .filter(|argument| *argument != "--auth-prompt");
    if path.next().is_some_and(|argument| argument == "auth")
        && path
            .next()
            .is_some_and(|argument| argument == "login" || argument == "import")
    {
        Some(
            "Invalid login/import arguments. Select one input method and pass no credential values. Use auth login --help or auth import --help.",
        )
    } else {
        None
    }
}

/// Resolves only explicit supplied-input saves; absent login selectors keep browser pairing.
fn supplied_save_input(matches: &ArgMatches) -> Option<SaveInput> {
    let (name, arguments) = matches.subcommand_matches("auth")?.subcommand()?;
    match name {
        "login" | "import" if arguments.get_flag("prompt") => Some(SaveInput::Prompt),
        "login" if arguments.get_flag("from-env") => Some(SaveInput::Environment),
        "import" => Some(SaveInput::Environment),
        _ => None,
    }
}

/// Validates supplied login/import input and preserves uncertain-write evidence on Ctrl+C.
fn save_supplied_session(
    selection: SaveInput,
    operations: &impl ReadOperations,
    stderr: &mut impl Write,
) -> Result<Vec<u8>, Failure> {
    let input = match selection {
        SaveInput::Prompt => SessionEstablishmentInput::from_prompt(hidden_input::read(stderr)?),
        SaveInput::Environment => {
            SessionEstablishmentInput::from_environment_value(std::env::var_os(SESSION_ENV_VAR))
        }
    }
    .map_err(Failure::Establishment)?;
    let saved = execute_session(async {
        let control = LoginControl::for_import(
            tokio::time::Instant::now() + std::time::Duration::from_secs(30),
        )
        .map_err(Failure::Establishment)?;
        let cancellation = control.cancellation();
        tokio::select! {
            biased;
            signal = tokio::signal::ctrl_c() => {
                signal.map_err(Failure::Signal)?;
                Err(Failure::ImportOutcome(cancellation.cancel_outcome()))
            }
            result = operations.establish_session(input, control) => result.map_err(Failure::Establishment),
        }
    })?;
    Ok(format!(
        "saved: Beyond Gate session; validation={}; expiry={}.\n",
        saved.validation_evidence(),
        saved.expiry_evidence(),
    )
    .into_bytes())
}

/// Writes and flushes through a fallible path rather than panic-prone print macros.
fn write_output(writer: &mut impl Write, bytes: &[u8]) -> Result<(), Failure> {
    writer
        .write_all(bytes)
        .and_then(|()| writer.flush())
        .map_err(Failure::Output)
}

/// Reports one safe failure, returning nonzero even when diagnostics cannot be written.
fn report(error: &Failure, stderr: &mut impl Write) -> i32 {
    match write_output(stderr, format!("error: {error}\n").as_bytes()) {
        Ok(()) => error.exit_code(),
        Err(_) => 1,
    }
}

/// Runs one session operation without waiting for native workers after timeout or cancellation.
fn execute_session<T>(
    operation: impl std::future::Future<Output = Result<T, Failure>>,
) -> Result<T, Failure> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(Failure::Runtime)?;
    let result = runtime.block_on(operation);
    runtime.shutdown_background();
    result
}

/// Constructs and runs a read inside the runtime with typed failures and Ctrl+C priority.
fn execute_read<T, E, F>(
    operation: impl FnOnce() -> F,
    failure: fn(E) -> Failure,
) -> Result<T, Failure>
where
    F: std::future::Future<Output = Result<T, E>>,
{
    execute_session(async {
        let operation = operation();
        cancel_on_signal(
            async { operation.await.map_err(failure) },
            tokio::signal::ctrl_c(),
        )
        .await
    })
}

/// Cancels before polling a ready read; an injected signal supports offline checks.
async fn cancel_on_signal<T>(
    operation: impl std::future::Future<Output = Result<T, Failure>>,
    signal: impl std::future::Future<Output = io::Result<()>>,
) -> Result<T, Failure> {
    tokio::select! {
        biased;
        signal = signal => {
            signal.map_err(Failure::Signal)?;
            Err(Failure::Cancelled)
        }
        result = operation => result,
    }
}

/// Dispatches the validated command before any presentation is written.
fn execute(
    matches: &ArgMatches,
    reads: &impl ReadOperations,
    session: &Session,
) -> Result<Vec<u8>, Failure> {
    if let Some(action) = auth_action(matches) {
        let stored;
        let session = if matches
            .subcommand_matches("auth")
            .and_then(|arguments| arguments.subcommand())
            .is_some_and(|(name, arguments)| {
                matches!(name, "status" | "logout") && arguments.get_flag("stored")
            }) {
            stored = session.stored_source();
            &stored
        } else {
            session
        };
        if matches!(action, AuthAction::Validate) {
            let result = execute_read(|| session.validate(), Failure::Session)?;
            let mut bytes = serde_json::to_vec(&result).map_err(Failure::Json)?;
            bytes.push(b'\n');
            return Ok(bytes);
        }
        if matches!(action, AuthAction::Logout) {
            execute_session(async { session.logout().await.map_err(Failure::Session) })?;
            if session.source() != SessionSource::Stored {
                return Ok(b"Process-only Beyond Gate session cleared. Saved credentials are unchanged. The parent environment and other processes are unchanged; a new process can receive the same input again. Upstream revocation is not implemented.\n".to_vec());
            }
            return Ok(b"Local Beyond Gate session removed or already absent. Upstream revocation is not implemented; the browser session can remain active.\n".to_vec());
        }
        #[cfg(windows)]
        if matches!(action, AuthAction::Login) {
            let saved = login::login().map_err(Failure::Login)?;
            return Ok(format!(
                "saved: Beyond Gate session; validation={}; expiry={}.\n",
                saved.validation_evidence(),
                saved.expiry_evidence(),
            )
            .into_bytes());
        }
        return match action {
            AuthAction::Status => {
                let status =
                    execute_session(async { session.status().await.map_err(Failure::Session) })?;
                Ok(format!(
                    "source={}; {}\n",
                    session.source().as_str(),
                    status_message(status)
                )
                .into_bytes())
            }
            AuthAction::Login => Err(Failure::Auth(auth::login_blocker())),
            AuthAction::Logout | AuthAction::Validate => Err(Failure::Usage(
                "Select a supported authentication operation.",
            )),
        };
    }
    let (resource, arguments) = matches.subcommand().ok_or(Failure::Usage(
        "Select an operation; see beyond-gate --help.",
    ))?;
    if resource == "completions" {
        let shell = arguments
            .get_one::<Shell>("shell")
            .ok_or(Failure::Usage("Select a completion shell."))?;
        let mut bytes = Vec::new();
        clap_complete::generate(*shell, &mut command(), "beyond-gate", &mut bytes);
        return Ok(bytes);
    }
    prepare_resource(matches, reads)?(session)
}

/// Prepares a resource operation without input, storage, network, or read execution.
fn prepare_resource<'a>(
    matches: &'a ArgMatches,
    reads: &'a impl ReadOperations,
) -> Result<PreparedRead<'a>, Failure> {
    let (resource, arguments) = matches
        .subcommand()
        .ok_or(Failure::Usage("Select a resource operation."))?;
    let (action, arguments) = arguments
        .subcommand()
        .ok_or(Failure::Usage("Select a resource operation."))?;
    if resource == "book" {
        return prepare_book(action, arguments, reads);
    }
    let options = ListOptions::parse(arguments)?;
    if action == "show" && options.uses_html_source() {
        return prepare_html(resource, arguments, options, reads);
    }
    let options = match resource {
        "character" | "campaign" => options,
        _ => options.with_table_byte_limit(MAX_CATALOG_TABLE_BYTES),
    };
    match resource {
        "species" => prepare_species(action, arguments, options, reads),
        "spell" => prepare_spell(action, arguments, options, reads),
        "class" => prepare_class(action, arguments, options, reads, ClassKind::Class),
        "subclass" => prepare_class(action, arguments, options, reads, ClassKind::Subclass),
        "monster" => prepare_monster(action, arguments, options, reads),
        "background" => prepare_background(action, arguments, options, reads),
        "feat" => prepare_feat(action, arguments, options, reads),
        "equipment" => prepare_item(action, arguments, options, reads, ItemKind::Equipment),
        "magic-item" => prepare_item(action, arguments, options, reads, ItemKind::MagicItem),
        "character" => prepare_character(action, arguments, options, reads),
        "campaign" => prepare_campaign(action, arguments, options, reads),
        _ => Err(Failure::Usage("Select a supported resource operation.")),
    }
}

/// Prepares explicit HTML or Markdown before deferring the checked source operation.
fn prepare_html<'a>(
    resource: &str,
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
) -> Result<PreparedRead<'a>, Failure> {
    use beyond_gate_core::record_html::{Request, Resource};
    let resource = match resource {
        "character" => Resource::Character,
        "campaign" => Resource::Campaign,
        "class" => Resource::Class,
        "subclass" => Resource::Subclass,
        "background" => Resource::Background,
        "feat" => Resource::Feat,
        "species" => Resource::Species,
        "monster" => Resource::Monster,
        "equipment" => Resource::Equipment,
        "magic-item" => Resource::MagicItem,
        "spell" => Resource::Spell,
        _ => return Err(Failure::Usage("Select a supported show operation.")),
    };
    let request = Request {
        resource,
        id: selection(
            arguments,
            if matches!(resource, Resource::Spell) {
                "slug"
            } else {
                "id"
            },
        )?
        .to_owned(),
        page: None,
        class_id: if resource == Resource::Subclass {
            arguments.get_one::<String>("class-id").cloned()
        } else {
            None
        },
        field: arguments.get_one::<String>("html-field").cloned(),
        markdown: arguments
            .get_one::<String>("output")
            .is_some_and(|value| value == "markdown"),
        raw: resource == Resource::Monster && arguments.get_flag("raw"),
    };
    request.validate().map_err(Failure::Html)?;
    Ok(Box::new(move |session| {
        let mut result = execute_read(|| reads.show_html(session, &request), Failure::Html)?;
        if matches!(
            resource,
            Resource::Spell | Resource::MagicItem | Resource::Equipment
        ) && !arguments.get_flag("include-raw-html")
        {
            result
                .record
                .as_object_mut()
                .ok_or(Failure::Spell(SpellError::InvalidResponse))?
                .remove("raw_html");
        }
        let kind = match resource {
            Resource::Character | Resource::Campaign => output::RecordKind::Opaque,
            Resource::Spell | Resource::MagicItem | Resource::Equipment => {
                output::RecordKind::Spell
            }
            _ => output::RecordKind::Other,
        };
        output::selected_html(&options, &result, kind)
    }))
}

/// Presents either item view without copying classification, filtering, or request policy.
fn prepare_item<'a>(
    action: &str,
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
    kind: ItemKind,
) -> Result<PreparedRead<'a>, Failure> {
    if action == "search" || action == "list" {
        return prepare_item_search(arguments, options, reads, kind, action == "list");
    }
    if action == "show" {
        let key = selection(arguments, "id")?;
        item_search::validate_item_key(key).map_err(Failure::ItemSearch)?;
        let include_raw_html = arguments.get_flag("include-raw-html");
        return Ok(Box::new(move |session| {
            let mut value = if kind == ItemKind::MagicItem {
                execute_read(|| reads.show_magic_item(session, key), Failure::ItemSearch)?
            } else {
                execute_read(|| reads.show_equipment(session, key), Failure::ItemSearch)?
            };
            let fields: &[&str] = if include_raw_html {
                &["id", "slug", "name", "source_url", "raw", "raw_html"]
            } else {
                value
                    .as_object_mut()
                    .ok_or(Failure::ItemSearch(SearchError::InvalidResponse))?
                    .remove("raw_html");
                &["id", "slug", "name", "source_url", "raw"]
            };
            output::record(&options, fields, &value, output::RecordKind::Spell)
        }));
    }
    Err(Failure::Usage("Select item list, search, or show."))
}

/// Prepares website selectors before choosing a session and preserves source output.
fn prepare_item_search<'a>(
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
    kind: ItemKind,
    compact: bool,
) -> Result<PreparedRead<'a>, Failure> {
    use item_search::query::{CHOICES, EFFECT_IDS, EQUIPMENT_IDS, MAGIC_IDS, RANGES};
    let magic = kind == ItemKind::MagicItem;
    let mut fields = query_values::<String>(arguments, [("name", "name")]);
    fields.extend(query_values::<u32>(arguments, [("page", "page")]));
    let mappings: &[(&str, &str, &str)] = if magic { &MAGIC_IDS } else { &EQUIPMENT_IDS };
    fields.extend(repeated_query_values::<u32>(
        arguments,
        mappings.iter().map(|(field, flag, _)| (*field, *flag)),
    ));
    let equipment_query;
    let magic_query;
    if magic {
        fields.extend(query_values::<String>(
            arguments,
            [("homebrew", "homebrew")],
        ));
        fields.extend(query_values::<u32>(
            arguments,
            EFFECT_IDS.iter().map(|(f, a, _)| (*f, *a)),
        ));
        fields.extend(query_values::<String>(
            arguments,
            CHOICES.iter().map(|(f, a, _)| (*f, *a)),
        ));
        let query: MagicItemSearchQuery = serde_json::from_value(json!(fields))
            .map_err(|_| Failure::ItemSearch(SearchError::InvalidInput))?;
        query.validate().map_err(Failure::ItemSearch)?;
        magic_query = Some(query);
        equipment_query = None;
    } else {
        fields.extend(query_values::<f64>(
            arguments,
            RANGES.iter().map(|(f, a, _)| (*f, *a)),
        ));
        let query: EquipmentSearchQuery = serde_json::from_value(json!(fields))
            .map_err(|_| Failure::ItemSearch(SearchError::InvalidInput))?;
        query.validate().map_err(Failure::ItemSearch)?;
        equipment_query = Some(query);
        magic_query = None;
    }
    Ok(Box::new(move |session| {
        let value = execute_read(
            || async {
                if let Some(query) = &magic_query {
                    reads.search_magic_items(session, query).await
                } else if let Some(query) = &equipment_query {
                    reads.search_equipment(session, query).await
                } else {
                    Err(SearchError::InvalidInput)
                }
            },
            Failure::ItemSearch,
        )?;
        let columns: &[&str] = if compact && magic {
            &["id", "name", "type", "rarity", "attunement", "notes"]
        } else if compact {
            &["id", "name", "cost", "weight"]
        } else if magic {
            &[
                "id",
                "slug",
                "name",
                "type",
                "rarity",
                "attunement",
                "notes",
                "source_url",
                "page",
                "next_page",
            ]
        } else {
            &[
                "id",
                "slug",
                "name",
                "cost",
                "weight",
                "source_url",
                "page",
                "next_page",
            ]
        };
        output::paginated_list(
            &options,
            columns,
            &value,
            if compact { &[] } else { &["page", "next_page"] },
            Failure::ItemSearch(SearchError::InvalidResponse),
        )
    }))
}

/// Copies present scalar clap values to the named core query fields.
fn query_values<'a, T>(
    arguments: &ArgMatches,
    mappings: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> serde_json::Map<String, Value>
where
    T: Clone + Send + Sync + 'static,
    Value: From<T>,
{
    mappings
        .into_iter()
        .filter_map(|(field, flag)| {
            arguments
                .get_one::<T>(flag)
                .cloned()
                .map(|value| (field.to_owned(), Value::from(value)))
        })
        .collect()
}

/// Keeps repeated filter order and leaves validation and limits to the core.
fn repeated_query_values<'a, T>(
    arguments: &ArgMatches,
    mappings: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> serde_json::Map<String, Value>
where
    T: Clone + Send + Sync + 'static,
    Value: From<T>,
{
    mappings
        .into_iter()
        .filter_map(|(field, flag)| {
            arguments.get_many::<T>(flag).map(|values| {
                (
                    field.to_owned(),
                    Value::Array(values.cloned().map(Value::from).collect()),
                )
            })
        })
        .collect()
}

/// Assembles the shared website name, partnered-content, and repeated-ID filters.
fn website_query_fields(
    arguments: &ArgMatches,
    id_filters: &[(&str, &str, &str)],
) -> serde_json::Map<String, Value> {
    let mut fields = query_values::<String>(
        arguments,
        [("name", "name"), ("partnered_content", "partnered-content")],
    );
    fields.extend(repeated_query_values::<u32>(
        arguments,
        id_filters.iter().map(|(field, flag, _)| (*field, *flag)),
    ));
    fields
}

/// Presents spell metadata and untrusted detail without copying access policy.
fn prepare_spell<'a>(
    action: &str,
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
) -> Result<PreparedRead<'a>, Failure> {
    let slug = if action == "show" {
        Some(selection(arguments, "slug")?)
    } else {
        None
    };
    let mut query = SpellQuery::default();
    let include_raw_html = slug.is_some() && arguments.get_flag("include-raw-html");
    if let Some(slug) = slug {
        spell::validate_slug(slug).map_err(Failure::Spell)?;
    } else if action == "list" {
        let mut fields = website_query_fields(arguments, &spell::query::ID_FILTERS);
        fields.insert("page".to_owned(), json!(arguments.get_one::<u32>("page")));
        fields.extend(query_values::<bool>(
            arguments,
            spell::query::BOOL_FILTERS
                .iter()
                .map(|(field, flag, _)| (*field, *flag)),
        ));
        query = serde_json::from_value(fields.into())
            .map_err(|_| Failure::Usage("Invalid spell filters."))?;
        query.validate().map_err(Failure::Spell)?;
    } else {
        return Err(Failure::Usage("Select spell list or show."));
    }
    Ok(Box::new(move |session| {
        let mut value = execute_read(
            || async {
                if let Some(slug) = slug {
                    reads.show_spell(session, slug).await
                } else {
                    reads.list_spells(session, &query).await
                }
            },
            Failure::Spell,
        )?;
        if slug.is_some() {
            let fields: &[&str] = if include_raw_html {
                &["id", "slug", "name", "source_url", "raw", "raw_html"]
            } else {
                value
                    .as_object_mut()
                    .ok_or(Failure::Spell(SpellError::InvalidResponse))?
                    .remove("raw_html");
                &["id", "slug", "name", "source_url", "raw"]
            };
            output::record(&options, fields, &value, output::RecordKind::Spell)
        } else {
            output::paginated_list(
                &options,
                &[
                    "id",
                    "slug",
                    "name",
                    "level",
                    "school",
                    "source_url",
                    "page",
                    "next_page",
                ],
                &value,
                &["page", "next_page"],
                Failure::Spell(SpellError::InvalidResponse),
            )
        }
    }))
}

/// Presents shared species results without copying source or access policy.
fn prepare_species<'a>(
    action: &str,
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
) -> Result<PreparedRead<'a>, Failure> {
    let id = (action == "show")
        .then(|| selection(arguments, "id"))
        .transpose()?;
    if let Some(id) = id {
        species::validate_id(id).map_err(Failure::Species)?;
    } else if action != "list" {
        return Err(Failure::Usage("Select species list or show."));
    }
    Ok(Box::new(move |session| {
        let mut value = execute_read(
            || async {
                if let Some(id) = id {
                    reads.show_species(session, id).await
                } else {
                    reads.list_species(session).await
                }
            },
            Failure::Species,
        )?;
        if id.is_some() {
            let fields = [
                "id",
                "name",
                "is_homebrew",
                "is_legacy",
                "is_subrace",
                "base_race_name",
                "raw",
            ];
            output::record(&options, &fields, &value, output::RecordKind::Other)
        } else {
            let fields = ["id", "name", "source", "source_url", "is_legacy"];
            let rows = value
                .as_array_mut()
                .ok_or(Failure::Species(SpeciesError::InvalidResponse))?;
            filter_list_names(rows, "name", arguments.get_one::<String>("name"));
            output::list(&options, &fields, rows, None)
        }
    }))
}

/// Presents shared feat results without duplicating source, access, or bound policy.
fn prepare_feat<'a>(
    action: &str,
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
) -> Result<PreparedRead<'a>, Failure> {
    let id = if action == "show" {
        Some(selection(arguments, "id")?)
    } else {
        None
    };
    let query = if action == "list" {
        let mut value = website_query_fields(arguments, &feat::query::ID_FILTERS);
        if let Some(id) = arguments.get_one::<u32>("prerequisite-subtype-id") {
            value.insert("prerequisite_subtype_id".to_owned(), json!(id));
        }
        serde_json::from_value::<FeatQuery>(Value::Object(value))
            .map_err(|_| Failure::Usage("Invalid feat filters."))?
    } else if let Some(id) = id {
        feat::validate_id(id).map_err(Failure::Feat)?;
        FeatQuery::default()
    } else {
        return Err(Failure::Usage("Select feat list or show."));
    };
    query.validate().map_err(Failure::Feat)?;
    Ok(Box::new(move |session| {
        let value = execute_read(
            || async {
                if let Some(id) = id {
                    reads.show_feat(session, id).await
                } else {
                    reads.list_feats(session, &query).await
                }
            },
            Failure::Feat,
        )?;
        if id.is_some() {
            output::record(
                &options,
                &[
                    "id",
                    "name",
                    "source_url",
                    "sources",
                    "is_repeatable",
                    "repeatable_parent_id",
                    "raw",
                ],
                &value,
                output::RecordKind::Other,
            )
        } else {
            let rows = value
                .as_array()
                .ok_or(Failure::Feat(FeatError::InvalidResponse))?;
            output::list(
                &options,
                &["id", "name", "source", "source_url"],
                rows,
                None,
            )
        }
    }))
}

/// Presents background results without duplicating source or access policy.
fn prepare_background<'a>(
    action: &str,
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
) -> Result<PreparedRead<'a>, Failure> {
    let id = if action == "show" {
        Some(selection(arguments, "id")?)
    } else {
        None
    };
    let query = if action == "list" {
        let value = website_query_fields(arguments, &background::query::ID_FILTERS);
        serde_json::from_value::<BackgroundQuery>(Value::Object(value))
            .map_err(|_| Failure::Usage("Invalid background filters."))?
    } else if let Some(id) = id {
        background::validate_id(id).map_err(Failure::Background)?;
        BackgroundQuery::default()
    } else {
        return Err(Failure::Usage("Select background list or show."));
    };
    query.validate().map_err(Failure::Background)?;
    Ok(Box::new(move |session| {
        let value = execute_read(
            || async {
                if let Some(id) = id {
                    reads.show_background(session, id).await
                } else {
                    reads.list_backgrounds(session, &query).await
                }
            },
            Failure::Background,
        )?;
        if id.is_some() {
            output::record(
                &options,
                &["id", "name", "source_url", "sources", "raw"],
                &value,
                output::RecordKind::Other,
            )
        } else {
            let rows = value
                .as_array()
                .ok_or(Failure::Background(BackgroundError::InvalidResponse))?;
            output::list(
                &options,
                &["id", "name", "source", "source_url"],
                rows,
                None,
            )
        }
    }))
}

/// Presents shared monster results without copying access or paging logic.
fn prepare_monster<'a>(
    action: &str,
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
) -> Result<PreparedRead<'a>, Failure> {
    let id = (action == "show")
        .then(|| selection(arguments, "id"))
        .transpose()?;
    let raw = action == "show" && arguments.get_flag("raw");
    let query = if action == "list" {
        monster_query(arguments)?
    } else if let Some(id) = id {
        monster::validate_id(id).map_err(Failure::Monster)?;
        monster::MonsterQuery::default()
    } else {
        return Err(Failure::Usage("Select monster list or show."));
    };
    Ok(Box::new(move |session| {
        let value = execute_read(
            || async {
                if let Some(id) = id {
                    reads.show_monster(session, id, raw).await
                } else {
                    reads.list_monsters(session, &query).await
                }
            },
            Failure::Monster,
        )?;
        if id.is_some() {
            let mut fields = vec!["id", "name", "source_url", "access", "access_code", "raw"];
            if !raw {
                fields.push("resolved");
            }
            return output::record(&options, &fields, &value, output::RecordKind::Other);
        }
        const PAGINATION_FIELDS: [&str; 4] = ["skip", "take", "total", "next_skip"];
        let mut fields = vec!["id", "name", "source_url", "access", "access_code"];
        if !options.is_table() {
            fields.extend(PAGINATION_FIELDS);
        }
        output::paginated_list(
            &options,
            &fields,
            &value,
            &PAGINATION_FIELDS,
            Failure::Monster(MonsterError::InvalidResponse),
        )
    }))
}

/// Converts parsed flags to the same strict query model used by MCP.
fn monster_query(arguments: &ArgMatches) -> Result<monster::MonsterQuery, Failure> {
    use monster::query::{BOOL_FILTERS, ID_FILTERS, NUMBER_FILTERS};
    let mut value = query_values::<String>(arguments, [("name", "name"), ("homebrew", "homebrew")]);
    value.extend(repeated_query_values::<u32>(
        arguments,
        ID_FILTERS.iter().map(|(field, flag, _, _)| (*field, *flag)),
    ));
    value.extend(query_values::<u32>(
        arguments,
        [
            ("skip", "skip"),
            ("take", "take"),
            ("size_min_id", "size-min-id"),
            ("size_max_id", "size-max-id"),
        ],
    ));
    value.extend(query_values::<String>(
        arguments,
        [("cr_min", "cr-min"), ("cr_max", "cr-max")],
    ));
    value.extend(query_values::<u32>(
        arguments,
        NUMBER_FILTERS
            .iter()
            .map(|(field, flag, _, _)| (*field, *flag)),
    ));
    value.extend(query_values::<bool>(
        arguments,
        BOOL_FILTERS
            .iter()
            .map(|(field, flag, _, _)| (*field, *flag)),
    ));
    let query: monster::MonsterQuery = serde_json::from_value(Value::Object(value))
        .map_err(|_| Failure::Usage("Invalid monster filters."))?;
    query
        .validate()
        .map_err(|_| Failure::Usage("Invalid monster filters or pagination."))?;
    Ok(query)
}

/// Renders shared class metadata without duplicating discovery or access logic.
fn prepare_class<'a>(
    action: &str,
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
    kind: ClassKind,
) -> Result<PreparedRead<'a>, Failure> {
    let class_id = if kind == ClassKind::Subclass {
        arguments.get_one::<String>("class-id").map(String::as_str)
    } else {
        None
    };
    let fields = ["id", "name", "parent_class_id", "source_ids"];
    let (name, id) = match action {
        "list" => (
            arguments.get_one::<String>("name").map(String::as_str),
            None,
        ),
        "show" => (None, Some(selection(arguments, "id")?)),
        _ => return Err(Failure::Usage("Select class/subclass list or show.")),
    };
    class_catalog::validate_input(kind, name, class_id, id).map_err(Failure::Class)?;
    Ok(Box::new(move |session| {
        let value = execute_read(
            || async {
                if let Some(id) = id {
                    reads.show_class(session, kind, id, class_id).await
                } else {
                    reads.list_classes(session, kind, name, class_id).await
                }
            },
            Failure::Class,
        )?;
        if id.is_some() {
            output::record(&options, &fields, &value, output::RecordKind::Other)
        } else {
            let rows = value
                .as_array()
                .ok_or(Failure::Class(ClassCatalogError::InvalidMetadata))?;
            output::list(&options, &fields, rows, None)
        }
    }))
}

/// Filters validated metadata without changing row values, order, or read bounds.
fn filter_list_names(rows: &mut Vec<Value>, field: &str, name: Option<&String>) {
    if let Some(name) = name {
        let name = name.to_lowercase();
        rows.retain(|row| {
            row[field]
                .as_str()
                .is_some_and(|value| value.to_lowercase().contains(&name))
        });
    }
}

/// Prepares character operations without interpreting raw character fields.
fn prepare_character<'a>(
    action: &str,
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
) -> Result<PreparedRead<'a>, Failure> {
    match action {
        "list" => Ok(Box::new(move |session| {
            let snapshot = execute_read(|| reads.list_characters(session), Failure::Character)?;
            let mut rows: Vec<_> = snapshot
                .characters()
                .iter()
                .map(output::character)
                .collect();
            filter_list_names(&mut rows, "name", arguments.get_one::<String>("name"));
            output::list(&options, &["id", "name", "source_url"], &rows, None)
        })),
        "show" => {
            let id = selection(arguments, "id")?;
            Ok(Box::new(move |session| {
                let value = execute_read(|| reads.get_character(session, id), Failure::Character)?;
                let row = output::character(&value);
                output::record(
                    &options,
                    &["id", "name", "source_url", "raw"],
                    &row,
                    output::RecordKind::Opaque,
                )
            }))
        }
        _ => Err(Failure::Usage("Select a supported character operation.")),
    }
}

/// Prepares campaign operations while retaining opaque character associations.
fn prepare_campaign<'a>(
    action: &str,
    arguments: &'a ArgMatches,
    options: ListOptions,
    reads: &'a impl ReadOperations,
) -> Result<PreparedRead<'a>, Failure> {
    match action {
        "list" => {
            let active_only = arguments.get_flag("active-only");
            Ok(Box::new(move |session| {
                let snapshot = execute_read(
                    || reads.list_campaigns(session, active_only),
                    Failure::Character,
                )?;
                let mut rows: Vec<_> = snapshot.campaigns().iter().map(output::campaign).collect();
                filter_list_names(&mut rows, "name", arguments.get_one::<String>("name"));
                output::list(
                    &options,
                    &["id", "name", "source_url", "character_ids"],
                    &rows,
                    None,
                )
            }))
        }
        "show" => {
            let id = selection(arguments, "id")?;
            Ok(Box::new(move |session| {
                let value = execute_read(|| reads.get_campaign(session, id), Failure::Character)?;
                let row = output::campaign(&value);
                output::record(
                    &options,
                    &["id", "name", "source_url", "character_ids", "raw"],
                    &row,
                    output::RecordKind::Opaque,
                )
            }))
        }
        _ => Err(Failure::Usage("Select a supported campaign operation.")),
    }
}

/// Prepares book metadata, navigation, or one explicitly selected section chunk.
fn prepare_book<'a>(
    action: &str,
    arguments: &'a ArgMatches,
    reads: &'a impl ReadOperations,
) -> Result<PreparedRead<'a>, Failure> {
    match action {
        "list" => {
            let options = ListOptions::parse(arguments)?;
            Ok(Box::new(move |session| {
                let snapshot = execute_read(|| reads.discover_library(session), Failure::Library)?;
                let mut rows: Vec<_> = snapshot.books().iter().map(output::book).collect();
                filter_list_names(&mut rows, "title", arguments.get_one::<String>("name"));
                output::list(
                    &options,
                    &["id", "title", "access", "source_url"],
                    &rows,
                    None,
                )
            }))
        }
        "outline" => {
            let options = ListOptions::parse(arguments)?;
            let id = selection(arguments, "book-id")?;
            book::validate_book_id(id).map_err(Failure::Book)?;
            Ok(Box::new(move |session| {
                let value = execute_read(|| reads.get_book_outline(session, id), Failure::Book)?;
                let json = output::outline(&value);
                let rows = json["entries"]
                    .as_array()
                    .ok_or(Failure::Usage("Outline entries must be an array."))?;
                output::list(
                    &options,
                    &["id", "title", "parent_id", "source_url"],
                    rows,
                    Some(&json),
                )
            }))
        }
        "read" => {
            let cursor = arguments
                .get_one::<String>("continuation")
                .map(|token| SectionCursor::from_token(token))
                .transpose()
                .map_err(Failure::Cursor)?;
            let book_id = selection(arguments, "book-id")?;
            let section_id = selection(arguments, "section-id")?;
            book::validate_section_request(SectionRequest {
                book_id,
                section_id,
                continuation: cursor.as_ref(),
            })
            .map_err(Failure::Book)?;
            Ok(Box::new(move |session| {
                let request = SectionRequest {
                    book_id,
                    section_id,
                    continuation: cursor.as_ref(),
                };
                let value =
                    execute_read(|| reads.read_book_section(session, request), Failure::Book)?;
                output::json_bytes(&output::section(&value)?)
            }))
        }
        _ => Err(Failure::Usage("Select a supported book operation.")),
    }
}

/// Retrieves an identifier only after the actual command definition validates it.
fn selection<'a>(matches: &'a ArgMatches, name: &str) -> Result<&'a str, Failure> {
    matches
        .get_one::<String>(name)
        .map(String::as_str)
        .ok_or(Failure::Usage("A resource identifier is required."))
}

#[cfg(test)]
mod tests;
