# Changelog

This project uses [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Magic-item list/search accepts `--homebrew exclude|only` and the matching MCP
  field. Official-only remains the default; mixed `include` is unsupported.
  Homebrew uses one separate website catalog page with existing supported
  filters. Source/category IDs and explicit partnered-content filters fail.
  Homebrew results replace a separate checked ID-to-slug index for numeric show;
  full slugs need no prior list. Only IDs/slugs are stored, not content or access.
  Show keeps fresh access, identity, and HTML checks. Equipment is unchanged.
  Tests use synthetic data; native homebrew account acceptance is unverified.
- Monster list accepts `--homebrew exclude|include|only` and the matching MCP
  `homebrew` field. The default stays official-only. Mixed and homebrew-only
  searches keep source filters and explicit pagination. Selected homebrew IDs
  use the existing show command and fresh detail access check.
  Official client source establishes request construction; synthetic tests cover
  results, no matches, and denied access. Live homebrew availability is unverified.
- CLI `character list`, `campaign list`, `species list`, and `book list` now
  accept `--name` / `-n`. All resource lists support a name filter.
  The four new filters use local case-insensitive literal substring matching
  on validated names or book titles. They preserve row order and data and
  search only the existing bounded results, without extra page requests.
  Existing name filters and MCP inputs remain unchanged.
- Magic-item list/search now include displayed notes in CLI table, TSV, and JSON
  and MCP results. Notes use bounded plain text from the same listing request.
  Missing or blank notes are empty; duplicate, unsafe, or oversized notes fail.
  Equipment output and request limits remain unchanged.
- Aligned CLI/MCP equipment show with website list IDs and complete checked HTML.
  Show accepts a numeric ID from the last successful equipment list/search or a
  full slug. List/search replaces a bounded public ID-to-slug hint index and
  reports write failures. Hints store no content, credentials, account IDs,
  filters, or access status; they never grant access. Missing/malformed hints
  fail, while full slugs remain stateless. Every show checks fresh access and
  canonical identity with one cookie GET. Optional raw HTML and HTML/Markdown
  use the same checked description subtree. All seven list filters remain.
  API keys and show page selectors are replaced; core API readers remain unchanged.
- Separate `equipment search` and `magic-item search` commands and matching
  MCP tools for bounded website metadata and explicit paging. Equipment uses
  name, cost/weight ranges, and source options. Magic search accepts the
  website's sixteen filter groups. Core equipment and magic API readers
  remain unchanged. Effect subtypes validate against the listing's declared
  parent relationships and complete options. No full descriptions, API identity mapping,
  inferred totals, fallback, or automatic continuation is added.
- Structured spell detail under `raw` in CLI and MCP JSON, extracted from the
  checked HTML page without inferring rules or access codes. Displayed stat
  values stay strings. Optional `raw_html` preserves the selected subtree and
  unknown fields; HTML and Markdown need no additional page request.
  Spell help now includes filter-specific descriptions, copyable examples,
  and explicit continuation instructions. All existing spell filters, page
  numbers, complete ID/slug keys, and output-format defaults remain unchanged.
  Spell errors distinguish browser challenges, missing detail containers,
  and active or protected selected markup without disclosing page content.
  Spell detail excludes one exact same-spell `cobaltVcmList` registration
  script as page bookkeeping. It does not execute the script or infer access.
  Other scripts, external sources, and protected selected markup still fail.
  Description HTML conversion is limited to the known spell field. Character
  and campaign extension strings remain inert in text and Markdown output.
- Matching subject-first developer tasks in Copilot App and VS Code for native
  build/run, offline checks, documentation, dependencies, and Docker.
  A shared native run helper builds both binaries, selects Cargo's reported
  artifact path, preserves arguments and product streams, and keeps build
  diagnostics on stderr. Workspace validation stops on the first failed check.
  A separate non-root Linux runtime image and network-disabled container checks
  cover CLI errors, MCP initialization/discovery, stdin closure, and cleanup.
  Contributor and user guides explain commands, client connections, restart,
  and existing authentication limits. No application data folder was added.
  Windows helper checks passed locally. Native checks passed on all three CI
  platforms, and the Linux runtime image passed offline container checks.
  The developer confirmed app-terminal checks and MCP stop/restart.
  Live account tests and credential access remain separate.
- Unified supplied-input sign-in under `auth login --prompt` and
  `auth login --from-env`. Both reuse explicit validation and protected save.
  Login without a selector keeps Windows browser pairing. Existing
  `auth import --prompt/--env` commands remain compatible.
  Help distinguishes saving login from process-only `--auth-prompt`.
  Invalid login/import arguments use fixed diagnostics without supplied values.
  Direct credential-value arguments remain excluded.
- An opt-in live entity suite with 24 cases across 12 implemented families:
  one list and one explicitly selected detail per family. Strict local selectors
  validate before hidden process-only input. One shared Rust process uses unchanged
  production readers, a reviewed 74-attempt maximum, and first-failure stopping.
  Focused runs cannot claim full coverage. Reports exclude selected IDs and raw
  data. Offline tests cover selection, stops, timeout, one-process execution,
  protocol safety, and cleanup. Item checks now use the CLI/MCP website readers.
  One approved full `scripts\test-live-entities.ps1` run passed all 24 cases
  with selected records through the production core readers. It did not verify
  live CLI/MCP process output or access to other selections.
- A separate opt-in Pester live API suite for public configuration, session
  exchange, Web-catalog metadata, and ownership through the production Rust reader.
  Hidden or explicitly selected environment input remains process-only.
  The fixed scope permits at most five HTTP attempts and emits only safe results.
  Synthetic guards cover input, approval, process limits, cleanup, and redaction.
  Ordinary CI remains offline. A later user-run invocation reported successful
  live acceptance for this library scope only.
- Pester 6.2.0 development setup and independently runnable end-to-end test files.
  Existing PowerShell commands now use Pester fixtures and assertions.
  CLI, installation, direct MCP, and CLI-started MCP checks preserve the shared
  inventory, sanitized JSON reports, blocked prerequisites, and coverage exit rules.
  Offline CI runs the same harness and contracts on Windows, Linux, and macOS.
  These inventory checks make no live requests. Native storage still requires
  separate approval.
- Support, compatibility, and privacy policies with best-effort pre-1.0
  expectations, tested platform/client limits, upstream failure recovery,
  session-source lifetime, network destinations, and manual extension permissions.
  User guides and website navigation link to the policies. Related status
  statements now distinguish implemented #52 input paths from native acceptance.
- A repository protection policy with separate proposed, approved, and applied
  settings for sole-maintainer PR checks, version tags, and immutable releases.
  It documents exact check names, narrow release permissions, emergency recovery,
  and non-destructive inspection limits. Approved main protections now require
  eleven checks and resolved review threads, with zero approvals and no bypass.
  Separate active version-tag rules restrict creation to administrators and
  prevent updates and deletion without a bypass. Future releases are immutable.
  Live API inspection verified the applied settings. No merge, tag, or release
  was used as a test.
- A security policy with the enabled GitHub private reporting route, a
  latest-release-only policy, and no guaranteed response time or support period.
  Pinned cargo-deny local and CI checks cover all Rust targets and features,
  build/test dependencies, advisories, and reviewed licenses, including MPL-2.0.
  Controlled offline tests check rejection, freshness, and failure propagation.
  Three named unmaintained-package advisories have approved temporary exceptions
  through 2026-12-20, with separate tracking issues. Vulnerability and license
  checks remain active.
- A VitePress documentation site with the Gatehouse theme, existing Beyond Gate
  artwork, shared reference pages, local search, and desktop/mobile navigation.
  A numbered installation guide separates the main steps from detailed checks.
  A basic authentication guide covers extension login and supplied sessions.
  The authentication design is separate under Development.
  Five theme samples remain in a separate comparison build for later refinement.
  The locked pnpm package, editor/app tasks, offline browser checks, and
  dependency-update coverage are development-only.
- GitHub Pages deployment after successful site and Markdown checks on current
  default-branch push and manual runs. Pull requests remain read-only.
  SHA-pinned Pages actions publish only production output through the existing
  environment, with narrow permissions, serialized deployment, and rejection of
  outdated commits or unexpected Pages configuration. Offline refusal tests and
  manual-run/revert recovery guidance are included. The configured custom domain
  and `/beyond-gate/` path are unchanged. Approved automatic and manual deployments
  passed public page, asset, fragment, and local-search checks at
  `https://danielscottraynsford.com/beyond-gate/`.
  HTTP still serves content without redirecting to HTTPS. Refresh tabs opened
  before a deployment if they reference removed, hashed JavaScript assets.
- Windows x64 MSVC static runtime build configuration and extracted-package
  import checks for all three executables. Package checks reject separate
  Visual C++ runtime DLLs, including delay-loaded imports, and test a synthetic
  native-host protocol frame. The retained static-runtime candidate passed
  Windows 11 standard-user startup, MCP discovery, and native-host framing
  without a separate redistributable. Remove that installation prerequisite
  for static-runtime packages; earlier dynamic-runtime archives still need it.
- Free GitHub build provenance for final native archives and checksum sidecars
  on version tags and default-branch manual runs, with strict verification before
  draft preparation. Paid native signing is not required. Approved manual run
  44048471076 verified all six candidate assets and rejected changed bytes and
  incorrect build identities. Native publisher signing and notarization remain
  unavailable; the version-tag draft path remains untested.
- Shared Windows/Linux CLI and MCP process-only authentication through
  `BEYOND_GATE_COBALT_SESSION`, hidden CLI `--auth-prompt`, and explicit protected
  `auth import --prompt` or `--env`. Explicit input never falls back to another
  source. Source-aware status/logout preserve saved credentials in process-only
  mode; `--stored` selects the saved entry explicitly. Existing exchange bounds,
  bearer reuse, book access checks, and Windows browser login remain shared.
  Synthetic tests include no-store input, protected import, CLI/MCP parity, and
  PTY/ConPTY no-echo and cancellation checks. The ConPTY test host answers cursor
  requests before it waits for hidden input. Native account, client, Linux
  release-binary, and macOS acceptance remain separate.
- Beyond Gate icon assets in `assets/icons`, with transparent, black, and white
  backgrounds. Each set includes a 1024-pixel source and PNG exports at 16, 24,
  32, 48, 64, and 128 pixels. The Chrome and Edge extension now uses the approved
  Beyond Gate wordmark and transparent icons.
- Polished the Chrome and Edge login window with the Beyond Gate wordmark, red
  actions, clear pairing instructions, and an explicit statement that the
  project is not affiliated with D&D Beyond. The Windows release archive keeps
  the extension ZIP beside the CLI, MCP server, and native host; package checks
  verify the inner ZIP and its visual assets. A shared staging command assembles
  developer and release extension directories with all referenced artwork.
- CLI show output in labelled text by default, with Markdown as an explicit
  format. Existing JSON, table, TSV, and output aliases remain selectable.
  Text and Markdown preserve nested records with bounded output and escaped
  controls. Lists and outlines now include table header underlines.
  Explicit HTML and HTML-backed Markdown select one checked background, feat,
  class/subclass, or supported nested character source. Multiple page links
  require a fixed snake_case `--html-field`; failed pages never trigger fallback.
  Equipment/magic-item descriptions and existing spell HTML need no extra page.
  Unsupported or missing sources fail explicitly. Class JSON remains metadata
  only. MCP, auth, and bounded book reads are unchanged.
- A stacked Unicode Braille Beyond Gate logo, converted from the reference image,
  before CLI help when no arguments are supplied.
  The logo uses white and red when terminal color is available, with a plain
  uncolored fallback for redirected output or disabled color. Existing help, stderr
  output, and exit code 2 are unchanged. Offline process tests cover color
  controls and commands that must not show the logo.
- Bounded Windows magic-item reads through the shared equipment item reader,
  CLI `magic-item list/show`, and MCP `magic_item_list`/`magic_item_show`.
  Lists select raw `magic=true` and apply local name, type, rarity, tag, and
  attunement filters within one explicit source page. Counts remain mixed;
  empty matches can have continuation. Detail preserves unchanged raw JSON
  by full definition key and required page. Synthetic tests cover adapter
  parity, strict filters, errors, bounds, and cancellation. Browser research
  checked distinct pages and repeated magic detail, and reviewed all website
  filter controls. Server-side API filters, native compatibility, and real
  owned/shared behavior remain unverified.
- Bounded Windows equipment reads through shared core item operations, CLI
  `equipment list/show`, and MCP `equipment_list`/`equipment_show`.
  Each operation checks one fresh mixed `v5.1` item page of at most 100 rows.
  Lists classify only explicit boolean `magic=false` and report mixed-source
  counts with explicit continuation. Show requires the full `definitionKey`
  and source page, preserves unknown raw/source fields, and reports absence
  only within that checked page. No global scan, HTML fallback, access-code
  inference, or automatic continuation is added. Browser research verified
  `page`/`pageSize`, terminal pages, and repeated selected raw identity.
  Synthetic core and adapter checks cover bounds, errors, and cancellation.
  Native compatibility, account acceptance, and owned/shared behavior remain
  unverified.
- Bounded Windows feat metadata browsing through shared core reads, CLI
  `feat list`, and MCP `feat_list`. Filters use observed website controls,
  including one prerequisite subtype and repeated tag/source selectors.
  Lists require exact form selections, neutral omitted controls, and an
  explicit empty marker.
  `feat show` and `feat_show` select one checked raw definition from the fresh
  bearer collection, following the bounded Background pattern. The approved
  structural pass returned 145 rows below 1 MiB. Synthetic tests preserve
  unknown raw/source fields and repeatable parents without a rules engine.
  Shared errors and 1,000-record, 1 MiB limits prevent partial output. Native
  CLI/MCP acceptance remains unverified.
- Bounded Windows spell browsing and selected HTML detail through shared core
  reads, CLI `spell list/show`, and MCP `spell_list`/`spell_show`.
  Lists use explicit website pages and repeated filters, including cantrips.
  Detail requires a complete numeric-ID/slug key and preserves unknown selected
  fields in untrusted `raw_html`. No character-context API scans, invented JSON
  route, ownership grant, automatic continuation, or content cache is added.
  Typed errors reject denied, missing, malformed, incomplete, duplicate,
  unsupported, and over-limit results without partial output.
  Synthetic tests cover core policy and adapter parity. Browser structure was
  checked separately; native cookie compatibility, denied HTML, ownership,
  sharing, and unchecked filter combinations remain unverified.
- Bounded Windows species and legacy-race metadata browsing and selected raw
  detail through shared core operations, CLI `species list/show`, and MCP
  `species_list`/`species_show`. List parses bounded identity and source
  metadata from the public species page; it does not infer a server-side
  search or paging contract. Show selects from one fresh candidate
  `game-data/races` collection and preserves unknown fields. Invalid, denied,
  incomplete, duplicate, unsupported, missing, and over-limit results fail
  without partial output. Synthetic tests cover core and adapter parity. The
  detail route has first-party client and pinned candidate evidence, but live
  access, completeness, and native compatibility remain unverified.
- Bounded Windows background metadata and selected source definitions through
  shared core reads, CLI `background list/show`, and MCP
  `background_list`/`background_show`. Lists use observed website filters,
  repeated public option IDs, and the explicit empty marker, without rules
  text or invented paging. Show selects one unchanged raw record only from a
  fresh complete checked collection and preserves source-reference extensions.
  Denied, expired/rejected, missing, malformed, incomplete, unsupported, and
  over-limit results fail without partial output. No ownership or monster
  access code is inferred. The observed live collection exceeded the former
  1 MiB transport cap; the revised cap has not had a live check. Native
  compatibility, account acceptance, and real sharing remain unverified.
- Bounded Windows monster reads through shared core operations, CLI
  `monster list/show`, and MCP `monster_list`/`monster_show`.
  The original website-first list path is superseded by the JSON-only #122
  contract under Changed. Show preserves unchanged raw detail.
  Lists expose metadata and reported numeric access codes, including locked entries.
  The original code-1-only detail check is superseded by the #142 fix under Fixed.
  HTTP denial, limits, and invalid or incomplete pages fail without partial results. Approved
  browser probes checked selected routes; synthetic checks cover adapter parity.
  Native account acceptance, full live filter enforcement, larger batches, and
  owned/shared cases remain unverified.
- Metadata-only Windows class and subclass browsing through shared core reads,
  CLI `class/subclass list/show`, and MCP `class_list`/`class_show`.
  Local `--name` / `-n` matching keeps duplicate names. Global subclass discovery
  is sequential and bounded; ambiguous IDs require a parent. Raw record,
  response-byte, result-byte, and time limits fail without partial results.
  Show preserves source-reference metadata extensions but excludes raw
  definitions and rules text. Synthetic checks cover both adapters.
  Native compatibility, live global traversal, and sharing remain unverified.
- Fixed, bounded read-only character and campaign operations through the shared
  core, CLI, and MCP server. Character lists require a complete response;
  campaign lists support the active collection, and campaign show reads only
  the selected active roster. CLI show commands support `--output` / `-o`,
  with `--format` as an alias. Synthetic process checks cover adapter parity.
  Live character and campaign compatibility has not been validated.
- Desktop acceptance matrix with retained three-target package checks and
  separately approved Windows desktop, synthetic native-store, and Chrome/stable
  Edge setup/removal evidence. A disposable Ubuntu VM also checked command/runtime
  inventory, package startup, login-shell PATH, reinstall, relocation, removal,
  and cleanup. Shell-only results do not establish desktop acceptance.
  An isolated local preflight also records the `code` command prerequisite that
  an Insiders-only installation does not meet. A disposable Windows retry checked
  real stable VS Code tool discovery, a model-free input rejection, process
  stop/restart, and registration removal. A separate unsigned local VS Code
  preflight discovered the tools and invoked an unsupported read without a model.
  One separately approved VS Code `book_list` call returned bounded Web-library
  metadata without a model request; temporary client state was removed.
  An offline local Copilot CLI session
  showed all eight tools before and after a restart and removed the registration.
  Its safe-error case and complete settings isolation remain unverified.
  Separate Edge and Chrome checks reached the packaged native host with a
  synthetic key and no pending login. They do not prove a cookie handoff or
  Edge fallback.
  A disposable Linux desktop checked one synthetic Secret Service entry with
  feature-built binaries, including repeated logout and explicit errors for
  locked and unavailable stores. Release-binary storage remains unverified.
  A Windows unavailable-store attempt stopped before credential entry operations
  because its Remote Desktop certificate fingerprint could not be verified.
  Remaining acceptance gaps stay explicit.
- Offline package evidence reports with candidate hashes, supplied source identity,
  host versions, fixed case results, cleanup, and explicit manual acceptance gaps.
  Package checks cover process-local PATH startup, missing siblings, same-candidate
  reinstall, relocation, explicit re-registration, and owned removal. Windows
  browser package versions must match the candidate. Packaging CI retains evidence
  separately from release assets. Desktop acceptance procedures define separate
  approval gates for clean machines, native stores, real clients, browser setup,
  and live reads. These checks do not establish full desktop acceptance.
- Windows live book outlines and selected-section reads through shared core,
  CLI, and MCP operations. Each call checks fresh positive Web-library evidence
  and canonical cookie-page structure within one session identity. Unknown access
  and unsupported layouts return no content. Outlines count at most 1,000 raw
  anchors; text results stay within 4,096 UTF-8 bytes; explicit continuation
  tokens stay within 16 KiB and never choose fetch URLs or grant access.
  Synthetic actual-process checks cover parity, complete Unicode reconstruction,
  access changes, stale sources, strict inputs, cancellation, and safe errors.
  Separately approved native CLI/MCP acceptance passed for one selected chapter:
  matching 79-entry outlines and 3,929 UTF-8 byte initial chunks. Live continuation
  and sharing remain unchecked. Character and campaign reads are described in a
  separate Unreleased entry; live compatibility has not been validated.
  No external runtime, automatic continuation, or content cache is added.
- Ignored Windows metadata-only investigation probe for issue #33's mobile
  book-access candidate. Synthetic checks cover explicit execution guards,
  fixed targets, form encoding, redacted schema output, record/byte caps, and
  no retries or redirects. One separately approved live request confirmed
  metadata structure only; its scope is consumed.
  Production book reads remained unsupported at that diagnostic stage.
- Separately gated Windows cookie-only chapter diagnostic for issue #33.
  Five synthetic checks cover the actual GET, fixed scope, redaction, and bounds.
  One explicitly approved native request accepted HTML and fixed literal markers.
  This does not establish preview status or content authorization. Its request
  scope is consumed; it did not itself enable production book reads.
- Test-only HTML structure diagnostic for the selected source and protected
  chapter, with a final anonymous control and five synthetic checks.
  A separately approved three-request run parsed both authenticated pages,
  matched all selected outline fragments, and stopped at the anonymous HTTP 307.
  The scope is consumed. A separate entitlement API remains unverified.
  The later page-level contract promotes the parser to a native Rust dependency,
  not an external runtime.
- Windows live `book list` and MCP `book_list` discovery through the shared session.
  Fixed public configuration, catalog, and ownership GETs have no retries, redirects, or automatic
  continuation. Complete discovery is bounded to 30 seconds and 1 MiB per response.
  A separate 1,000-record raw catalog cap preserves the 100-record ownership cap.
  Validated supplied marketplace URLs provide metadata attribution only when
  book paths are absent. Account-level `shared_with_account` evidence remains
  separate from purchase and context-specific sharing. Missing ownership stays
  unknown. Synthetic transport and actual CLI/MCP processes check parity,
  sharing loss, denied access, malformed data, limits, and safe failures.
  Public category IDs exclude only the named `Hidden Sources` category; ownership
  IDs and evidence still validate against public configuration. The user-approved
  Web-catalog result scope excludes configured ownership-only sources without
  inventing book metadata or reporting access denial. Invalid visible
  title whitespace is cleaned before strict validation. Valid titles and URL rules
  remain unchanged; configuration supplies no replacement titles or links.
  Earlier native CLI acceptance failed catalog validation; MCP was skipped.
  Later metadata diagnostics passed. Fresh native CLI acceptance passed catalog
  preparation but failed ownership/catalog matching; MCP was skipped.
  A later diagnostic classified seven configured ownership-only IDs; the approved
  Web scope is now implemented and checked offline. Unconfigured IDs and invalid
  evidence still fail. Fresh native CLI/MCP acceptance passed with matching metadata
  and evidence for 169 Web-catalog books: 36 purchased and 133 unknown.
  No live sharing was observed. This acceptance did not check book content.
  Unsupported platforms stop before any network request. Help and MCP
  instructions report the implemented Web-catalog scope.
- First-party library JSON route evidence for source metadata and current-account
  ownership. A separately approved three-attempt native check accepted both JSON
  responses within 1 MiB. An ignored, acknowledgment-gated Windows probe has
  synthetic checks for redaction, byte/request caps, and no retries or redirects.
  A separately approved follow-up verified the source count but stopped at the
  existing 100-record page cap and reported unmatched book-path rules.
  The user then approved the separate catalog cap, supplied marketplace attribution,
  and account-level sharing without an invented context. Neither probe scope
  authorizes another request. The 1 MiB cap is unchanged.
- Shared API call catalog with stable IDs, service bases, authentication evidence,
  known inputs and outputs, limits, and unresolved contracts. Links from the README,
  roadmap, and survey make the research reusable across implementation issues.
- Sourced D&D Beyond API survey covering the observed Rules menu, character-builder
  game data, character/campaign reads, and related services. It separates approved
  live observations, public client routes, third-party candidates, and unresolved
  book contracts. A later approved three-page inspection records library metadata
  and selected-book HTML outline/section structure. A separate native probe accepts
  source HTML but stops at a chapter redirect. A user-requested repeat identifies
  a marketplace or purchase target without following it. Pinned MrPrimate importer,
  public proxy, and adventure companion research adds mobile book-access and
  download candidates. It distinguishes whole-book delivery from bounded reads.
  Library-size, native chapter, and fresh-access contracts remain unresolved.
  No production resource reads are added.
- Shared protected-session lifecycle with Windows CLI `auth validate` and
  credential-free MCP `auth_validate`. Explicit checks make one fresh fixed-service
  exchange. A process-local bearer cache uses service-issued expiry, rereads the
  protected entry before reuse, stops after rejection, and never persists tokens.
  Portable synthetic tests and actual CLI/MCP process checks cover validation
  parity, bounded exchange, cancellation, denied access, and logout cleanup.
  Local status remains stored-unverified. Cookie expiry and upstream revocation
  remain unknown. Live resource reads remain unsupported; Linux implementation
  is tracked in #52.
- Completed Windows human-controlled browser login and protected handoff.
  Approved Chrome and Edge Dev tests passed actual product-console login,
  direct-service validation, native protected save, restart/status, logout,
  repeated logout, and final absence. Hosted Chrome/Edge synthetic jobs and
  three-OS Rust checks passed. The shared core contract is agreed with #30.
  macOS/Linux browser login and reusable live-session handling remain separate.
  Earlier authentication entries below record intermediate milestones; their
  incomplete-state notes are historical, not the current Windows login status.
- Real Chrome/Edge process checks for the product browser controller, native
  relay, private Windows pipe, Noise pairing, and shared completion. The fixture
  uses only invented cookies, local mock responses, and in-memory storage.
  Cancellation does not save; lost acknowledgement remains indeterminate.
  Windows CI runs this separately from receipt-only feasibility checks.
  Windows archives now include the native host and bounded manual browser ZIP,
  with package identity, permission, and rejection checks.
- Windows native-host setup and owned removal with explicit browser and stable
  directory selection, public manifest preview, and confirmation. Conflict
  checks cover both registry views and hives, including Edge fallback locations.
  Existing foreign setup is not overwritten. Registry creation uses a Windows
  transaction. The user accepted registry entries, manifests, and launch mapping
  as trusted installed configuration. Actual product browser integration,
  packaging, and fresh approved live/save evidence remain incomplete.
- Manual Chrome/Edge login form in a user-selected separate browser window.
  Explicit consent and bound native authorization gate the single selected
  cookie query. Keys are cleared from the form before connection. Final
  acknowledgement gates saved-session evidence; failed or cancelled pending
  queries cannot submit later. Shared invented production recipes now drive
  browser and Rust codec/relay checks. Offline logic and synthetic UI rendering
  checks passed. Real installation and end-to-end evidence
  remain incomplete.
- Actual Windows native-host executable and terminal-gated CLI login
  orchestration. One-use pairing now reaches real shared validation and save,
  with concurrent cancellation and final browser acknowledgement. A fixed
  five-second save wait prevents late write admission. Post-submit failures
  cannot report unchanged storage without the CLI's confirmation. Offline
  process and paired local-service/in-memory-store checks cover refusal,
  cancellation, rejection, timeout, uncertain writes, and lost/wrong receipts.
  Browser setup and end-to-end product evidence remain incomplete.
- User-reported one-use Edge API metadata evidence and the selected Windows
  `cobalt-session-v1` contract. Windows parsers enforce its 2,552-byte value
  limit. The paired controller fixes the profile before authorization and
  rejects changes at open or submit. Production-bound receipt conversion moves
  material into the shared core without a credential copy; synthetic receipts
  are rejected. Offline tests use invented bytes. The metadata scope is
  consumed; diagnostic removal is unconfirmed. Product login remains unsupported.
- User-accepted Windows pairing boundary: the one-use, user-entered key
  authorizes the application connection without independent extension-launch
  proof. Installed code and process memory remain trusted. Origin checks,
  consent, local pipe controls, deadlines, and replay rejection remain required.
- Shared Windows session establishment with one fixed direct TLS exchange,
  the user-accepted positive account and future bearer-expiry rule, and one
  confirmed protected save. Versioned cookie bytes fit the 2,560-byte native
  limit; derived bearers and account claims are not persisted. Atomic
  cancellation/write admission and worker-owned reservations preserve pre-write
  state and report uncertain started saves. Offline tests use local services
  and in-memory keyring entries. Product browser login remains unsupported.
- Separately approved fresh-cookie field evidence: HTTP 200 with a nonempty
  token, positive nameidentifier, and future expiry. Negative and older-cookie
  rejection evidence remains distinct. No product validation, content read,
  or protected save occurred; all live request scopes are consumed.
- Separately gated developer validation-field comparison with a maximum of
  three approved direct exchanges, hidden real-cookie input, fixed anonymous
  and expiry facts, zeroizing owned buffers, and no storage or content access.
  Seven new offline checks cover field redaction, bounds, approval, terminal
  refusal, missing-token negative evidence, and actual mock HTTP behavior.
  JWT decoding does not validate a
  product session. The live comparison remains ignored by default.
- Windows single-instance handoff endpoint with safe owned-handle transfer,
  reservation-bound server lifetime, logon-only client access, explicit owner
  control denial, anonymous client security QoS, and bounded connection waiting.
  Drop closes without blocking flush workers. Eight endpoint checks and actual
  paired-pipe process cases cover access, receipt, rejection, and cleanup.
  Application pairing is still required; product browser login and session
  validation remain incomplete.
- Windows pending-login reservation with a logon-specific namespace, first-instance
  ownership, one non-inheritable server handle, and a protected deny-all Owner
  Rights DACL. The reservation accepts no client and grants no data, pipe-instance,
  or permission-change rights. Offline checks cover competing processes, normal
  exit, owned-process termination, rejected client rights, and a pre-existing
  foreign object. The complete application handoff and product login remain incomplete.
- Interactive terminal pairing display with redirected-output refusal, canonical
  43-character base64url keys, an owned alternate screen, explicit cleanup,
  process-local display exclusion, and redacted errors. Six unit checks and one
  process refusal check passed. An invented-key Windows native-console preview
  completed rendering and close. Product endpoint and browser integration remain
  incomplete; terminal/OS copies have no erasure guarantee.
- System-generated, redacted 256-bit pairing keys and separate 128-bit public
  transactions using pinned `getrandom` 0.4.3, without a randomness fallback.
  A consuming application controller now sends authorization only after a
  consented open on an already paired connection and returns one bound receipt,
  never login success. Eleven flow checks and two key/error checks passed
  locally. Ownership doctests reject repeated transfer and receipt.
- Bounded encrypted host-to-CLI streams with a fixed binary envelope, consuming
  pairing tickets, shared deadlines, directional frame budgets, and failure or
  cancellation cleanup. Sixteen stream checks and three separate-process checks
  passed locally on Windows. The helper now uses core-generated authorization
  and rejects wrong transactions as well as wrong keys. It requires an explicit
  feature build; the Rust CI matrix includes these checks. Product key delivery,
  OS-isolated IPC, browser integration, validation, and save remain incomplete.
- Encrypted pairing primitive using pinned `snow` 0.10.0 and a fixed
  Noise PSK handshake and a consuming, expiring pairing ticket. Thirteen offline
  checks cover real encryption, proof failures, tampering, replay, bounds, safe
  causes, and exact ticket deadlines. User-mediated secret delivery, OS-wide
  pending-login control, and native IPC are not yet implemented.
- Separately gated, ignored negative-authentication probe with fixed absent
  and invented-cookie requests, HTTP-status-only reporting, and stop conditions.
  Nine offline checks passed. No real account, credential-store operation, or
  live request is enabled by the default tests.
- Development-only Chrome and Edge synthetic native-messaging checks with a
  feature-required Rust fixture host, isolated profiles, narrow invented cookie
  scope, and a rejecting local proxy. Local checks cover real cookie APIs,
  missing registration, wrong extension origin, absent consent, no pending
  authorization, native receipt, and owned cleanup. Separate Windows browser CI
  jobs are defined but have not run. No account validation, protected save,
  authenticated CLI channel, or product extension is added.
- Shared version 1 handoff message parsers and bounded async frame readers and
  writers for the invented profile. Owned input and credential allocations are
  zeroizing; error chains hide peer and dependency text. Tests execute shared
  message and frame recipes, exact bounds, duplicate fields, frame budgets,
  deadlines, and cancellation. No authenticated transport, native-host ingress,
  product browser integration, or product login is enabled.
- Offline Rust consistency checks for the shared browser handoff fixture.
  Checks cover canonical message shapes, proposed bounds, unique case IDs,
  message references, and safe expected error effects. They do not execute
  event recipes, authenticate peers, or implement product login.
- Proposed version 1 browser-to-host and host-to-CLI contracts, a shared core
  session-establishment API proposal, and canonical synthetic conformance data.
  The contract checkpoint remains blocked on application-peer authentication,
  the production cookie profile, and core validation/persistence agreement.
  No product login, host registration, or credential access is added.
- Dedicated CLI command and local stdio MCP tool references, with exact inputs,
  output contracts, errors, safety bounds, and clearly labeled synthetic examples.
  README interface sections now link to these references. Live reads remain unsupported.
- Manual CLI/MCP capability inventory and shared bounded process suite, with
  separate passed, failed, blocked, and not-applicable results. Required missing
  live reads prevent full success. A manual-only `windows-latest` workflow still
  selects Visual Studio 2022 Build Tools. An off-by-default test feature isolates
  native session entries. Offline harness checks cover safe reports and a
  per-submission Actions secret lifecycle. Live credential input and account
  requests remain disabled; no successful live coverage is claimed.
- Non-root Rust development container that installs the selected toolchain,
  portable VS Code tasks and settings, focused Copilot App tasks, GitHub Actions
  Copilot setup, and pinned rumdl Markdown style and offline local-link checks.
- Monthly Cargo and GitHub Actions dependency updates with separate security
  groups, confirmed maintainer and code-owner guidance, and contributor setup
  and maintenance instructions. No automatic merging or repository rules change.
- Chore and Documentation issue forms with purpose-specific fields and safe-data
  guidance. The existing Implementation form now covers feature requests and
  roadmap work. Contributor guidance explains how to select all four forms.
- Extracted-package verification for fixed Linux x86_64, Windows x86_64, and
  macOS Apple Silicon runners. Checks cover SHA-256, exact archive contents,
  runtime-independent startup, offline CLI/MCP failures, local stdio discovery,
  and isolated synthetic client registration. Rejection tests cover damaged
  packages and wrong package contracts. No live credentials or clients are used.
- Packaged native installation guide with checksum and extraction commands,
  OS/runtime and trust limits, troubleshooting, and explicit v1 release blockers.
- Resource-first `mcp start` and `mcp install` commands. Start launches the
  sibling native MCP server with inherited stdio and exit status. Install
  supports user-level VS Code Copilot Global, Claude Code, and Copilot CLI
  settings with preview, confirmation, safe JSON merging, and offline tests.
- Local stdio MCP server using rmcp 3.8.0 with seven read-only tools, strict
  schemas, explicit bounded book continuation, safe typed core error messages,
  and process tests for protocol discovery and tool calls. Live reads remain
  unsupported and return explicit tool errors.
- Resource-first `character list/show`, `campaign list/show`, and
  `book list/outline/read` CLI adapter with offline process tests, table/JSON/TSV
  list output, header control, preserved structured JSON, safe typed diagnostics,
  and stable 0/1/2 exits. Production reads fail explicitly as unsupported.
- Runtime Bash, Elvish, Fish, PowerShell, and Zsh completions generated from the
  actual clap command definition without credential or account access.
- Shared versioned section continuation tokens with a 16 KiB encoded cap,
  strict URL-safe parsing, redacted failures, and synthetic cross-process tests.
  Tokens do not grant access; reads retain the 4,096-byte UTF-8 text bound and
  fresh access/source checks. No automatic continuation or content cache is added.
- Offline core book outlines with a 1,000-entry cap and selected-section reads
  with a 4,096-byte UTF-8 text cap, fresh supplied access checks, source URLs,
  opaque revision-bound cursors, explicit completion, typed redacted failures,
  synthetic tests, and a runnable navigation example. No live book reads,
  automatic continuation, content cache, or CLI/MCP exposure is added.
- GitHub Copilot App tasks and a PowerShell Cargo wrapper that load Visual Studio
  2022 Build Tools on Windows for run, build, test, lint, and documentation checks.
- Offline core character and campaign records with unknown JSON preservation,
  opaque identifiers, campaign associations, optional HTTPS source metadata,
  duplicate conflict checks, bounded complete pagination, typed failures, and
  synthetic tests. Live reads, endpoints, and CLI/MCP operations remain blocked.
- Offline core library metadata assembly with explicit purchase and sharing
  evidence, source URLs, duplicate conflict checks, bounded complete pagination,
  redacted typed failures, and synthetic tests. No cached grants, live discovery,
  account reads, or CLI/MCP book interfaces are enabled.
- Shared protected local session operations with explicit Windows Credential
  Manager, macOS login Keychain, and Linux Secret Service backends, bounded opaque
  secrets, redacted typed failures, and synthetic store tests. No plaintext fallback
  or product credential import is available.
- Resource-first `auth status` and `auth logout` commands for local presence and
  removal only. `auth login` reports the browser-handoff blocker without collecting
  secrets or starting a browser. Stored sessions remain unverified; upstream
  exchange, expiry, refresh, revocation, and MCP session use remain unavailable.
- Offline-tested async core HTTP boundary with explicit HTTPS origins, GET-only
  typed JSON reads, bounded time, size, concurrency, retries, Retry-After handling,
  redirect rejection, sensitive session headers, and redacted typed error causes.
  No D&D Beyond hosts or endpoints are enabled, and neither binary sends requests.
- Three-crate Rust foundation with help, version output, and offline process tests.
- Development and agent guidance, architecture, authentication design, and roadmap.
- CI checks, issue and PR templates, and native binary packaging.
- Dated access feasibility assessment with official sources, per-read permission
  questions, browser-login limits, and a blocked live integration gate.
- Personal interactive lookup scope and a browser-handoff comparison based on
  native OAuth and cookie documentation.
- Ignored, authentication-only developer probe for a manual Cobalt session
  exchange, with hidden input, bounded requests, redacted errors, and synthetic
  offline tests. One successful live exchange was reported by the user on
  2026-10-27; data reads, expiry, and automatic login remain untested.

### Changed

- Updated the Linux Secret Service store to version 2 and zbus 6 to remove
  unmaintained dependencies. Existing native stored-entry compatibility remains
  unverified; process-only authentication does not use this store.
- Updated `snow` to 0.10.3 and its Curve25519 dependency to a patched version
  for RUSTSEC-2026-0620. The pairing protocol and selected features are unchanged.
- Species show permits repeated collection IDs with distinct positive type IDs.
  An ID that selects multiple records still fails; no variant or access is guessed.
  A redacted live diagnostic found this pattern. A focused live core list and
  detail check passed with a different unique ID.
- Feat show accepts canonical links to declared parents on unselected rows.
  Selected links still must match their own ID. No parent access is inferred.
  A redacted live diagnostic found this link pattern. A focused live core
  list and detail check later passed with a different selected feat.
- Raised only the background and species show collection input caps to 2 MiB.
  Other response caps, the 1 MiB result cap, and access checks remain unchanged.
  Focused live core checks passed for background and species.
- Magic-item CLI/MCP show now accepts numeric website IDs or complete slugs and
  reads checked description HTML instead of an API definition. Numeric IDs use
  checked tooltip name metadata, one name-filtered lookup page, and only the
  exact ID's canonical detail link under one identity and deadline.
  Tooltip content is not returned. Missing lookup-page IDs fail without scanning.
  API definition keys and page selectors are rejected. MCP `id` retains `slug`
  as an exclusive input alias. Optional raw HTML defaults to false. Compact magic table/TSV
  lists expose the numeric ID; JSON keeps both ID and slug.
  Original item markup stays strict without rejecting errors in surrounding UI.
  One exact same-item Cobalt registration is excluded through the shared spell/item
  check without execution; other scripts still fail.
  Complete passive description markup survives; active, protected, malformed,
  mismatched, missing, denied, expired, and challenge pages return no detail.
  Full slugs keep one cookie detail request; numeric IDs use at most three GETs
  without generated slugs, caching, or API/configuration reads. Equipment show
  and retained core API magic readers stay unchanged. Native Windows CLI acceptance
  passed for selected full-slug and numeric-ID reads. Numeric show also has
  synthetic CLI/MCP coverage. Accept the website's verified application/x-javascript
  tooltip media type without executing callback text. Wider pages, live MCP,
  and real sharing remain unverified.
- `equipment list` and MCP `equipment_list` now send all seven website filters
  before pagination through the existing equipment search operation.
  Table/TSV columns are `id`, `name`, `cost`, and `weight`; JSON returns website
  IDs/slugs, checked links, filters, and explicit paging without mixed API counts.
  Equipment search remains available. API show is unchanged and cannot use website
  IDs. No identity mapping, fallback, automatic continuation, or live checks are added.
- `magic-item list` and MCP `magic_item_list` now send Basic and Advanced Filters
  to the website before pagination, using the shared search operation.
  Raw-label type/rarity/tag inputs become website option IDs. List output uses
  website identities and explicit paging, without mixed API counts.
  Tables/TSV remain compact. Core API readers stay unchanged.
- Equipment and magic-item table/TSV lists omit source references, URLs,
  and repeated page/count metadata. Magic-item table/TSV lists also omit tags.
  JSON lists and MCP output retain website metadata and explicit paging.
  Equipment `show` retains its existing API data.
- Spell CLI and MCP output omit `raw_html` by default. CLI
  `--include-raw-html` and MCP `include_raw_html: true` include the actual
  HTML string. Readable output no longer repeats converted source text under
  `Raw HTML`. Explicit `--output html` remains available.
- Add `monster show --raw` and matching MCP `raw: true` as an explicit backup
  without lookup mapping or its configuration request. Keep the existing detail
  envelope and unchanged `raw`; omit `resolved`. Default mapping, access checks,
  limits, and selected HTML source checks stay unchanged.
- Add separate `resolved` monster detail metadata to CLI and MCP while keeping
  `raw` unchanged. One credential-free public configuration read follows the
  selected detail access and identity checks. Names cover abilities, saves,
  alignment, CR, size, type, subtypes, environments, conditions, damage
  adjustments, languages, movements, senses, and skills. IDs and nested values
  remain; unknown IDs have a null name and explicit unresolved status.
  Source/account IDs stay unmapped. Complete used tables validate within local
  count, body, result, and deadline limits. Lookup failures return no partial
  detail or automatic raw-only fallback. List requests and detail authorization do not
  change. Native lookup acceptance remains unverified.
- Add readable `access` labels to monster CLI and MCP metadata while preserving
  numeric `access_code`. Codes 1/2/3 map to `available`, code 4 to `stat_block_locked`,
  and other codes to `unknown`. Labels describe website access only.
  The official monster client checks access separately from `isLegacy`.
  Raw-detail authorization and unknown-code handling for detail remain unchanged.
- Replace monster HTML-first listing with one bounded bearer JSON search.
  CLI and MCP share `skip` default 0, `take` default 10 with local range 1-100,
  and source `total` with checked nullable `next_skip`. No HTML fallback,
  selected-ID discovery, local filtering, or automatic continuation remains.
  Use client-derived query keys, repeated IDs, CR service IDs, `t`/`f` booleans,
  and default `showHomebrew=f`. The homebrew selector above adds mixed and
  homebrew-only queries. Tags and Source Category remain supported.
  Replace `page` and arbitrary `size_ids` with offsets and size bounds 2-7.
  Reject Mythic and Partnered Content options; the old partnered exclusion is
  no longer implied. Complete pagination, all rows, and exact access keys
  validate before output. List metadata includes locked entries without raw fields
  or content-access grants. Selected raw detail and its access rules stay unchanged.
  Documentation records source/probe evidence and native/live acceptance limits.
- Updated rmcp from 3.8.0 to 3.9.0 for RUSTSEC-2026-0462 and the locked
  async-executor from 1.14.0 to 1.14.1 to remove a yanked version.
- Share MCP tool declarations and cancellation handling. All 24 tool names,
  input schemas, outputs, and errors remain unchanged. CLI commands and core
  operations are unchanged.
- Shared CLI read cancellation, filter assembly, pagination formatting, and
  output options. Live reads use shared operation defaults. Commands,
  help, completions, output, and exit codes remain unchanged.
- Backlog and authentication guidance now prioritize Windows/Linux CLI and MCP
  terminal use. #52 owns planned process-only `CobaltSession` environment input,
  hidden CLI input, explicit protected save, and Linux session/read support.
  Browser assistance stays optional. #34 separates simple-use acceptance from
  optional paths and hardening; macOS/Claude Code validation stays in #62.
  These scope changes do not implement authentication or establish new test passes.
- Document the Windows x64 Visual C++ v14 Redistributable as a package runtime
  requirement, with supported WinGet and Microsoft download paths. Record clean
  Windows and Ubuntu 24.04.5 package startup evidence for test candidate `0.1.0`.
  This evidence does not establish minimum OS versions or release acceptance.
- Align current login, architecture, roadmap, and installation guidance with
  verified Windows behavior. Remove obsolete fallback and validation-gate
  planning text while retaining dated evidence and accepted trust limits.
- Share cancellation and original/phase deadline checks in the establishment
  controller instead of repeating save-worker guards.
- Rename the browser source directory to `beyond-gate-browser-extension` to
  match the product's component names. Extension identity and archive names
  remain unchanged.
- Recorded the bounded validation comparison: absent-cookie HTTP 200 without a
  token, invented-cookie HTTP 401, and a separately approved real-cookie HTTP
  401. Both denials stopped their scopes. No authenticated session or protected
  save is established; rejected input is not guessed to be expired.
- Recorded user-reported non-secret Edge cookie metadata and the separately
  approved Windows synthetic-store results. All four isolated native assertions
  passed with cleanup. The full manual suite still returned exit 1, with five
  failed installation-harness cases and 47 blocked live cases. No real-cookie
  save, product session, or complete validation contract is established.
- Recorded the separately approved negative-authentication result: the
  absent-cookie request returned HTTP 200. The bounded check stopped before
  its second request and read no body. A successful status cannot establish
  service validation; response meaning remains unverified.
- A second, separately approved absent-cookie JSON-shape observation returned
  HTTP 200 with no nonempty `token` and a positive `ttl` field. Only status and
  field-presence Booleans were reported; the bounded owned body was zeroizing.
  No authenticated-session or token-lifetime claim is made.
- Recorded pinned public cookie-selection and token-exchange source evidence.
  Mocked cookie callbacks and a token-field check do not establish the production
  cookie attributes or upstream negative-authentication behavior. Documented
  that generic credential storage does not itself authenticate an application
  peer. No live authentication request or credential-store access was performed.
- Refined the browser-login contract checkpoint with the remaining launch-proof,
  cookie-profile, and shared-core decisions. Recorded the Windows 2,560-byte
  credential-blob limit and the existing HTTP cookie name/value bound.
  A session-only synthetic test confirmed pipe metadata on standard handles;
  reviewed Chromium named-pipe launch behavior does not prove extension identity.
  All three gates remain blocked. Protocols, synthetic fixtures, product login,
  and credential access are unchanged.
- Record the Windows-first browser-handoff gate review, including OS-reported
  pipe peer IDs, safe Rust transport candidates, and the limits of parent-process
  checks. Chrome and Edge remain targets, not verified product support.
  Login stays blocked pending authenticated launch, cookie-profile evidence,
  and the shared core session contract. No runtime behavior changes.
- Record the existing-browser review for #29 and the later user-approved
  extension evaluation. Document cookie-permission limits, a native-messaging
  candidate with 14 session-only synthetic tests, the user-reported successful
  synthetic Edge handoff, requested Chrome support and fallback, and remaining
  browser and account checks. Keep login blocked and #30 lifecycle work separate.
  No product browser, credential, or network behavior changes.
- Update repository AI guidance to reflect local auth and MCP features while
  keeping live reads unsupported. Separate operational instructions from
  authoring rules and check commands, paths, and CI details against the repository.
- Remove the blanket upstream-permission development stop gate at the
  maintainer's request. Keep dated evidence, access-control protections, technical
  contract requirements, and separate approval for live account tests and
  credential access. Unsupported operations still fail; diagnostics now state
  the missing technical implementation instead of the removed gate.

### Fixed

- Dependency policy fixtures reuse the workspace lockfile before offline
  resolution, so cached yanked versions do not prevent the synthetic checks.
  Updated `serde_json` to 1.0.157 for RUSTSEC-2026-0649 and RUSTSEC-2026-0650.
  Dependency policy, rejection tests, and JSON features are unchanged.
- Monster show accepts and preserves a fresh detail access code of 2 in CLI and
  MCP. Code 1 still works. Code 4 is denied, and code 3 and other unverified codes
  remain unsupported. List metadata cannot grant detail access.
- Removed the unused chrono advisory exception after the dependency left the
  lockfile, restoring the strict dependency policy check.
- Package checks use a complete website slug for equipment show. The unknown
  argument check still requires exit code 2, empty stdout, and the exact diagnostic.
  MCP checks include both new item search tools in discovery and unknown-field rejection.
- Numeric magic-item show validates the original tooltip title, not unused
  tooltip description styling. This fixes rejection of Akmon's metadata by
  the `active_style` check. ID/type/URL, original title, passive title content,
  body/DOM bounds, exact lookup identity, and final detail checks remain.
  Original magic-item detail HTML failures now have a specific redacted error.
  Akmon's remaining error was `No <p> tag to close`. Magic detail now permits
  only that standard empty-paragraph repair for a closing `</p>`, without
  removing description text. Other original errors, tokenizer errors, changed
  boundaries, access failures, and active content still fail.
- Remove `skip`, `take`, `total`, and `next_skip` columns from monster tables.
  Keep pagination unchanged in JSON and TSV output.
- Keep locked monsters in metadata-only CLI and MCP lists instead of rejecting
  the whole page. Preserve reported numeric access codes and pagination without
  returning raw fields or granting detail access. Selected detail checks remain unchanged.
- Update locked `url` from 2.5.8 to 2.5.9 and its required `form_urlencoded`
  dependency to 1.2.3. This fixes RUSTSEC-2026-0592, a stack overflow when
  resolving the origin of nested `blob:` URLs. Dependency policy is unchanged.
- Hidden cookie prompts no longer reject ASCII input when a terminal forwards
  Ctrl+V or Ctrl+Shift+V before the pasted text. This applies to process-only
  validation/reads, supplied-input login, and legacy prompt import.
  The terminal supplies the text; no clipboard access is added. Paste guidance
  recommends Ctrl+Shift+V or the terminal's Paste command because Ctrl+V can send
  only a shortcut, not clipboard text.
- Clean-Windows acceptance reports resolve relative destinations from the
  PowerShell location and reject non-FileSystem destinations. Report or cleanup
  failures no longer replace the original acceptance failure.
- Clean-Windows process capture prevents .NET Framework from adding a UTF-8 byte
  order mark to redirected stdin on UTF-8 hosts. It restores the parent input
  encoding after process creation. A raw-stream child checks both parent encoding
  modes and payloads with and without the mark. Expected inspector failures no
  longer leak a failing exit code after all regression assertions pass.
  Product binaries and package checks remain unchanged.
- Hidden CLI input now uses Ctrl+D to submit on every platform. Enter and pasted
  line breaks invalidate the input without submitting or restoring echo.
  Split-read multiline paste checks cover hidden rejection and zero exchanges.
- Book selection validation now reuses the core's canonical ID and cursor-scope
  checks before hidden input. Synthetic CLI import processes check success and
  Ctrl+C before and after write admission without real credentials or storage.
- CLI resource requests now use shared preparation before hidden cookie input.
  Invalid output controls, filters, and continuation input fail without opening
  the prompt. Normal and prompted reads preserve the same errors and exit codes.
- Package verification includes both equipment tools in the exact MCP inventory
  and checks invalid equipment input before session or network access.
- Class/subclass tables now check an 8 MiB presentation limit before allocating
  padded output. Exceeded limits fail explicitly with empty stdout instead of
  expanding bounded metadata into excessive padding. JSON and TSV remain complete.
- Desktop acceptance guidance no longer proposes implemented character/campaign
  reads as account-free checks. Input rejection must stop before session access.
  Installation guidance distinguishes `auth_validate`'s lack of credential input
  from its protected-store and service access. Historical candidate results stay
  unchanged; authentication implementation precedes new Windows/Linux acceptance,
  and macOS/Claude Code checks remain deferred to #62.
- The credential-free manual suite now checks Windows login's interactive-terminal
  refusal instead of the unsupported-platform message. Other platforms keep
  their existing expectation. Product login behavior is unchanged.
- Package evidence resolves relative report paths from the current PowerShell
  location. Privacy checks reject private paths even when JSON escapes their
  backslashes.
- Book article checks resolve purchase links against the selected page and reject
  same-site marketplace paths as well as the dedicated marketplace host.
  Structural validation now enforces depth and element limits before unbounded
  heading-visibility work can occur.
- Windows package checks now test CLI and MCP library input rejection before
  discovery instead of expecting implemented library reads to be unsupported.
  Valid Windows library requests are not account-free checks. Other unsupported
  reads and non-Windows library checks keep their existing assertions.
- Synthetic Chrome/Edge runners now report safe installed-browser startup
  metadata, bounded launch-cause and stderr categories, and fixed owned-process
  startup state. Primary failures remain visible
  if cleanup also fails, and all owned cleanup actions are attempted. These
  diagnostics do not establish the hosted Chrome startup cause tracked in #55.
  Manual stack-diagnostic runs can take one early, non-suspending observation
  before driver shutdown. Its timing and phase stay separate from the failure.
  Existing browser deadlines and normal CI behavior remain unchanged.
- Failed synthetic browser launches now abort and await their owned browser
  process before removing the profile. This prevents directory cleanup from
  racing Puppeteer's asynchronous failure shutdown. Cleanup failures still
  fail the run and preserve the original launch cause.
- Windows synthetic login service now restores blocking mode on accepted
  sockets before bounded HTTP reads. Delayed or fragmented requests no longer
  fail with `WouldBlock`. Fixed fixture diagnostics identify safe I/O categories
  without printing request data or credentials.
- Check the five-second save deadline in the blocking worker before storage
  setup and write admission, even when the async timeout has not run.
- Check native-host registry ownership and remove matching mappings in one
  Windows transaction. Concurrent changes cannot cause a foreign mapping to
  be deleted.
- Reset accepted synthetic authentication mock sockets to blocking mode before
  applying I/O timeouts. This prevents inherited nonblocking mode from causing
  Windows `WouldBlock` failures in offline exchange checks.
- Documentation checker tests now return success after all assertions pass,
  instead of returning the last expected rejection's exit code to GitHub Actions.
- Use the Visual Studio 2022 Cargo wrapper in contributor command examples on
  Windows.
- Use PowerShell 7 and the existing Visual Studio 2022 Build Tools wrapper for
  Windows Rust CI, consistent with native release packaging.
- Correct stale CLI help, README, and changelog statements about local MCP
  serving. Browser login and live reads remain unimplemented.
- Keep Visual Studio setup messages out of the Cargo wrapper's success stream
  so in-process callers can parse metadata.
- Stop before starting an HTTP attempt when a queued permit becomes available
  after the total deadline. Accept case-insensitive identity content encoding.

Windows account login and local stdio MCP serving are available. Live D&D Beyond
reads remain unsupported, including through MCP tools.
