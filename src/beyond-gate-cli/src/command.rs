//! One resource-first clap definition for parsing, help, and completions.

use clap::{Arg, ArgAction, Command, builder::ValueParser, value_parser};
use clap_complete::Shell;

const PROTECTED_READ_HELP: &str = "Requires selected Beyond Gate session input on Windows or Linux.\n\
     Use BEYOND_GATE_COBALT_SESSION, --auth-prompt, or a saved session.\n\
     Your D&D Beyond account must be able to open the requested content.";

/// Builds help and parsing without accessing credentials, sources, or storage.
pub fn command() -> Command {
    Command::new("beyond-gate")
        .arg(
            Arg::new("auth-prompt")
                .long("auth-prompt")
                .global(true)
                .action(ArgAction::SetTrue)
                .help("Process-only hidden input: resource reads or auth validate only; not login/import"),
        )
        .bin_name("beyond-gate")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Read your D&D Beyond characters, campaigns, books, and game content")
        .max_term_width(100)
        .after_help(
            r#"Authentication and getting started

On Windows and Linux, use BEYOND_GATE_COBALT_SESSION for process-only input.
Use --auth-prompt for a hidden cookie prompt before one CLI read or auth validate.
Prompt input takes precedence over environment input, then a saved session.
Invalid selected input fails without fallback. No process-only input is saved.
Your session does not unlock content that your account cannot open.
Character and campaign reads use fixed bounded sources.

First-time setup on Windows:
  1. Install the CLI, browser extension (add-on), and browser helper.
     Follow the installation guide.
  2. Preview browser setup for Chrome or Edge. Replace <INSTALL_DIR> with the
     folder that contains both Beyond Gate programs:
       beyond-gate auth install edge --directory <INSTALL_DIR> --dry-run
     Use `chrome` instead of `edge` for Chrome.
  3. Review the preview. Repeat the command without `--dry-run` to apply it.
  4. Run `beyond-gate auth login`. Follow the steps in the terminal and browser.
  5. Run `beyond-gate auth validate`, then try:
       beyond-gate character list

Each login method validates and saves to your operating system's protected storage:
  beyond-gate auth login             Windows browser pairing
  beyond-gate auth login --prompt    Hidden CobaltSession input
  beyond-gate auth login --from-env  Read BEYOND_GATE_COBALT_SESSION (no flag value)
Existing auth import --prompt/--env commands remain available for compatibility.
Process-only use needs no browser or store.
`auth status` reports local input, not upstream usability.
`auth validate` sends one fresh request to D&D Beyond.
`auth logout` clears the selected source. Environment logout does not delete saved
credentials or erase the parent environment. Use auth logout --stored to delete
the saved entry explicitly. Neither action revokes an upstream session.

Do not enter your password, cookies, or tokens in command arguments or chat."#,
        )
        .arg_required_else_help(true)
        .subcommand(
            resource(
                "auth",
                "Choose a sign-in method and manage session input",
            )
                .after_help(
                    "Sign-in works on Windows through optional browser assistance.\n\
                     Windows and Linux also accept BEYOND_GATE_COBALT_SESSION without a store or browser.\n\
                     Use --auth-prompt for one read or auth validate; stdin and stderr must be terminals.\n\
                     Each login method validates and saves to protected OS storage:\n\
                       auth login             Windows browser pairing\n\
                       auth login --prompt    Hidden CobaltSession input\n\
                       auth login --from-env  Read BEYOND_GATE_COBALT_SESSION; no flag value\n\
                     Existing auth import --prompt/--env commands remain compatible.\n\
                     --auth-prompt is not valid for login, import, status, logout, or setup.\n\
                     No command requests your D&D Beyond password.",
                )
                .subcommand(
                    Command::new("login")
                        .about("Validate and save a session through browser, hidden input, or environment")
                        .arg(
                            Arg::new("prompt").long("prompt")
                                .action(ArgAction::SetTrue)
                                .conflicts_with("from-env")
                                .help("Read hidden CobaltSession input, validate it, and save it"),
                        )
                        .arg(
                            Arg::new("from-env").long("from-env")
                                .action(ArgAction::SetTrue)
                                .help("Validate and save BEYOND_GATE_COBALT_SESSION; accepts no value"),
                        )
                        .after_help(
                            "Choose one method. Each method validates and saves to protected OS storage:\n\
                               beyond-gate auth login             Windows browser pairing\n\
                               beyond-gate auth login --prompt    Hidden CobaltSession input\n\
                               beyond-gate auth login --from-env  Read BEYOND_GATE_COBALT_SESSION\n\n\
                             Without a selector, Windows browser pairing requires the extension, registered browser helper, and three terminal streams.\n\
                             On Windows/Linux, --prompt needs terminal stdin and stderr; --from-env needs no terminal or browser.\n\
                             --prompt and --from-env take no value and cannot be combined. Invalid selected input never falls back.\n\
                             Only --from-env selects environment input for login. No selector always means browser pairing.\n\
                             Use --prompt here, not the process-only global --auth-prompt option.\n\
                             Existing auth import --prompt/--env commands remain compatible.\n\
                             Do not pass cookie values as arguments. This command never requests your D&D Beyond password.",
                        ),
                )
                .subcommand(browser_setup("install", "Set up the browser connection for Chrome or Edge"))
                .subcommand(browser_setup("uninstall", "Remove this browser's Beyond Gate connection"))
                .subcommand(
                    Command::new("import")
                        .about("Compatibility form of auth login --prompt or --from-env")
                        .after_help(
                            "Prefer auth login --prompt or auth login --from-env. Existing import commands keep their validation and protected-save behavior.\n\
                             The process-only global --auth-prompt option is not valid here.",
                        )
                        .arg(
                            Arg::new("prompt").long("prompt")
                                .action(ArgAction::SetTrue)
                                .required_unless_present("env")
                                .conflicts_with("env")
                                .help("Request a hidden cookie value in this terminal"),
                        )
                        .arg(
                            Arg::new("env").long("env")
                                .action(ArgAction::SetTrue)
                                .required_unless_present("prompt")
                                .help("Import BEYOND_GATE_COBALT_SESSION without a prompt"),
                        ),
                )
                .subcommand(
                    Command::new("status")
                        .arg(stored_selection())
                        .about("Report the selected input source without upstream validation")
                        .after_help(
                            "Checks local environment input syntax or saved presence. Use --stored to ignore environment input.\n\n\
                             It does not contact D&D Beyond, check whether the sign-in still works, \
                             or check access to specific content.",
                        ),
                )
                .subcommand(
                    Command::new("validate")
                        .about("Check the selected session with one fresh D&D Beyond request")
                        .after_help(
                            "Uses selected process-only or saved input to send one request to D&D Beyond. Prints \
                             one JSON result.\n\n\
                             This checks the sign-in only; it does not test access to every character \
                             or book. Use `auth status` to check whether a sign-in is stored without \
                             contacting D&D Beyond.",
                        ),
                )
                .subcommand(
                    Command::new("logout")
                        .arg(stored_selection())
                        .about("Clear the selected local session without upstream revocation")
                        .after_help(
                            "Environment selection clears only this process's session state, not saved credentials or the parent environment.\n\
                             Use --stored to delete the protected saved entry explicitly.\n\n\
                             Neither action signs your browser out of D&D Beyond.",
                        ),
                ),
        )
        .subcommand(
            protected_resource("character", "List your characters or show one character's details")
                .subcommand(protected_action_with_details(
                    list_options(Command::new("list").about("List your character names and IDs"))
                        .arg(local_name_filter("Match part of a character name locally; ignores letter case")),
                    "This is a short list, not complete character records. Copy an ID and use `character show` to see one full record.\n\
                     --name filters only the validated account collection, at most 100 records. Missing names do not match. No extra pages are fetched.",
                ))
                .subcommand(protected_action_with_details(
                    show_options(
                        Command::new("show")
                            .about("Show the full record for one character ID")
                            .arg(identifier("id")),
                    ),
                    "Copy the character ID from `character list`. This returns one character record without calculating game rules.",
                )),
        )
        .subcommand(
            protected_resource("campaign", "List your campaigns or show one campaign and its characters")
                .subcommand(
                    protected_action_with_details(
                        output_options(
                            Command::new("list").about("List your campaigns"),
                            "table",
                        ),
                        "By default, this uses your standard campaign list. Add `--active-only` to use the active campaign list instead.\n\
                         This command does not load campaign characters. Use `campaign show` to see the active character list for one campaign.\n\
                         --name filters only the validated selected collection, at most 100 records. Missing names do not match. No extra pages are fetched.",
                    )
                    .arg(local_name_filter("Match part of a campaign name locally; ignores letter case"))
                    .arg(
                        Arg::new("active-only")
                            .long("active-only")
                            .action(ArgAction::SetTrue)
                            .help("Use the active campaign list instead of the standard list"),
                    ),
                )
                .subcommand(protected_action_with_details(
                    show_options(
                        Command::new("show")
                            .about("Show one campaign and its active characters")
                            .arg(identifier("id")),
                    ),
                    "Copy the campaign ID from `campaign list`. The character list is the active list returned for that campaign; it may not include every campaign member.",
                )),
        )
        .subcommand(
            class_resource("class", false),
        )
        .subcommand(
            class_resource("subclass", true),
        )
        .subcommand(
            protected_resource("monster", "Search monsters or show one monster from the results")
                .subcommand(monster_list())
                .subcommand(protected_action_with_details(
                    show_options(
                        Command::new("show")
                            .about("Show one monster using its ID from `monster list`")
                            .arg(
                                Arg::new("id")
                                    .required(true)
                                    .value_name("ID")
                                    .value_parser(ValueParser::new(valid_monster_id))
                                    .help("ID shown by `monster list`"),
                            )
                            .arg(
                                Arg::new("raw")
                                    .long("raw")
                                    .action(ArgAction::SetTrue)
                                    .help("Skip lookup mapping and its configuration request; omit resolved"),
                            ),
                    ),
                    "Copy an ID from `monster list`. The command checks again that your account can open the selected monster before showing it. The raw JSON stays unchanged. A separate resolved block adds readable lookup names from one credential-free public configuration read. Unknown IDs keep their number and an unresolved status. Use --raw to skip lookup mapping and the configuration request. Raw mode keeps the detail envelope and access checks but omits resolved.",
                )),
        )
        .subcommand(
            protected_resource("spell", "Search spells or show one spell from the results")
                .subcommand(spell_list())
                .subcommand(protected_action_with_details(
                    show_options(
                        Command::new("show")
                            .about("Show one spell using its key from `spell list`")
                            .arg(
                                Arg::new("slug")
                                    .required(true)
                                    .value_name("SPELL_KEY")
                                    .value_parser(ValueParser::new(valid_spell_slug))
                                    .help("Spell key shown by `spell list`; copy it exactly"),
                            ),
                    )
                    .arg(
                        Arg::new("include-raw-html")
                            .long("include-raw-html")
                            .action(ArgAction::SetTrue)
                            .help("Include the actual raw_html string; omitted by default"),
                    ),
                    "Copy the complete `slug` from `spell list`; it is the spell key, not the numeric `id` alone. You do not need to enter a web address.\n\
                     The command checks the selected page again and returns `raw` (displayed values, not an API response). Full source HTML is omitted by default. Use --include-raw-html to add the actual `raw_html` string, not another converted description. Use --output html for HTML alone. One exact same-spell Cobalt registration script is excluded as page bookkeeping, never executed or used as an access grant. Other scripts remain unsupported. No rules or access codes are inferred.\n\
                     Examples (invented spell key):\n\
                       beyond-gate spell show 900001-invented-spell\n\
                       beyond-gate spell show 900001-invented-spell --output json\n\
                       beyond-gate spell show 900001-invented-spell --include-raw-html -o json\n\
                       beyond-gate spell show 900001-invented-spell --output markdown\n\
                       beyond-gate spell show 900001-invented-spell --output html --html-field source_url\n\
                     HTML and Markdown use the same selected content without another page request.",
                )),
        )
        .subcommand(
            protected_resource("equipment", "List equipment or show one checked website item")
                .subcommand(item_search(false, "search"))
                .subcommand(item_search(false, "list"))
                .subcommand(protected_action_with_details(
                    show_options(
                        Command::new("show")
                            .about("Show one checked equipment website description")
                            .arg(Arg::new("id").required(true).value_name("ID_OR_SLUG")
                                .help("Numeric ID from the last equipment list/search, or a complete website slug"))
                            .arg(Arg::new("include-raw-html").long("include-raw-html")
                                .action(ArgAction::SetTrue)
                                .help("Include the checked equipment description HTML subtree")),
                    ),
                    "Copy the numeric ID from the last successful equipment list/search. A local public ID-to-slug hint selects the canonical detail link; missing hints fail explicitly. Complete slugs work without hints. Every show checks fresh access and exact website identity. Returns complete raw.description_html, not API JSON. Use --include-raw-html for the checked description subtree. HTML is untrusted data. No API lookup, generated slug, content cache, fallback, or automatic continuation.",
                )),
        )
        .subcommand(
            protected_resource("magic-item", "Filter magic items on one page or show one listed item")
                .subcommand(item_search(true, "search"))
                .subcommand(item_search(true, "list"))
                .subcommand(protected_action_with_details(
                    show_options(
                        Command::new("show")
                            .about("Show one checked magic-item website description")
                            .arg(Arg::new("id").required(true).value_name("ID_OR_SLUG")
                                .help("Numeric ID from magic-item list, or a complete website slug"))
                            .arg(Arg::new("include-raw-html").long("include-raw-html")
                                .action(ArgAction::SetTrue)
                                .help("Include the checked detail-content HTML subtree")),
                    ),
                    "Copy the numeric ID from `magic-item list`. Numeric IDs use checked tooltip name metadata and one name-filtered listing page to find the exact ID's canonical detail link. Missing IDs on that page fail without continuation. Complete slugs keep one detail request. Returns full checked description HTML in raw.description_html, not tooltip content or API JSON. HTML is untrusted data. Use --include-raw-html to include the selected detail subtree. No generated slug, cache, or API fallback.",
                )),
        )
        .subcommand(
            protected_resource("feat", "List feats or show one feat's full record")
                .subcommand(feat_list())
                .subcommand(protected_action_with_details(
                    show_options(
                        Command::new("show")
                            .about("Show one feat using its ID from `feat list`")
                            .arg(
                                Arg::new("id")
                                    .required(true)
                                    .value_name("ID")
                                    .value_parser(ValueParser::new(valid_feat_id))
                                    .help("ID shown by `feat list`"),
                            ),
                    ),
                    "Copy the feat ID from `feat list`. This returns the full record for that ID, not a list of matching feats.",
                )),
        )
        .subcommand(
            protected_resource("background", "List backgrounds or show one background's details")
                .subcommand(background_list())
                .subcommand(protected_action_with_details(
                    show_options(
                        Command::new("show")
                            .about("Show one background using its ID from `background list`")
                            .arg(
                                Arg::new("id")
                                    .required(true)
                                    .value_name("ID")
                                    .value_parser(ValueParser::new(valid_background_id))
                                    .help("ID shown by `background list`"),
                            ),
                    ),
                    "Copy the background ID from `background list`. This returns the selected background record.",
                )),
        )
        .subcommand(
            protected_resource("species", "List species or show one species' details")
                .subcommand(protected_action_with_details(
                    list_options(Command::new("list").about("List species from D&D Beyond"))
                        .arg(local_name_filter("Match part of a species name locally; ignores letter case")),
                    "This shows the species returned by D&D Beyond. --name filters only the validated cards on the fixed /species page.\n\
                     Observed pagination is rejected. No additional pages are searched or loaded.",
                ))
                .subcommand(protected_action_with_details(
                    show_options(
                        Command::new("show")
                            .about("Show one species using its ID from `species list`")
                            .arg(
                                Arg::new("id")
                                    .required(true)
                                    .value_name("ID")
                                    .value_parser(ValueParser::new(valid_species_id))
                                    .help("ID shown by `species list`"),
                            ),
                    ),
                    "Copy the species ID from `species list`. This returns the selected species record.",
                )),
        )
        .subcommand(
            protected_resource("book", "Find books, browse their sections, and read selected text")
                .subcommand(protected_action_with_details(
                    list_options(
                        Command::new("list").about("List D&D Beyond books and show what is known about access"),
                    ).arg(local_name_filter("Match part of a book title locally; ignores letter case")),
                    "Check the `access` field to see what Beyond Gate knows about each book. `unknown` means access was not confirmed; it does not mean access was denied.\n\
                     --name filters titles only after full Web-catalog and ownership validation. The catalog is unpaged and capped at 1,000 records.\n\
                     No additional discovery or book content is fetched.",
                ))
                .subcommand(protected_action_with_details(
                    list_options(
                        Command::new("outline")
                            .about("List the chapter and section titles in one book")
                            .arg(identifier("book-id")),
                    ),
                    "Copy the book ID from `book list`. Use the section IDs from this output with `book read`.",
                ))
                .subcommand(
                    Command::new("read")
                        .about("Read one section of a book, one text part at a time")
                        .after_help(format!(
                             "First use `book list` to find a book, then `book outline` to find a section.\n\
                             The result is JSON and contains up to 4,096 bytes of text.\n\
                             If the result includes `next_cursor`, copy its value to `--continuation` with the same book and section IDs to get the next part.\n\
                             The CLI never gets the next part automatically.\n\n\
                             {PROTECTED_READ_HELP}"
                        ))
                        .arg(identifier("book-id"))
                        .arg(identifier("section-id"))
                        .arg(Arg::new("continuation").long("continuation").value_name("TOKEN")
                            .help("Copy `next_cursor` from an earlier result to get the next text part")
                            .hide_possible_values(true)),
                ),
        )
        .subcommand(
            resource("mcp", "Connect an MCP-compatible app to Beyond Gate")
                .after_help(
                    "MCP (Model Context Protocol) lets compatible apps use Beyond Gate tools.\n\
                     `mcp start` runs the local server. `mcp install` adds it to a supported app's settings.\n\n\
                     These commands do not require a saved sign-in. Data reads still use the same saved sign-in as the CLI.",
                )
                .subcommand(
                    Command::new("start")
                        .about("Run the local server used by supported apps")
                        .after_help(
                            "Starts the `beyond-gate-mcp` program installed beside this CLI.\n\
                             This server uses Model Context Protocol (MCP) to connect supported apps to Beyond Gate.\n\
                             Keep it running while your app uses Beyond Gate. Stop it when you are done.",
                        ),
                )
                .subcommand(
                    Command::new("install")
                        .about("Add Beyond Gate to VS Code, Claude Code, or Copilot CLI")
                        .after_help(
                            "Adds a local Model Context Protocol (MCP) server entry to settings for the selected app. It does not sign you in; use `auth login` separately before reading account data.\n\
                             The command shows the proposed change and asks before saving it. Use `--dry-run` to preview without changing settings.",
                        )
                        .arg(
                            Arg::new("client")
                                .required(true)
                                .value_name("CLIENT")
                                .value_parser(["vscode", "claude-code", "copilot-cli"])
                                .help("Choose an app: vscode (VS Code), claude-code (Claude Code), or copilot-cli (Copilot CLI)"),
                        )
                        .arg(
                            Arg::new("dry-run")
                                .long("dry-run")
                                .action(ArgAction::SetTrue)
                                .help("Show the proposed change without saving it"),
                        ),
                ),
        )
        .subcommand(
            Command::new("completions")
                .about("Add Beyond Gate command suggestions to your shell")
                .after_help(
                    "Prints a script that lets your shell suggest commands and options as you type.\n\
                     Save or load the script using your shell's usual completion setup. This does not sign in or contact D&D Beyond.",
                )
                .arg(
                    Arg::new("shell")
                        .required(true)
                        .value_name("SHELL")
                        .value_parser(value_parser!(Shell))
                        .help("Choose your shell: bash, elvish, fish, powershell, or zsh"),
                ),
        )
}

/// Makes access to the saved entry explicit when process input is selected.
fn stored_selection() -> Arg {
    Arg::new("stored")
        .long("stored")
        .action(ArgAction::SetTrue)
        .help("Select only the saved OS entry, ignoring environment input")
}

/// Builds the shared bounded one-based page selector, required for detail.
fn item_page(required: bool) -> Arg {
    let arg = Arg::new("page")
        .long("page")
        .value_name("PAGE")
        .value_parser(
            value_parser!(u32).range(1..=i64::from(beyond_gate_core::item_catalog::MAX_PAGE)),
        )
        .help(
            "Page number from 1 to 1,000,000; list defaults to 1; each page holds up to 100 items",
        );
    if required {
        arg.required(true)
    } else {
        arg.default_value("1")
    }
}

/// Builds website query filters for search and compact item lists.
fn item_search(magic: bool, name: &'static str) -> Command {
    use beyond_gate_core::item_search::query::{
        CHOICES, EFFECT_IDS, EQUIPMENT_IDS, MAGIC_IDS, RANGES,
    };
    let mut command = protected_action_with_details(
        list_options(Command::new(name).about("Search one website page using website filters")),
        if magic { "Returns displayed metadata and website links, not API definition keys or rules.\n\
         IDs are website filter option IDs, not ownership or access grants.\n\
         Basic and Advanced Filters are sent as website query parameters before pagination.\n\
         Page defaults to 1. No pages are followed automatically.\n\
         Copy the numeric magic-item ID or complete slug to magic-item show.\n\
         Homebrew only uses a separate catalog. Source, source-category, and partnered-content filters are unsupported there.\n\
         Homebrew list/search replaces a separate public ID-to-slug index. Numeric homebrew show needs its last result; full slugs need no index.\n\
         Attunement and charges default to any; official partnered content defaults to no.\n\
         Effect subtypes require their declared parent type and verified preload data."
        } else { "Returns displayed metadata and website links, not API definition keys or rules.\n\
         IDs are website filter option IDs, not ownership or access grants.\n\
         All seven equipment filters are sent before website pagination.\n\
         Page defaults to 1. No pages are followed automatically.\n\
         Replaces a local public ID-to-slug hint index with at most 100 checked entries from this result. Write failures fail the command.\n\
         Copy a numeric ID from this last result or its complete slug to equipment show. Missing or malformed hints fail; full slugs need no index.\n\
         Hints select links, never access. They store no content, credentials, account IDs, filters, or access status."
        },
    )
    .arg(item_page(false))
    .arg(
        Arg::new("name")
            .long("name")
            .short('n')
            .value_name("NAME")
            .value_parser(ValueParser::new(valid_item_filter))
            .help("Website name filter; max 256 UTF-8 bytes"),
    );
    let mappings: &[(&str, &str, &str)] = if magic { &MAGIC_IDS } else { &EQUIPMENT_IDS };
    for (_, flag, _) in mappings {
        command = command.arg(
            Arg::new(*flag)
                .long(*flag)
                .value_name("ID")
                .action(ArgAction::Append)
                .value_parser(clap::value_parser!(u32).range(1..))
                .help("Positive website option ID; repeat up to 50 distinct values"),
        );
    }
    if magic {
        command = command.arg(
            Arg::new("homebrew")
                .long("homebrew")
                .value_parser(["exclude", "only"])
                .default_value("exclude")
                .help("Official-only (default) or homebrew-only; no mixed catalog"),
        );
        for (_, flag, _) in EFFECT_IDS {
            command = command.arg(Arg::new(flag).long(flag).value_name("ID")
                .value_parser(clap::value_parser!(u32).range(1..))
                .help("Website effect option ID; a subtype requires its type and verified preload data"));
        }
        for (_, flag, _) in CHOICES {
            command = command.arg(
                Arg::new(flag)
                    .long(flag)
                    .value_name("VALUE")
                    .value_parser(["yes", "no", "any"])
                    .help("Website restriction: yes, no, or any"),
            );
        }
    } else {
        for (_, flag, _) in RANGES {
            command = command.arg(
                Arg::new(flag)
                    .long(flag)
                    .value_name("NUMBER")
                    .value_parser(clap::value_parser!(f64))
                    .help(if flag.starts_with("cost") {
                        "Nonnegative inclusive cost bound in GP"
                    } else {
                        "Nonnegative inclusive weight bound in lbs"
                    }),
            );
        }
    }
    command
}

/// Rejects invalid local text before protected storage or network access.
fn valid_item_filter(value: &str) -> Result<String, &'static str> {
    if beyond_gate_core::item_catalog::query::valid_filter_text(value) {
        Ok(value.to_owned())
    } else {
        Err("Use nonempty unpadded text without controls, at most 256 UTF-8 bytes")
    }
}

/// Builds feat flags from the shared website controls without adding API filters.
fn feat_list() -> Command {
    let mut command = protected_action_with_details(
        list_options(Command::new("list").about("List feats using D&D Beyond's filters")),
        "The list shows feat names and source details, not descriptions or game rules.\n\
         ID filters use numbers assigned to choices in D&D Beyond's filter menus. They are not feat IDs and do not unlock content.\n\
         Tag, source, and source-category filters accept up to 50 values each. The prerequisite filter accepts one.",
    )
    .arg(
        Arg::new("name")
            .long("name")
            .short('n')
            .value_name("NAME")
            .value_parser(ValueParser::new(valid_feat_name))
            .help("Filter by name text; at most 256 bytes"),
    )
    .arg(
        Arg::new("prerequisite-subtype-id")
            .long("prerequisite-subtype-id")
            .value_name("ID")
            .value_parser(value_parser!(u32).range(1..))
            .help("Choose a prerequisite option from D&D Beyond; this is not the feat's ID"),
    )
    .arg(
        Arg::new("partnered-content")
            .long("partnered-content")
            .value_name("VALUE")
            .default_value("no")
            .value_parser(["yes", "no", "any"])
            .help("Use yes to include partner content, no to exclude it (default), or any"),
    );
    for (_, flag, _) in beyond_gate_core::feat::query::ID_FILTERS {
        command = command.arg(
            Arg::new(flag)
                .long(flag)
                .value_name("ID")
                .value_parser(value_parser!(u32).range(1..))
                .action(ArgAction::Append)
                .help(
                    "Number assigned to a D&D Beyond filter choice; repeat to choose more than one",
                ),
        );
    }
    command
}

/// Checks a canonical feat ID before protected storage or network access.
fn valid_feat_id(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::feat::validate_id(value)
        .map(|()| value.to_owned())
        .map_err(|_| "ID must be a canonical positive decimal integer that fits u64")
}

/// Validates a literal name through the shared feat query policy.
fn valid_feat_name(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::feat::FeatQuery {
        name: Some(value.to_owned()),
        ..Default::default()
    }
    .validate()
    .map(|()| value.to_owned())
    .map_err(
        |_| "Name must be valid text within 256 UTF-8 bytes without padding or control characters",
    )
}

/// Builds background flags from the shared observed website control mapping.
fn background_list() -> Command {
    let mut command = protected_action_with_details(
        list_options(Command::new("list").about("List backgrounds using D&D Beyond's filters")),
        "ID filters use numbers assigned to choices in D&D Beyond's filter menus. They are not background IDs and do not unlock content.\n\
         Each ID filter accepts up to 50 values.",
    )
    .arg(
        Arg::new("name")
            .long("name")
            .short('n')
            .value_name("NAME")
            .value_parser(ValueParser::new(valid_background_name))
            .help("Filter by name text; at most 256 bytes"),
    )
    .arg(
        Arg::new("partnered-content")
            .long("partnered-content")
            .value_name("VALUE")
            .default_value("no")
            .value_parser(["yes", "no", "any"])
            .help("Use yes to include partner content, no to exclude it (default), or any"),
    );
    for (_, flag, _) in beyond_gate_core::background::query::ID_FILTERS {
        command = command.arg(
            Arg::new(flag)
                .long(flag)
                .value_name("ID")
                .value_parser(value_parser!(u32).range(1..))
                .action(ArgAction::Append)
                .help(
                    "Number assigned to a D&D Beyond filter choice; repeat to choose more than one",
                ),
        );
    }
    command
}

/// Checks a canonical background ID before credential or source access.
fn valid_background_id(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::background::validate_id(value)
        .map(|()| value.to_owned())
        .map_err(|_| "ID must be a canonical positive decimal integer that fits u64")
}

/// Checks a canonical species ID before credential or source access.
fn valid_species_id(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::species::validate_id(value)
        .map(|()| value.to_owned())
        .map_err(|_| "ID must be a canonical positive decimal integer that fits u64")
}

/// Checks literal background filter text without interpreting upstream syntax.
fn valid_background_name(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::background::BackgroundQuery {
        name: Some(value.to_owned()),
        ..Default::default()
    }
    .validate()
    .map(|()| value.to_owned())
    .map_err(|_| "name must be nonempty, unpadded, control-free text within 256 UTF-8 bytes")
}

/// Checks literal monster searches without interpreting upstream query syntax.
fn valid_monster_name(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::monster::MonsterQuery {
        name: Some(value.to_owned()),
        ..Default::default()
    }
    .validate()
    .map(|()| value.to_owned())
    .map_err(|_| "name must be nonempty, unpadded, control-free text within 256 UTF-8 bytes")
}

/// Builds JSON search flags from shared field mappings for parsing and completions.
fn monster_list() -> Command {
    use beyond_gate_core::monster::query::{
        BOOL_FILTERS, CHALLENGE_RATINGS, ID_FILTERS, NUMBER_FILTERS,
    };
    let mut command = protected_action_with_details(
        list_options(Command::new("list").about("Search one page of monsters")),
        "Returns IDs, names, links, readable access labels, and reported access codes, including locked entries. Codes 1, 2, and 3 are available; code 4 has its stat block locked. Other codes are unknown. Labels do not identify legacy status or grant native detail access. List output contains no raw monster content.\n\
         Use JSON or TSV output for pagination. Pass `next_skip` to `--skip` to request another batch. Tables contain only monster fields. The CLI never continues automatically. `--take` defaults to 10 and has a local maximum of 100.\n\
         A filter option ID is the number D&D Beyond assigns to a choice in its filter menu. These numbers are not monster IDs and do not unlock content. Each filter accepts up to 50 values; the combined limit is 256.\n\
         If you set both challenge-rating bounds, the minimum must not exceed the maximum.",
    )
    .arg(
        Arg::new("name")
            .long("name")
            .short('n')
            .value_name("NAME")
            .value_parser(ValueParser::new(valid_monster_name))
            .help("Search by monster name; at most 256 bytes"),
    )
    .arg(
        Arg::new("homebrew")
            .long("homebrew")
            .value_name("SCOPE")
            .value_parser(["exclude", "include", "only"])
            .default_value("exclude")
            .help("Exclude homebrew, include it with official monsters, or search homebrew only"),
    )
    .arg(
        Arg::new("skip")
            .long("skip")
            .default_value("0")
            .value_parser(value_parser!(u32))
            .value_name("OFFSET")
            .help("Source offset; use `next_skip` from the output to continue"),
    )
    .arg(
        Arg::new("take")
            .long("take")
            .default_value("10")
            .value_parser(value_parser!(u32).range(1..=100))
            .value_name("COUNT")
            .help("Requested records, from 1 through 100 (local limit)"),
    );
    for (flag, help) in [
        (
            "size-min-id",
            "Minimum size ID, from 2 Tiny through 7 Gargantuan",
        ),
        ("size-max-id", "Maximum size ID, not below the minimum"),
    ] {
        command = command.arg(
            Arg::new(flag)
                .long(flag)
                .value_name("ID")
                .value_parser(value_parser!(u32).range(2..=7))
                .help(help),
        );
    }
    for (flag, help) in [
        ("cr-min", "Lowest challenge rating to include"),
        ("cr-max", "Highest challenge rating to include"),
    ] {
        command = command.arg(
            Arg::new(flag)
                .long(flag)
                .value_name("RATING")
                .value_parser(clap::builder::PossibleValuesParser::new(
                    CHALLENGE_RATINGS.iter().map(|(label, _)| *label),
                ))
                .help(help),
        );
    }
    for (_, flag, _, _) in ID_FILTERS {
        command = command.arg(
            Arg::new(flag)
                .long(flag)
                .value_name("ID")
                .value_parser(value_parser!(u32).range(1..))
                .action(ArgAction::Append)
                .help(
                    "Number assigned to a D&D Beyond filter choice; repeat to choose more than one",
                ),
        );
    }
    for (_, flag, _, _) in NUMBER_FILTERS {
        let label = match flag {
            "armor-class-min" | "armor-class-max" => "armor class",
            "average-hp-min" | "average-hp-max" => "average hit points",
            _ => "value",
        };
        let bound = if flag.ends_with("-min") {
            "Lowest"
        } else {
            "Highest"
        };
        command = command.arg(
            Arg::new(flag)
                .long(flag)
                .value_name("NUMBER")
                .value_parser(value_parser!(u32))
                .help(format!("{bound} {label} to include; enter a whole number")),
        );
    }
    for (_, flag, _, _) in BOOL_FILTERS {
        let label = match flag {
            "legendary" => "whether the monster is legendary",
            "has-lair" => "whether the monster has a lair",
            _ => "this filter",
        };
        command = command.arg(
            Arg::new(flag)
                .long(flag)
                .value_name("true|false")
                .value_parser(value_parser!(bool))
                .help(format!(
                    "Set {label} to true or false; omit to include either"
                )),
        );
    }
    command
}

/// Checks a canonical selected ID before the command accesses a session.
fn valid_monster_id(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::monster::validate_id(value)
        .map(|()| value.to_owned())
        .map_err(|_| "ID must be a canonical positive decimal integer that fits u64")
}

/// Builds class and subclass commands from the same completion definition.
fn class_resource(name: &'static str, subclass: bool) -> Command {
    let (resource_about, list_about, show_about, list_details, show_details) = if subclass {
        (
            "List subclasses for one class or for all classes",
            "List subclass names and IDs",
            "Show one subclass using its ID",
            "Use `--name` to match part of a subclass name. The search ignores letter case.",
            "Copy the subclass ID from `subclass list`.\nDefault and JSON output show names and source details only (metadata).\nExplicit html or markdown reads one checked subclass fragment; missing fragments fail.",
        )
    } else {
        (
            "List classes or show one class's details",
            "List class names and IDs",
            "Show one class using its ID",
            "Use `--name` to match part of a class name. The search ignores letter case.",
            "Copy the class ID from `class list`.\nDefault and JSON output show names and source details only (metadata).\nExplicit html or markdown reads checked primary class content and excludes subclasses.",
        )
    };
    let list = protected_action_with_details(
        list_options(Command::new("list").about(list_about)),
        list_details,
    )
    .arg(
        Arg::new("name")
            .long("name")
            .short('n')
            .value_name("NAME")
            .value_parser(ValueParser::new(valid_class_name))
            .help("Match part of a name; letter case does not matter"),
    );
    let show = protected_action_with_details(
        show_options(Command::new("show").about(show_about)),
        show_details,
    )
    .arg(
        Arg::new("id")
            .required(true)
            .value_name("ID")
            .value_parser(ValueParser::new(valid_class_identifier))
            .help(if subclass {
                "ID shown by `subclass list`"
            } else {
                "ID shown by `class list`"
            }),
    );
    let resource_details = if subclass {
        "These commands show names and source details only. They do not show game rules or full subclass text."
    } else {
        "These commands show names and source details only. They do not show game rules or full class text."
    };
    protected_resource(name, resource_about)
        .after_help(format!("{resource_details}\n\n{PROTECTED_READ_HELP}"))
        .subcommand(if subclass { parent_option(list) } else { list })
        .subcommand(if subclass { parent_option(show) } else { show })
}

/// Adds an optional parent selector only to subclass commands.
fn parent_option(command: Command) -> Command {
    command.arg(
        Arg::new("class-id")
            .long("class-id")
            .value_name("ID")
            .value_parser(ValueParser::new(valid_class_identifier))
            .help("Show subclasses for this class ID; omit to search all classes"),
    )
}

/// Requires canonical positive decimal IDs before any operation starts.
fn valid_class_identifier(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::class_catalog::validate_input(
        beyond_gate_core::class_catalog::ClassKind::Class,
        None,
        None,
        Some(value),
    )
    .map(|()| value.to_owned())
    .map_err(|_| "ID must be a canonical positive decimal integer that fits u64")
}

/// Validates local name filters without interpreting a query language.
fn valid_class_name(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::class_catalog::validate_input(
        beyond_gate_core::class_catalog::ClassKind::Class,
        Some(value),
        None,
        None,
    )
    .map(|()| value.to_owned())
    .map_err(|_| "name must be nonempty, unpadded, control-free text within 256 UTF-8 bytes")
}

/// Requires an explicit stable installation directory and browser for host setup.
fn browser_setup(name: &'static str, about: &'static str) -> Command {
    Command::new(name)
        .about(about)
        .after_help(if name == "install" {
            "Connects the browser extension to a small local helper program. The folder must contain `beyond-gate.exe` and `beyond-gate-native-host.exe`.\n\
             Choose a stable folder outside the source and build folders. Install the browser extension separately.\n\
             Use `--dry-run` to preview without changing browser settings."
        } else {
            "Removes the Beyond Gate connection for the selected browser. It does not remove the extension or either program.\n\
             Use `--dry-run` to preview without changing browser settings."
        })
        .arg(
            Arg::new("browser")
                .required(true)
                .value_name("BROWSER")
                .value_parser(["chrome", "edge"])
                .help("Choose your browser: chrome or edge"),
        )
        .arg(
            Arg::new("directory")
                .long("directory")
                .required(true)
                .value_name("PATH")
                .value_parser(value_parser!(std::path::PathBuf))
                .help("Folder containing `beyond-gate.exe` and `beyond-gate-native-host.exe`"),
        )
        .arg(
            Arg::new("dry-run")
                .long("dry-run")
                .action(ArgAction::SetTrue)
                .help("Show what would change without asking or saving"),
        )
}

/// Builds discoverable spell filters with explicit website continuation and selector meanings.
fn spell_list() -> Command {
    let mut command = protected_action_with_details(
        list_options(Command::new("list").about("Search one page of spells")),
        "List returns one website page, not the complete catalog. Use `pagination.next_page` with `--page` and repeat the same filters to continue. A null next_page means no next page. The CLI does not get more pages automatically or accept monster-style --skip/--take.\n\
         Copy the complete `slug` from a list row to `spell show`. The numeric `id` alone is not a spell key.\n\
         Filter option IDs are numbers assigned to choices in D&D Beyond's filter menus; they are not spell IDs or access grants. Repeat a flag for distinct IDs. Most allow 50 values; the combined limit is 256. Current and legacy class IDs stay distinct. Level is 0 through 9 and school is 3 through 10.\n\
         Boolean flags take true or false; omission leaves the restriction unset. Partnered content defaults to no.\n\
         Examples (invented filter IDs):\n\
           beyond-gate spell list --output json\n\
           beyond-gate spell list --class-id 17 --level 0 --ritual true -o json\n\
           beyond-gate spell list --class-id 17 --level 0 --ritual true --page 2 -o json\n\
         Use the returned next_page instead of assuming page 2 exists. Use --help to see every filter.",
    )
    .arg(
        Arg::new("name")
            .long("name")
            .short('n')
            .value_name("NAME")
            .value_parser(ValueParser::new(valid_spell_name))
            .help("Search by spell name; at most 256 bytes"),
    )
    .arg(
        Arg::new("page")
            .long("page")
            .value_name("PAGE")
            .default_value("1")
            .value_parser(value_parser!(u32).range(1..))
            .help("Page number, starting at 1. Use `next_page` from the output to continue"),
    )
    .arg(
        Arg::new("partnered-content")
            .long("partnered-content")
            .value_name("VALUE")
            .default_value("no")
            .value_parser(["no", "any", "yes"])
            .help("Use yes to include partner content, no to exclude it (default), or any"),
    );
    for (field, flag, _) in beyond_gate_core::spell::query::ID_FILTERS {
        let parser = if field == "levels" {
            value_parser!(u32).range(0..=9)
        } else if field == "school_ids" {
            value_parser!(u32).range(3..=10)
        } else {
            value_parser!(u32).range(1..)
        };
        command = command.arg(
            Arg::new(flag)
                .long(flag)
                .value_name(if field == "levels" { "LEVEL" } else { "ID" })
                .value_parser(parser)
                .action(ArgAction::Append)
                .help(match field {
                    "levels" => "Spell level; 0 means a cantrip. Repeat to choose more than one.",
                    "class_ids" => "Class filter option ID; current and legacy IDs stay distinct",
                    "school_ids" => "School filter option ID from 3 to 10",
                    "casting_time_ids" => "Casting-time filter option ID; repeat for more choices",
                    "attack_type_ids" => "Attack-type filter option ID; repeat for more choices",
                    "save_ids" => "Required-save filter option ID; repeat for more choices",
                    "damage_type_ids" => "Damage-type filter option ID; repeat for more choices",
                    "condition_ids" => "Condition filter option ID; repeat for more choices",
                    "tag_ids" => "Spell-tag filter option ID; repeat for more choices",
                    "source_ids" => "Source filter option ID, not ownership evidence",
                    "source_category_ids" => {
                        "Source-category filter option ID; repeat for more choices"
                    }
                    _ => "D&D Beyond filter option ID; repeat for more choices",
                }),
        );
    }
    for (field, flag, _) in beyond_gate_core::spell::query::BOOL_FILTERS {
        command = command.arg(
            Arg::new(flag)
                .long(flag)
                .value_name("BOOL")
                .value_parser(value_parser!(bool))
                .help(match field {
                    "verbal" => {
                        "Require (true) or exclude (false) a verbal component; omit for either"
                    }
                    "somatic" => {
                        "Require (true) or exclude (false) a somatic component; omit for either"
                    }
                    "material" => {
                        "Require (true) or exclude (false) a material component; omit for either"
                    }
                    "concentration" => {
                        "Require (true) or exclude (false) concentration; omit for either"
                    }
                    "ritual" => "Require (true) or exclude (false) ritual spells; omit for either",
                    _ => "Set to true or false; omit to include either",
                }),
        );
    }
    command
}

/// Checks a complete website identity before any session access.
fn valid_spell_slug(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::spell::validate_slug(value)
        .map(|()| value.to_owned())
        .map_err(|_| "copy the complete spell key (slug) from `spell list`; use a canonical numeric-ID/slug key within 256 ASCII bytes")
}

/// Checks literal spell searches before protected storage or network access.
fn valid_spell_name(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::spell::SpellQuery {
        name: Some(value.to_owned()),
        ..Default::default()
    }
    .validate()
    .map(|()| value.to_owned())
    .map_err(|_| "Spell name must be valid text within 256 UTF-8 bytes without padding or control characters")
}

/// Requires an explicit action and makes nested help deterministic.
fn resource(name: &'static str, about: &'static str) -> Command {
    Command::new(name)
        .about(about)
        .arg_required_else_help(true)
        .subcommand_required(true)
}

/// Adds the shared saved-session requirement to a data resource's long help.
fn protected_resource(name: &'static str, about: &'static str) -> Command {
    resource(name, about).after_help(PROTECTED_READ_HELP)
}

/// Validates opaque selections without inventing upstream identifier rules.
fn identifier(name: &'static str) -> Arg {
    Arg::new(name)
        .required(true)
        .value_name(match name {
            "book-id" => "BOOK_ID",
            "section-id" => "SECTION_ID",
            _ => "ID",
        })
        .help(match name {
            "book-id" => "Book ID shown by `book list`",
            "section-id" => "Section ID shown by `book outline`",
            _ => "ID shown by the matching list command",
        })
        .value_parser(ValueParser::new(valid_identifier))
}

/// Rejects empty, padded, or control-bearing identifiers before any operation.
fn valid_identifier(value: &str) -> Result<String, &'static str> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        Err("identifier must be nonempty, unpadded text without control characters")
    } else {
        Ok(value.to_owned())
    }
}

/// Adds output controls with the established table default for lists.
fn list_options(command: Command) -> Command {
    protected_action(output_options(command, "table"))
}

/// Adds bounded literal text for local filtering of a validated list.
fn local_name_filter(help: &'static str) -> Arg {
    Arg::new("name")
        .long("name")
        .short('n')
        .value_name("NAME")
        .value_parser(ValueParser::new(valid_item_filter))
        .help(help)
        .long_help(format!(
            "{help}. Use literal nonempty unpadded text without controls, at most 256 UTF-8 bytes. No wildcards or regular expressions."
        ))
}

/// Adds output controls with labelled text for one selected record.
fn show_options(command: Command) -> Command {
    protected_action(output_options(command, "text"))
        .mut_arg("output", |arg| {
            arg.value_parser(["text", "markdown", "html", "table", "json", "tsv"])
                .help("Choose text, markdown, html, table, json, or tsv (default: text); html returns checked selected content")
        })
        .arg(
            Arg::new("html-field")
                .long("html-field")
                .value_name("FIELD_PATH")
                .value_parser(ValueParser::new(valid_html_field))
                .help("Select a fixed snake_case HTML source field for html or markdown; required when supported links are ambiguous"),
        )
}

/// Rejects arbitrary URLs, upstream casing, and noncanonical array positions.
fn valid_html_field(value: &str) -> Result<String, &'static str> {
    beyond_gate_core::record_html::validate_field(value)
        .map(|()| value.to_owned())
        .map_err(|_| "select a documented snake_case HTML source field")
}

/// Adds the saved-session requirement to every protected read action.
fn protected_action(command: Command) -> Command {
    command.after_help(PROTECTED_READ_HELP)
}

/// Adds command details before the shared saved-session note.
fn protected_action_with_details(command: Command, details: &'static str) -> Command {
    command.after_help(format!("{details}\n\n{PROTECTED_READ_HELP}"))
}

/// Defines the shared output selector, compatibility alias, and header control.
fn output_options(command: Command, default: &'static str) -> Command {
    let formats = if default == "text" {
        vec!["text", "markdown", "table", "json", "tsv"]
    } else {
        vec!["table", "json", "tsv"]
    };
    command
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .visible_alias("format")
                .value_name("FORMAT")
                .default_value(default)
                .value_parser(formats.clone())
                .help(format!(
                    "Choose {} output (default: {default}); json keeps all fields",
                    formats.join(", ")
                )),
        )
        .arg(
            Arg::new("no-headers")
                .long("no-headers")
                .action(ArgAction::SetTrue)
                .help("Hide column names and table underlines; only valid with table or tsv"),
        )
}
