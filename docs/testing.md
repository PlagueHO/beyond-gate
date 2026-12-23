# Manual capability tests

**Full live capability coverage remains blocked.** The shared suite runs
the real CLI and MCP executables. It does not replace their read operations with
fixtures. Windows library discovery includes category selection and title cleanup;
the approved Web-catalog scope now handles configured ownership-only sources.
Fresh native Web-library CLI/MCP acceptance passed. Windows bounded book source
operations have synthetic process coverage. Separately approved native book
acceptance passed for one selected chapter with matching outlines and initial
chunks. Live continuation and sharing remain unchecked.
Character and campaign reads now have fixed, bounded Windows implementations
and synthetic process coverage. Live CLI/MCP process acceptance has not been
run for these reads. The separate selected entity suite has live core-reader
coverage. The shared process suite keeps a zero live-request budget. Its
credential-free contracts reject extra
input for all three book commands and their MCP tools before session access.
They do not call character, campaign, or book operations with valid input.
Each new local `--name` filter has one PowerShell validation case for
`character list`, `campaign list`, `species list`, and `book list`.
These cases reject padded names before hidden input or session access.
The existing help cases also pass valid `--name` values.
Synthetic Rust process tests check matching results, output formats, and read limits.

The [issue #27 plan](https://github.com/PlagueHO/beyond-gate/issues/27) permits
this blocked-first stage. It does not authorize live tests. A supplied cookie
does not change this suite's zero live-request budget.

## Shared process-only authentication checks

Issue #52 adds core tests for environment presence, invalid and non-Unicode input,
prompt precedence, no fallback, rejection, process logout, and zero store opens.
Explicit import uses mock stores and a loopback exchange. Tests check validation
before save and keep storage failures distinct from uncertain writes.

CLI process checks cover source-aware status/logout, restart, import selection,
malformed input, and redirected-input refusal. Book selection failures, including
cursor scope mismatches, keep the same errors before hidden input.
The `adapter_process` suite checks import success output and exit status. It sends
real Ctrl+C before and after synthetic write admission to check preserved prior
storage and conservative `save_indeterminate` reporting.
The development-only
`hidden_terminal` test uses portable-pty and the real CLI runner with local mock
services. It checks hidden typing/paste, Backspace, Escape, Ctrl+C, terminal
restoration, and redirected result stdout. It also checks full-length input,
invalid Unicode, tabs, oversized pastes, and multiline pastes split across reads.
Ctrl+D submits on every platform; Enter never submits. Invalid input stays
hidden until Ctrl+D or cancellation. Failed input makes no exchange request.
No account or native store is used.
The Unix build selects crossterm's
[poll-based terminal backend](https://docs.rs/crossterm/0.29.0/src/crossterm/event/source/unix/tty.rs.html)
to handle pastes across multiple read buffers.
The MCP `session_process` suite repeats resource and validation parity
through environment selection, including book chunks, explicit continuation,
access loss, and cancellation. Product-binary checks cover malformed environment
input with discovery and validation through direct MCP and the real sibling launcher.
Build both binaries before the focused product-binary checks below.
The existing cross-platform CI jobs include these tests. Fixtures do not remove
the macOS production read gate.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --test cli --test hidden_terminal --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 build --workspace --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test cli --test session_process --locked
```

Local synthetic terminal checks passed on Windows ConPTY and a Linux-container
PTY. The Linux run used the repository-selected toolchain and a read-only source
mount. It used synthetic input and mock services, with no credential or native-store
mounts. This does not prove packaged-binary, native-store, live-account, or
real-client compatibility. Hosted CI and macOS native acceptance remain unverified.
Retain #34's synthetic Linux Secret Service evidence within its original
feature-build scope. Do not repeat native-store access without separate approval.

## Equipment and magic-item synthetic checks

Magic website detail tests use invented pages through the same cookie transport.
They check copyable numeric list IDs and full slugs, complete passive descriptions, CLI/MCP parity,
raw HTML default/explicit output, HTML/Markdown, and old selector rejection before
storage. Canonical mismatch, malformed layout, active content, denial, expiry,
404, challenges, body/result bounds, and deadlines return no detail.
The safe route log requires one detail GET for full slugs, or exactly three
cookie GETs for numeric metadata, one lookup page, and canonical detail.
Wrong tooltip IDs/types/callbacks, malformed or active titles, oversized names,
same-name rows, missing lookup-page IDs, and no continuation have synthetic checks.
Unused tooltip styling and body repairs do not gate title metadata. Original
title errors, active title styles/attributes, identity-tag errors, and tooltip
body bounds remain checked. Numeric process fixtures include unused body styling.
Neither path adds API/configuration or linked-book reads.
Core equipment and magic API tests remain separate from adapter HTML show.
Equipment fixtures check complete statistics/description HTML, strict original
markup, canonical identity, denied/expired access, and unchanged body limits.
Hint checks cover last-result replacement, empty results, full-index validation,
missing IDs, poisoned data, bounded files, and explicit write errors.
CLI list-to-numeric-show and MCP equipment_list-to-equipment_show use actual
adapter operations and synthetic hint files, never native cache or credentials.
HTML/Markdown, optional raw HTML, input aliases, obsolete page/API keys, error
parity, and cancellation have process checks.
The separately approved Windows in-process CLI equipment check passed for six
name-filtered rows and Dagger ID `3` list-to-numeric-show. Both calls exited 0
with empty stderr; only identity/source and description/raw-option checks were
reported. It used one shared asynchronous deadline and production reads.
Temporary native test source was removed. Standalone native account launch,
live equipment MCP/Linux, wider pages, and real owned/shared behavior remain
unverified. No further live request is authorized by that used budget.
Native acceptance passed for one selected Windows full-slug CLI read.
A selected numeric Windows CLI read also passed after the checked tooltip media
type was added. Only identity and description-presence metadata were reported.
Broader items and live MCP remain unverified; further live checks need approval.
Separately approved Akmon diagnostics verified the tooltip title fix and
exact-ID lookup, but the numeric CLI check failed. Original detail validation
still failed at all tested boundaries. The narrower boundary was removed;
the original boundary remains. A later precise diagnostic identified only
`No <p> tag to close` on a closing `</p>`, with a closed unchanged item subtree.
The user approved only this HTML5 empty-paragraph repair. Synthetic process
fixtures now include it; focused tests preserve text and reject malformed end-tag
attributes, other closing-tag errors, changed boundaries, and equipment repairs.
The separately approved Windows in-process `magic-item show 1752516 --output json`
then passed with exit 0, matching identity/source/name, complete description
presence, default raw_html absence, and empty stderr. Responses stayed in memory.
Temporary native code was removed without snapshots. All live budgets are used;
further live reads need new approval. Wider items and live MCP remain unverified.

The package verifier includes `equipment_list`, `equipment_show`,
`magic_item_list`, and `magic_item_show` in its
exact MCP inventory. It checks unknown-field rejection through the packaged
server and CLI launcher. CLI equipment checks also reject unexpected arguments
before session or network access.

The [shared classifier](../src/beyond-gate-core/src/item_catalog.rs) tests the
explicit boolean `magic` rule without network access or credentials.
Synthetic cases cover overlapping gear, weapon, armor, and future categories,
rarity and derived inventory flags, and absent or malformed classification.
Missing values never default to equipment.
The runnable example uses invented JSON definitions.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --locked item_catalog
```

The [item read tests](../src/beyond-gate-core/src/item_catalog/read_tests.rs)
use owned loopback pages and the real shared HTTP/session path. They check
one-based paging, terminal and beyond-terminal pages, empty and magic-only
pages, mixed counts, composite identity collisions, unchanged raw fields,
bad unselected rows, ignored selectors, source references, size/row limits,
denied and expired sessions, timeouts, and cancellation. Public requests forbid both
cookie and bearer headers. Item requests require bearer and forbid cookies.
The safe route log checks exactly one configuration GET and one item GET.

Magic tests also check case-insensitive local label/name matching, OR within
arrays, AND across filters, attunement defaults, malformed filter metadata,
strict null/duplicate input, UTF-8 limits, and empty matches with continuation.
Core API equipment output and validation remain unchanged. Magic API requests use exactly
the same URL and request count regardless of local filters.

The [CLI process tests](../src/beyond-gate-cli/tests/adapter_process.rs) and
[MCP process tests](../src/beyond-gate-mcp/tests/session_process.rs) run the
real adapters against these compiled fixtures. They compare JSON and error
semantics, reject obsolete show page context and invalid input before credentials,
check safe TSV output, and check cancellation without a successful response.
There is no fixture selector in product invocations.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --test cli --test inventory --test adapter_process --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test cli --test session_process --locked
```

These offline tests do not prove native account compatibility or real
owned/shared access. Browser evidence is [separate](api-survey.md#equipment-and-magic-item-research).
See the [source contract](api-catalog.md#equipment-and-magic-item-contract-status).

### Separate website item search checks

The nearby `item_search` tests use invented forms and listing rows.
The existing item fixture serves website routes only with cookies and without
bearer headers. API routes retain their original header requirements.
Safe route logs check one listing request with exact selectors, no configuration
read, no API fallback, and no automatic continuation.
CLI/MCP equipment list checks cover all seven filters, list/search parity,
explicit paging, compact table/TSV output, and website-ID rejection by API show.
Equipment show retains the API raw-preservation and page-scoped error checks.

Cases cover strict null/unknown/duplicate input, numeric bounds, website
defaults, every supported filter key, option membership, ignored echoes,
type-checkbox behavior, declared subtype membership and malformed preloads,
empty results, pagination, malformed rows, duplicate identities, challenges,
denial, expiry, and row/body limits. Session guard cases reject selected detail
and other resources. CLI/MCP process checks exercise the shared reader and
compare JSON, errors, paging, and TSV output.
Magic list checks forward name and Advanced Filters to the website query,
preserve compact table/TSV columns, compare list/search JSON, and retain API show.
These synthetic checks do not verify native accounts or every live filter.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib item_search --locked
```

## Feat synthetic checks

The [feat core tests](../src/beyond-gate-core/src/feat/tests.rs) use invented
records and owned loopback sources. They check metadata, single prerequisite
selectors, repeated option IDs, form echoes, explicit empty results, duplicate
names, unchanged raw/source extensions, repeatable parents, and exact count/byte
limits. A selected link must match its row. An unselected row can use a
canonical link to its declared repeatable parent, even when that parent is
absent. Invalid, denied, rejected/expired, missing, malformed, incomplete,
conflicting, unsupported, and over-limit cases remain separate.
Wire checks enforce cookie-only website reads and bearer-only synthetic
collection reads. Cancellation does not retry or follow another route.

The [CLI adapter checks](../src/beyond-gate-cli/tests/adapter_process.rs) and
[MCP session checks](../src/beyond-gate-mcp/tests/session_process.rs) compare
actual CLI and rmcp data/errors, strict schemas, safe TSV output, and cancellation.
Invalid input and unverified production show are checked before credential
access. Compiled fixtures do not provide a product runtime selector.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --locked feat
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --test adapter_process --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test session_process --locked
```

Public form/client evidence is [separate](api-survey.md#feat-public-source-evidence).
One approved Windows structural pass used four requests within its six-request
budget and 60-second deadline. It confirmed the cookie-backed listing and one
bearer collection response under 1 MiB. It did not retain raw response data.
The live collection shape supports the same bounded selected-record contract
as Backgrounds. Native CLI/MCP acceptance and broader sharing coverage remain
unverified. Offline checks do not authorize live reads.
An approved redacted feat diagnostic found 17 parent links on unselected rows.
Twelve parents were present with matching links, and five were absent. No
selected feat link mismatch was observed. A subsequent focused live check
passed feat list but failed feat detail with the sanitized `read_failed` result.
A subsequent diagnostic confirmed that the selected ID was absent from the
checked collection. This does not establish that it is absent from the website.
A later approved collection check selected a different ID. A focused live core
check then passed both feat list and detail.

## Spell synthetic checks

The [spell core tests](../src/beyond-gate-core/src/spell/tests.rs) use invented
HTML and owner-scoped loopback services. They check explicit pages, repeated
classes and levels, cantrips, terminal and empty results, strict inputs,
form echoes, identity conflicts, pagination, missing detail, denial,
rejection/expiry, unsupported access structure, response/result limits,
deadlines, selected unknown HTML, and request budgets.
Detail checks compare the complete structured `raw` projection, displayed
string values, nested description HTML, and retained unknown subtree fields.
They check exclusion of the exact same-spell registration and rejection of
modified, external, duplicate, and protected scripts.
They do not read native credentials or a live account.

The [session process tests](../src/beyond-gate-mcp/tests/session_process.rs)
run the real CLI runner and rmcp stdio server with those synthetic sources.
They compare list/detail JSON, check safe error parity and empty failure stdout,
reject invalid/null/unknown input before session access, and check cancellation.
CLI process checks cover labeled stat fields, readable description HTML,
table/TSV detail, raw HTML omission by default, explicit CLI/MCP inclusion,
literal markup rather than duplicate converted text, and selected HTML/Markdown
output. Shipped help
checks cover filter meanings and copyable examples.
Inventories and package invalid-input checks include both spell tools.
The ordinary product binary has no spell fixture selector or endpoint override.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --locked spell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test session_process --locked
```

Browser evidence is [separate](api-survey.md#spell-browser-evidence).
The user confirmed one native selected spell read after the registration correction.
Broader native spell acceptance, denied HTML, ownership/sharing behavior, and
unchecked filter combinations remain unverified. No live acceptance is authorized
by these offline checks.

## HTTP timeout and retry checks

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib --locked --jobs 1 http::tests
```

These tests use synthetic loopback responses. The timeout-retry check waits for
the first wire request, then advances the Tokio clock by the production attempt
limit. It resumes real time before retry I/O so scheduler delays do not cause
extra timeouts. Recovery still requires exactly two requests and the second
response's value. Production time limits and retry counts remain unchanged.

## Windows portable runtime checks

The shared [Cargo configuration](../.cargo/config.toml) enables static runtime
linking only for Windows x64 MSVC builds. Use the existing Cargo wrapper for
debug, release, test, and documentation commands. Environment rustflag
overrides can replace this setting; do not use them to bypass it.

Run the import-policy regression checks with PowerShell 7.4 or later:

```powershell
pwsh -NoProfile -File .\scripts\test-windows-runtime.ps1
```

On Windows, this also checks process capture under built-in Windows PowerShell
5.1, including binary output, stderr, exit codes, and unwanted task output.
A raw-stream fixture uses the built-in .NET Framework C# compiler for this
development check only. It checks UTF-8 parent input encodings with and without
a byte order mark, and payloads both with and without that mark. The helper
uses a BOM-free stdin writer during process creation, then restores the parent
encoding. This prevents .NET Framework from adding bytes before the payload.
No bytes are removed from captured output. The fixture is removed after the check.
Packaged applications do not require .NET Framework.
The regression script exits successfully only after every assertion passes.
Expected inspector rejection codes must not set the enclosing CI shell's result.
To check the clean-guest helper's complete startup sequence locally against an
extracted candidate, run:

```powershell
powershell.exe -NoProfile -File .\scripts\test-windows-portable-process.ps1 `
    -BinaryDirectory <extracted-package> -Version 0.1.0
```

This local check does not claim clean-host acceptance.

The package verifier checks normal and delay-loaded imports in all three
extracted Windows executables. Its `binary.runtime` evidence case rejects
separately distributed Visual C++ runtime DLLs and unreviewed dependencies.
Windows system DLLs remain permitted. Other platforms mark this case
`not_applicable`. The package rejection suite substitutes a compiled `/MD`
fixture for each executable and checks the exact failed evidence case.

The packaged native host also receives an invented, length-prefixed pairing
preface with `consent: false`. It must return exactly one
`consent_required` error frame. This checks binary stdin/stdout without opening
a product endpoint, browser, native store, or account session.

These are offline checks on a development or CI host, not clean-Windows proof.
For clean-host evidence, check the exact ZIP on a clean
supported Windows x64 desktop without the redistributable or administrator
rights. Record the OS, runtime inventory, archive hash, CLI/MCP startup, synthetic
protocol exchanges, and cleanup. Use a user-local extraction path with spaces.
Do not install a runtime to convert that check into a pass. Static runtime
security fixes require a new build and package release.

On the clean guest, run the focused check as a standard user with built-in
Windows PowerShell 5.1:

```powershell
powershell.exe -NoProfile -File .\scripts\test-windows-portable.ps1 `
    -Archive <archive> -Checksum <checksum> -Version 0.1.0 -ReportPath <report.json>
```

The report parent must already exist and permit writes by that user.
This script rejects administrator tokens and preinstalled Visual C++ runtimes.
It checks installed-product records, runtime registration, and runtime files
in both Windows system directories before and after the test.
Reviewed legacy and .NET Framework DLL names are recorded separately only when
the read-only Windows
[file-protection API](https://learn.microsoft.com/en-us/windows/win32/api/sfc/nf-sfc-sfcisfileprotected)
confirms OS protection. The names alone are not sufficient. Ordinary runtime
DLLs such as `vcruntime140.dll` remain forbidden even if protected.
The Windows component inventory must also remain unchanged.
It extracts only the eight permitted package files into a unique user-local path with
spaces. It checks CLI/MCP help and version, an MCP initialization/discovery
exchange, one native-host refusal frame, and removal of the test installation.
It does not register clients or browsers. Its JSON report identifies the exact
archive hash and does not retain child output or private installation paths.

## Results and coverage

For archive-based checks and separate approval gates, use the
[desktop acceptance procedures](desktop-acceptance.md).
The package verifier's optional JSON report records offline case results,
candidate metadata, host versions, and cleanup. Manual acceptance cases remain
blocked, and `full_coverage` stays false. These reports do not replace the manual
suite or its separately approved native-store evidence.

Implement [#52](https://github.com/PlagueHO/beyond-gate/issues/52)'s shared input
and Linux production session/read paths before their new
[#34](https://github.com/PlagueHO/beyond-gate/issues/34) acceptance checks.
Environment mode must prove zero native-store calls and work without a browser,
desktop, D-Bus, or Secret Service. Hidden CLI input, explicit-source precedence,
no silent fallback, exchange/renewal bounds, and read parity need synthetic
process coverage. These checks are planned, not current passes.
Keep optional browser/protected-save and deeper hardening evidence separate.
macOS desktop and Keychain checks and Claude Code client checks are deferred to
[#62](https://github.com/PlagueHO/beyond-gate/issues/62).
Retain completed evidence within its tested candidate and scope. Earlier
unsupported character/campaign results do not authorize valid calls on current
builds. Use verified input rejection before session access for account-free
checks. Synthetic resource identifiers alone do not prevent live requests.
Backlog changes do not authorize native-store, browser, real-client, account,
or cloud tests.

The [Linux package-only follow-up](desktop-acceptance.md#azure-linux-package-only-follow-up)
records a disposable VM's command/runtime inventory, both binaries' startup,
new-login-shell PATH, reinstall, relocation, removal, and verified cleanup.
It used noninteractive SSH, not a desktop terminal. System Python 3 was present.
No credential, real-client, browser, or account operation was tested.
The passing shell report is not full desktop acceptance.

[`capabilities.json`](../scripts/e2e/capabilities.json) lists commands, argument
names, output formats, completion shells, installation clients, MCP tools, and
live assertions. The suite expands these into individually reported cases.
CLI parser tests and real MCP discovery detect inventory changes.

| Result | Meaning |
|--------|---------|
| `passed` | The selected assertion ran and passed. |
| `failed` | An assertion or required infrastructure operation failed. |
| `blocked` | A prerequisite is absent, or the case did not run. |
| `not_applicable` | A partial selection explicitly excludes the case. |

A `contract.*` pass proves unsupported errors or strict-input rejection only.
Corresponding `live.*` cases remain blocked. Help, successful authentication
probes, unsupported errors, and empty results do not prove live read coverage.
Testing redirected-login refusal does not prove a working browser handoff.

`full` returns a nonzero exit while any required case is not passed.
`contracts` selects offline command, protocol, and registration contracts. It
excludes native storage and live reads. It can pass but always reports
`full_coverage: false`. A missing inventory case, duplicate case, or failed
selected contract cannot produce full success.

## Browser handoff offline checks

### Background metadata and selected-definition checks

The [background core tests](../src/beyond-gate-core/src/background/tests.rs)
use invented data and owned loopback services. They check repeated website
filter encoding, same-response option validation, explicit empty results,
duplicate names, raw/source extensions, terminal collection validation, fixed
display links, strict input, count/byte limits, denial, rejected/expired
sessions, malformed/incomplete data, unsupported access fields, and cancellation.
Fixture services enforce cookie-only HTML and bearer-only JSON. Paths, not
credentials or response text, support request-count checks.

The [paired process suite](../src/beyond-gate-mcp/tests/session_process.rs)
compares real CLI JSON and MCP tool JSON, schemas, shared errors, table/TSV
presentation, and cancellation. Shipped CLI tests check help, completions,
invalid input, and exit/stream behavior. Capability and package inventories
include both background tools.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --locked background
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --test cli --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test session_process --locked
```

The [browser evidence](api-survey.md#authenticated-background-response-limit)
does not establish native CLI/MCP acceptance or sharing. The observed
1,160,568-byte collection exceeded the former 1 MiB cap. A focused live core
check later passed with the revised 2 MiB collection cap.
No live credentials or proprietary text are part of offline checks.

### Monster page and detail checks

The [core tests](../src/beyond-gate-core/src/monster/tests.rs) use invented
records and bearer-only loopback services. They check JSON query keys,
repeated IDs, the CR mapping gap, true/false and omitted booleans, size bounds,
offsets, checked continuation, valid JSON empty results, duplicate names, raw
detail extensions, exact access keys, fixed display links, and count/byte
limits. Locally invalid selectors must produce no exchange or source request.
Detail fixtures also provide credential-free public lookup tables. Checks cover
all supported reference paths, scores and nested extensions, unchanged `raw`,
configured CR fractions, unresolved IDs, nullable/absent fields, malformed
references, complete-table validation, duplicate lookup IDs, and exact 1,000-entry
ceilings. Denied or mismatched detail must not fetch configuration.
Public configuration denial or malformed data must fail without partial detail.
Explicit raw mode must instead skip configuration entirely and return the same
authorized envelope without `resolved`. Checks cover failing configuration,
unchanged raw fields, access/identity/input rejection, and the Markdown path.
Removed inputs fail before auth. Lists preserve reported numeric codes, including
codes 2, 3, and 4, while returning only IDs, names, links, access labels, and codes.
Labels must be `available` for 1/2/3, `stat_block_locked` for 4, and `unknown` otherwise.
Checks preserve numeric codes and keep website labels separate from detail authorization.
Synthetic checks cover mixed and all-locked pages without dropped rows or raw fields.
Selected detail preserves fresh codes 1 and 2. It rejects code 4 and unverified
numeric codes even after a successful list.
Missing or malformed access codes, extra keys, HTTP denial, rejected/expired sessions,
malformed pagination, and incomplete batches fail without partial output. One explicit JSON batch,
including an empty batch, makes one collection request. Failures must not
trigger HTML fallback. Session tests check unchanged book URL guards and
reject a saved identity change before a second JSON read.

The [paired process suite](../src/beyond-gate-mcp/tests/session_process.rs)
compares actual CLI JSON with MCP tool text JSON. It also checks strict schemas,
all filter fields, removed page/size-set/Mythic/Partnered inputs, wrong/null fields, missing records,
shared failures, table/TSV headers, aliases,
padded-table limits, and MCP cancellation. Shipped CLI tests check help,
completions, invalid paging, and exit/stream behavior. Capability and package
inventories include both monster tools. Source-path observations in the paired
CLI and MCP children check at most one monster JSON request and, only for selected
detail, one subsequent public configuration request. Fixture routing rejects
cookies everywhere and bearer headers on public configuration. There is no HTML,
selected-ID discovery, detail fan-out, or automatic continuation.
Monster table headers contain only per-monster fields; JSON and TSV retain pagination.
Paired checks cover CLI `--raw`, the strict optional MCP `raw` boolean, raw-mode
formatting without resolved columns, and unchanged default mapping.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --locked monster
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --test cli --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test session_process --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test session_process --locked -- --monster-contracts
```

Approved [browser probes](api-survey.md#monster-list-and-detail-research)
observed code-1 pages and selected detail, then code-4 listing denial. Both
scopes are consumed. Later approved filter/paging scopes checked server HTML,
the empty marker, and a two-ID collection; those scopes are also closed.
Later [JSON query research](api-survey.md#json-only-monster-query-contract)
traced official client serialization and bounded manual probes. These scopes
are closed. None is native CLI/MCP account acceptance. Full live filter
enforcement, larger batches, owned/shared cases, and complete source-book
coverage remain unverified.
The separate [Bodak diagnostic](api-survey.md#fresh-monster-detail-code-2)
observed fresh detail code 2 for one matching record. It did not check live
CLI/MCP output or lookup mapping. Offline checks use no live credentials or proprietary text.

### Class and subclass metadata checks

The [core catalog tests](../src/beyond-gate-core/src/class_catalog/tests.rs)
use invented definitions and real loopback transports. They check duplicate
names, local substring matching, parent context, source extensions, absence of
raw definition text, ambiguity, empty/missing results, invalid configuration,
malformed/continued envelopes, denial, expiry/rejection, and cancellation.
Threshold checks cover 32/33 global parents, scoped reads with 33 roots,
1,000/1,001 raw records, 1 MiB canonical JSON, and 8 MiB admitted resource bytes.
Padded valid JSON proves byte accounting uses the transport buffer, not
re-serialization. Failed parents stop subsequent requests.

The [CLI/MCP process suite](../src/beyond-gate-mcp/tests/session_process.rs)
checks every reviewed command/tool workflow, matching metadata JSON, schemas,
strict inputs, table/TSV defaults, failure categories, and cancellation.
The actual CLI parser checks help, completions, invalid IDs, forbidden options,
and JSON header rules. The capability inventory includes both new tools while
the manual suite retains its zero live-request budget.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --locked class_catalog
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test session_process --locked
```

These fixtures do not open native storage or contact live accounts.
The five browser scopes for issue #65 are consumed. Native catalog compatibility,
value-level link validation, live global discovery, and real sharing remain
unverified. Another live check needs separate explicit approval.

### Live book source path checks

The [core source tests](../src/beyond-gate-core/src/book/source/tests.rs) use
original HTML and actual loopback metadata/page services. They cover canonical
identity, same-book aliases, nested hierarchy, duplicate roles, raw 1,000/1,001
anchor bounds, legal UTF-8 fragments, unsafe paths, hidden or ambiguous content,
empty sections, text structure, sidebars, stale text/URLs, sharing loss, failed
responses, and in-flight cancellation. Purchase-link cases cover relative and
absolute same-site marketplace paths and the dedicated marketplace host.
Structural-validation cases cover bounded depth and element counts before
heading-visibility checks. HTTP tests cover exact media, encoding,
body, retry, and status rules. Session tests cover account changes across a
request-local scope and another concurrent cache owner.

The [CLI/MCP process suite](../src/beyond-gate-mcp/tests/session_process.rs)
starts actual adapter processes through the production source parser. It compares
outline and section JSON, reconstructs exact normalized Unicode text through
explicit continuations, and checks stale content/URLs, access failures,
preview/malformed responses, strict input, cancellation, TSV, and output streams.
No product flag, endpoint argument, environment override, real credential, or
account snapshot selects these fixtures.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test session_process --locked
```

These are offline behavior checks, not native adapter acceptance. The earlier
three native investigation scopes are consumed. More live requests require a
new exact resource, credential-read scope, total attempt budget, deadlines,
stop conditions, and cleanup. The manual capability suite retains its zero
live-request budget.

### Native book acceptance

The [separately approved native run](api-survey.md#native-book-adapter-acceptance)
completed one CLI `book list`, then one outline and one initial chapter read
through each adapter. Both returned matching 79-entry outlines and matching
3,929 UTF-8 byte chunks for the fixed selected chapter.
No continuation or other chapter was read.

The scope allowed at most 31 HTTP attempts and 16 protected-entry loads within
180 seconds. These are conservative operation bounds, not measured wire counts.
A temporary helper passed synthetic success, malformed-source, denied-response,
and missing-approval guards before its one native run. It captured responses
only in memory and reported safe counts and parity flags. The helper and consumed
guard were removed. The scope made no credential changes or installation.
Another live run needs new explicit approval.

This establishes native parity for that selected source and initial chunk only.
It does not establish live continuation, sharing, general book compatibility,
or a separate entitlement API. The manual capability suite retains its zero
live-request budget.

### Library discovery checks

Core tests use invented public configuration, catalog, and ownership JSON through actual loopback HTTP
and shared synthetic sessions. They cover purchase, account sharing, both,
catalog-only unknown access, source attribution, raw caps, complete counts,
continuation refusal, conflicts, unmatched IDs, sharing loss, no retry or redirect,
and safe failures. Real CLI/MCP child processes compare JSON evidence and errors,
TSV and table formatting, malformed and oversized data, session failures, strict
input rejection, and MCP cancellation. Product commands expose no fixture selector.

Production selection tests reject invalid or duplicate configuration IDs, unknown
categories, missing library-ID joins, malformed visible metadata, and conflicting
hidden records. Every ownership ID must match public configuration. All evidence,
including hidden and ownership-only records, validates before selection.
Raw limits apply before selection. Title tests
preserve valid internal spacing, clean invalid whitespace, and reject blank names,
non-whitespace controls, and unsafe links. Actual adapter process tests verify
normalized output, hidden-source exclusion, and safe configuration/title/evidence
failures. Configured hidden and visible IDs outside the Web catalog create no
books or grants for another ID. Unconfigured IDs still fail `UnmatchedOwnership`
through both real adapters. Invalid ownership types outside the Web catalog
also fail. Invalid public configuration prevents protected-session access.

Run the focused checks with the required Cargo wrapper:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core library:: --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test session_process --locked
```

Live CLI/MCP acceptance needs a separate approved request budget. The two
[metadata probe scopes](#library-metadata-probe) are consumed. They do not
authorize valid production book-list calls. No shared ownership was observed
live; synthetic sharing checks do not establish real-account coverage.

Later approved native acceptance failed catalog validation and skipped MCP.
Two additional catalog diagnostics found missing attribution and rejected the
proposed released-only source rule. All scopes are consumed.
See [native rejection evidence](api-survey.md#native-adapter-rejection-and-catalog-diagnostics).
The ignored core tests `approved_live_catalog_diagnostic` and
`approved_live_released_catalog_contract` require separate acknowledgment strings.
An acknowledgment does not itself grant fresh permission. The second test's
native guard failure is not a passing discovery check. Normal workspace tests
ignore both entries.

The user later approved production category selection and title cleanup after
the [failure-class diagnostic](api-survey.md#approved-metadata-failure-class-diagnostic).
That implementation passes the synthetic discovery and actual adapter process
checks. It does not reuse any earlier live scope. A separately approved fresh
native CLI check passed catalog preparation but failed `UnmatchedOwnership`;
MCP was skipped. See [acceptance evidence](api-survey.md#native-selected-library-acceptance).
That scope is consumed. The manual capability suite was not rerun for this change; its earlier
unrelated `cli.auth.login-blocker` failure is not a successful full-suite result.

The separately approved ownership membership diagnostic then found 44 unique
ownership IDs: 37 matched the Web catalog, two unmatched IDs were hidden, and five
were visible. All seven unmatched IDs existed in public configuration.
The user approved Web-scoped results after the public-client comparison.
Fresh native acceptance for that scope then passed separately from synthetic success.
See [scope evidence](api-survey.md#approved-web-catalog-result-scope).

The [native Web-catalog acceptance](api-survey.md#native-web-catalog-adapter-acceptance)
used one newly approved CLI run and one MCP run. Both returned 169 books, with
matching IDs, titles, source URLs, access summaries, and evidence. The result had
36 purchased and 133 unknown books. No shared access was observed. This does not
replace real-sharing validation or claim full manual-suite coverage.
The one-use scope is consumed; no raw metadata was retained.

The ignored `approved_live_ownership_membership_diagnostic` uses the non-secret
acknowledgment `issue-32-ownership-membership-five-attempts`. Its native scope is
also consumed. The acknowledgment is a guard, not reusable permission.
Normal workspace tests ignore it.

### Shared session lifecycle checks

Portable core tests use isolated in-memory credential entries, actual loopback
exchanges, and controlled clocks. They cover fresh validation, cached reuse,
exact bearer expiry, rejection without retry, invalid formats, storage failures,
concurrent acquisitions, cancellation, deadlines, logout, replacement, and
redacted error chains. A synthetic resource server checks bearer-only headers
and distinct HTTP 401/403 meanings through the bounded HTTP client.

The `session_process` test starts actual CLI and rmcp stdio child processes.
Both use the same compiled invented scenarios and shared core implementation.
It checks equal validation data and diagnostics, exit codes, strict empty tool
input, MCP cancellation, and EOF cleanup. Protocol waits are bounded. The
`session-fixture` development feature has no product argument, environment
selector, or MCP input. It cannot accept a live cookie or service URL.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib auth::session --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-mcp --test session_process --locked
```

No native credential-store entry or real account is accessed. Windows and Linux
production validation and reuse are implemented. macOS production reads fail
before credential or service access.
These checks do not prove live resource access or upstream revocation.
The manual suite discovers `auth_validate` and tests rejected extra fields.
It does not call valid production validation within its zero live request budget.

### Windows runtime completion checks

The actual native host now has
[process refusal tests](../src/beyond-gate-cli/tests/native_host.rs). They check
origin rejection before input, missing consent, invalid key/fields, legacy hello
rejection, oversized framing, and the fixed ten-second stalled-input cap.
All process inputs fail before a product-pipe connection. A valid pairing is
not tested against another user's pending product login.

The core relay tests use actual Noise and mock CLI claims. They check both
declared browsers, final acknowledgement, cancellation forwarding, a late-save
claim after cancellation, and uncertain stalled outcomes. These claims do not
prove service validation or native save.

The establishment tests use actual paired receipts, a local HTTP service, and
in-memory keyring entries. They check real validation/save completion,
rejection, lost/wrong acknowledgements, buffered cancellation before any request,
disconnect, early acknowledgement, cancellation before and during writes,
reservation retention, and the exact five-second save wait. A delayed-worker
regression checks write admission without polling the async timeout. No native credential
entry or live account is used. CLI process tests require redirected login to
fail before runtime, key generation, endpoint work, or account access.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib auth:: --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --test cli --test native_host --locked
```

These checks alone do not prove real browser integration, hosted CI evidence,
or approved live/save behavior.

The manual browser form now has twelve
[offline product-controller tests](../beyond-gate-browser-extension/tests/flow.test.mjs).
The [production recipes](fixtures/windows-login-v1.json) are shared with
[Rust codec checks](../src/beyond-gate-core/tests/windows_login_contract.rs) and
the actual Noise relay tests. The package's public manifest key derives the
expected extension ID. Tests require consent, regular context, exact native
cookie limits, one query, final acknowledgement, safe cancellation, and fixed
phase deadlines. They also check that the manifest icons and login-page artwork
exist. The source directory does not include repository-level artwork and is
not loadable by itself. Use the staging command to create a complete unpacked
extension in `target\browser-extension`:

```powershell
node .\scripts\browser-tests\stage-production-extension.mjs
```

The destination must not exist. The command fails without changing existing
content if it exists. To use a different destination, pass a new directory path
as the command's only argument.

Load that output directory from `chrome://extensions` or `edge://extensions`
with Developer mode enabled. The stage test checks every manifest and page
asset. The Chrome and Edge product flow uses the same staging helper and loads
the production extension with its visual assets and synthetic native messaging.
It does not read a real cookie or account. Existing synthetic-browser tests
remain separate.

```powershell
npm test --prefix .\scripts\browser-tests
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --test windows_login_contract --locked
```

Windows setup tests use private synthetic registry roots and invented files.
They cover preview, cancellation, idempotent install/removal, foreign setup,
malformed manifests, and transactional removal with concurrent changes.
They do not register a product host or open protected credentials.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --lib browser_setup --locked
```

Synthetic UI rendering was checked in a fresh headless Chrome profile at desktop
and narrow widths, in light and dark modes, and with unavailable native access.
The key cleared before connection, failure text omitted the raw API error, and
neither layout had horizontal overflow. The temporary profile and browser were
removed. This check used a mocked native API and no cookie API, registration,
account request, or native credential entry. It is not end-to-end browser login.

#### Windows product-flow process checks

The [product-flow runner](../scripts/browser-tests/product-flow.mjs) loads the
pinned browser package into a fresh regular Chrome or Edge profile. It calls the
actual browser controller through real native messaging. Two Rust processes use
the actual relay, private Windows pipe, Noise pairing, pending authorization,
shared validation/save controller, and final acknowledgement sequence.

The runner replaces the cookie API with the shared invented recipe. It never
calls the real cookie API. It redirects only the native-host name to one unique
synthetic registration. The fixture connects only to a random fixture namespace,
not the product endpoint. The
[feature-gated Rust fixture](../src/beyond-gate-core/src/auth/windows_login_fixture.rs)
rejects other cookie values and uses a local mock service and explicit in-memory
store. The normal CLI and native host have no fixture argument or runtime mode.
Do not register this fixture under the product host name.

```powershell
node .\scripts\browser-tests\product-flow.mjs --browser chrome
node .\scripts\browser-tests\product-flow.mjs --browser edge
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib fixture::non_fixture_cookie --features windows-login-fixture --locked
```

Local Chrome `156.0.8078.74` and Edge `156.0.4314.50` passed synthetic success,
service rejection, cancellation, lost acknowledgement, and unavailable storage.
Cancellation
did not save. A lost acknowledgement reported `save_indeterminate` after a
confirmed in-memory write. Each run removed its owned registration and profile.
Unavailable storage did not write an entry.
The Windows CI browser matrix now runs this fixture separately from the earlier
synthetic receipt-only tests. Hosted results are not yet recorded.

These checks do not prove the production CLI's interactive terminal path, real
account validation, native protected saving, or restart/session use.
Those checks still need a fresh approved scope.

#### Windows native-host setup checks

Six Windows unit checks use unique private registry roots and invented files.
They cover preview/cancellation, both-browser repeat installation, owned removal,
foreign entries in both hives/views and Edge fallback locations, changed files,
wrong registry shape/types, missing binaries, source-tree refusal, and registry
read failure. They do not create a product native-host registration.
The CLI process checks also reject source-tree setup before registry access.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --lib browser_setup --test cli --locked
```

The [Rust fixture checks](../src/beyond-gate-core/tests/browser_handoff_fixture.rs)
read the [shared synthetic data](fixtures/browser-handoff-v1.json). They check
canonical message shapes, proposed bounds, unique case IDs, message references,
and expected error effects.

The [protocol tests](../src/beyond-gate-core/tests/browser_handoff_protocol.rs)
execute the real shared message parsers, frame readers, and frame writers.
They cover selected fixture recipes, exact and excess byte bounds, both prefix
encodings, duplicate and unknown fields, null transaction presence, frame counts,
monotonic deadlines, cancelled writes, and safe error chains.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --test browser_handoff_fixture --test browser_handoff_protocol --locked
```

These checks do not test authenticated process communication, login state
transitions, browser permissions, service validation, or protected writes.
They require no browser, native credentials, or account requests. A pass does
not complete [issue #29](https://github.com/PlagueHO/beyond-gate/issues/29).

### Encrypted pairing checks

The [pairing tests](../src/beyond-gate-core/tests/browser_handoff_pairing.rs)
exercise actual Noise handshakes and encrypted transport with invented 32-byte
keys. The fixed pattern requires PSK possession and uses a versioned application
context. Tests reject unfinished pairing, wrong keys, early handshake payload,
tampering, replay, reordering, and cross-channel messages. They also check exact
plaintext/tag bounds and redacted cryptographic causes.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --test browser_handoff_pairing --locked
```

All thirteen checks passed locally. An owned pending ticket rejects an expired
claim and is consumed by one claim; a compile-fail doctest rejects reuse.
The primitive does not implement user pairing delivery, OS-wide pending-login
control, OS identity, IPC, or adapter ingress.
It does not complete the authenticated handoff requirement.

### Encrypted stream and process checks

The [stream tests](../src/beyond-gate-core/tests/browser_handoff_transport.rs)
check the fixed encrypted envelope, real Noise pairing, independent frame
budgets, expiry, malformed and tampered input, replay, and cancellation.
All sixteen passed locally on Windows.

Build the [synthetic helper](../src/beyond-gate-core/examples/paired-handoff-fixture.rs)
before running the
[separate-process tests](../src/beyond-gate-core/tests/paired_process.rs):

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 build -p beyond-gate-core --example paired-handoff-fixture --example pending-slot-fixture --example browser-handoff-fixture --features browser-fixture --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --test browser_handoff_transport --test browser_handoff_flow --test paired_process --features browser-fixture --locked
```

All three process checks passed locally. They require synthetic receipt without
validation/save, explicit wrong-key rejection, and wrong-transaction rejection.
Authorization now comes from the core controller with a generated public
transaction, not an injected fixture reply. The helper uses compiled
invented keys, IPv4 loopback only, and a ten-second process lifetime. Missing
helper binaries fail feature-enabled process tests; binaries are resolved from
the test executable's target directory, not `PATH`.

The feature is development-only. These checks make no account requests and
use no browser or credential store. The Rust CI matrix defines the explicit
helper build and test selection on all three operating systems. Hosted results
remain unverified. Neither a generic stream nor loopback fixture establishes
OS-isolated product IPC, real pending-login authorization, or product login.

The latest local Windows run also passed workspace formatting, all-targets
Clippy, serial workspace tests, doctests, private-item rustdoc, and the normal
workspace build. Clippy, tests, doctests, and rustdoc included
`beyond-gate-core/browser-fixture`. Live authentication tests stayed ignored.
Three existing offline authentication checks first failed because Windows
accepted sockets inherited nonblocking mode. Resetting the synthetic mock
stream to blocking mode preserved its five-second I/O limits. All nine
offline probe checks and the workspace rerun then passed.

### Generated keys and bound application flow

`PairingKey::generate` uses the system randomness source for exactly 32 bytes
and has no fallback. Two unit checks cover size and redacted key/error output.
`Transaction::generate` creates a separate 128-bit public correlation value.
The tests do not measure entropy or implement user key delivery.

The [flow tests](../src/beyond-gate-core/tests/browser_handoff_flow.rs) use real
paired streams and generated keys. All eleven passed locally. They cover
consent, core-generated authorization, one bound receipt without login success,
wrong correlation, invalid sequencing, forged storage/success claims, expiry,
hello/submission limits, and cancellation. Compile-fail doctests reject a second
key transfer and a second receive on the same controller.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --test browser_handoff_flow --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib randomness_tests --locked
```

The controller requires an already paired connection tied to the correct ticket.
It does not own an OS-wide slot, process unauthenticated connection attempts,
query a browser, validate an account, save material, or send a success result.

### Interactive terminal pairing checks

The [display module](../src/beyond-gate-cli/src/pairing.rs) has six unit checks for
all standard-stream terminal gates, process-local ownership, canonical encoding,
key bounds, readable plain text, safe error causes, and deadlines.
The [process check](../src/beyond-gate-cli/tests/pairing_terminal.rs) requires
the explicitly built synthetic helper and checks nonzero exit, empty stdout,
and the exact refusal diagnostic under redirection.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 build -p beyond-gate-cli --example pairing-terminal-fixture --features pairing-fixture --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --lib --test pairing_terminal --features pairing-fixture --locked
```

All six display checks and the process check passed locally on Windows.
The Rust CI matrix defines the helper build and refusal test on all three
operating systems. Hosted results remain unverified.

The app terminal correctly refused the preview because the native process
streams were not all terminals. A separate owned Windows console completed
the five-second invented-key preview, rendering and explicit close, with exit
code 0. The first native attempt failed because the owned handle lacked read
access for Windows console-mode checks; the corrected handle passed.
No generated pairing key, account input, browser query, or credential-store
operation was used. Linux/macOS rendering and pixel-level visual review remain
unverified. Terminal recordings and OS copies have no erasure guarantee.

### Windows pending-login reservation checks

The [reservation module](../src/beyond-gate-core/src/auth/handoff/slot.rs) has
seven Windows unit checks. They use separate synthetic namespaces, not the
product slot. Actual handle opens must reject read, write, pipe-instance
creation, `READ_CONTROL`, `WRITE_DAC`, `WRITE_OWNER`, and generic read/write
access with Windows error 5. Other checks cover logon SID syntax, separate
namespaces, exclusivity, drop cleanup, foreign-object refusal, and safe errors.

Three Windows checks in the existing
[process suite](../src/beyond-gate-core/tests/paired_process.rs) require a
feature-built helper. They test two competing processes, normal holder exit,
and termination of only the owned holder process. A fresh process must acquire
the released namespace. Fixed metadata never claims validation or save.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib auth::handoff::slot --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 build -p beyond-gate-core --example paired-handoff-fixture --example pending-slot-fixture --example browser-handoff-fixture --features browser-fixture --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --test paired_process --features browser-fixture --locked
```

The reservation has no account, browser, credential-store, or network request.
All seven unit checks and all three new process checks passed locally on Windows.
Its pipe never accepts a client and is not the native-host endpoint.
Non-Windows platforms return an explicit unsupported error and have a unit
check for that behavior. CI builds the reservation helper only on Windows.
Other-user/logon execution and hosted CI results remain unverified.

### Windows single-instance endpoint checks

The [endpoint module](../src/beyond-gate-core/src/auth/handoff/endpoint.rs) has
eight offline Windows checks. They use only isolated synthetic namespaces.
They check denied owner-control opens and actual extra-server creation with a
spare instance slot. They also check real data exchange, missing endpoints,
deadlines, cancellation, bounded drop cleanup, and redacted Debug output.
The reservation suite adds a safe one-instance owned-handle transfer proof.
A compile-fail endpoint example checks the reservation lifetime.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib auth::handoff --locked -- --test-threads=1
pwsh -NoProfile -File .\scripts\cargo.ps1 build -p beyond-gate-core --example paired-handoff-fixture --example pending-slot-fixture --example browser-handoff-fixture --features browser-fixture --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --test paired_process --features browser-fixture --locked -- --test-threads=1
```

All 18 selected handoff unit checks and all nine process checks passed locally.
Three process cases use actual Windows pipes for receipt, wrong-key rejection,
and wrong-transaction rejection. Receipt always reports no validation or save.
No browser, account, product credential store, or network request is used.
Hosted CI and other-logon execution remain unverified.

### Negative-authentication evidence

The [negative-only probe](../src/beyond-gate-core/tests/auth_negative.rs) has nine
offline checks and two ignored live tests. Run the default offline selection:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --test auth_negative --locked
```

All nine offline checks passed. Both live tests remain ignored by default.
It has no real-cookie input or account access. It sends at most two fixed
negative cases, records HTTP statuses only, and never reads response bodies.
An unexpected status or transport failure stops execution without retry.

The [exact scope](browser-handoff.md#exact-negative-authentication-check-scope)
must be approved before using the following command. It is not an ordinary
offline check and must not be added to CI:

```powershell
$env:BEYOND_GATE_NEGATIVE_AUTH_APPROVED = 'absent-and-synthetic-v1'
$checkExitCode = 1
try {
    pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --test auth_negative --locked -- --ignored --exact live_negative_authentication --nocapture
    $checkExitCode = $LASTEXITCODE
} finally {
    Remove-Item Env:\BEYOND_GATE_NEGATIVE_AUTH_APPROVED
}
if ($checkExitCode -ne 0) { throw 'Negative-authentication check stopped or failed.' }
```

Do not enable `live_authentication` as a side effect. Negative status evidence
does not prove that a real session is valid or that storage works.

After exact scope approval, the single absent-cookie request returned HTTP 200.
The live test failed and stopped as designed. It did not send the invented-cookie
request or read any response body. The result does not establish whether the
response is a guest, a challenge, or an authenticated response. Another request
or body inspection needs a new exact scope; do not rerun the failed check.

The user subsequently approved one separate absent-cookie JSON-shape observation.
That one request returned HTTP 200 with `token_present=false` and
`ttl_positive=true`. The observation passed, but authenticated usability remains
unverified. Only those fixed Booleans and the status were reported. No token,
raw body, claims, or account data was printed or saved.
The owned body was bounded at 64 KiB and zeroizing.

The separate test is `live_unauthenticated_response_shape` and its matching
scope flag is `absent-json-shape-v1`. Never substitute the status-only scope
flag, run all ignored tests, or repeat either live scope automatically.

### Scoped validation-field comparison

The developer-only
[probe module](../src/beyond-gate-core/tests/support/auth_validation_evidence.rs)
adds seven offline checks and three ignored live entries to `auth_probe`.
All 16 offline probe checks passed. All four live probe entries remain ignored
by default. The new entries need a distinct exact-scope approval flag and
terminal stdin/stderr before a prompt or request. They are not product
cookie-import APIs.

The user approved at most three direct POST requests to
`https://auth-service.dndbeyond.com/v1/cobalt-token`: absent cookie, invented
invalid cookie, then one real `CobaltSession` through a hidden local terminal.
Each request has a fifteen-second deadline and a 64 KiB response limit.
No retry, redirect, proxy, content read, other host, or store access is allowed.
Denial, throttling, unexpected content, malformed token encoding, or invalid
approved fields stop all subsequent cases. Empty hidden input stops the third
request. The owned console has a four-minute bound, including human input.

Only fixed classifications are reported for approved login/anonymous and expiry
fields. Identifier values, cookies, tokens, unknown fields, and raw responses
never enter reports or files. Owned cookie, response, and decoded payload buffers
are zeroizing. Transport and parser internals have no complete memory-erasure
guarantee. The test decodes JWT payloads only for field evidence; it does not
verify signatures or declare service validation. Every report explicitly states
`account_validated=false` and `saved=false`.

The first run stopped after one absent-cookie HTTP 200 JSON response without
a token. The probe incorrectly required a token from that negative case.
This was a probe error: the earlier recorded negative shape also had no token.
Missing or null tokens are now negative observations, never usable real login.
The remaining entry skips the already spent absent-cookie request and permits
only the two unspent cases. Do not run both entries as fresh full scopes or
repeat the absent-cookie case.

The invented-cookie request returned HTTP 401. The probe stopped on that denial,
as required by the scope, before asking for a real cookie. Exactly two requests
were spent across both runs. Neither negative request will be repeated.

The user then approved one separate real-cookie POST with the same bounds,
restricted fields, and stop conditions. Its distinct scope flag is
`one-real-cookie-fields-v1` and its entry is `live_positive_validation_evidence`.
It has no negative requests. Its owned console timed out after four minutes
without recording a positive result. The child was terminated by its specific
owned process ID. No real-case HTTP status or field evidence was recorded.
The report cannot establish whether hidden input completed or a real request
started. Do not repeat that scope automatically. Later runs report fixed input
and request-attempt phases to distinguish waiting from an in-flight request.
Forced process termination does not run Rust destructors and has no complete
memory-erasure guarantee.

This evidence cannot close PROFILE-1 or CORE-1 without an accepted validation
rule and persistent-material contract. Product login remains unsupported.

The user reported that the first real-cookie prompt was visible but no cookie
was entered. The user then requested reopening the unused request.
The next run recorded hidden input received and exactly one request attempt.
It returned HTTP 401 and stopped without retry, redirect, response-body
inspection, validation, or save. Neither negative case was repeated.
The response does not establish whether the input was stale, incorrectly copied,
or unsuitable for the proposed exchange. Do not label this as verified expiry.
Further live work needs human recovery or accepted exchange evidence and a new
exact scope; do not retry the rejected credential automatically.

The user identified that rejected value as older or saved material.
After human browser sign-in, a new separately approved current-cookie request
returned HTTP 200 with a nonempty token, positive numeric nameidentifier, and
future JWT expiry. The positive TTL observation was also present.
Exactly four requests were used in this comparison sequence. No retry, content
read, product validation, or protected save occurred. Identifier and expiry
values were not retained. All reports still state `account_validated=false`
and `saved=false`. The temporary console launcher was removed.
The user then accepted the
[strict Windows service rule](browser-handoff.md#accepted-windows-service-rule).
All live scopes are consumed; new live or native-store checks need fresh approval.

### Windows shared establishment checks

The shared [core operation](../src/beyond-gate-core/src/auth/establishment.rs)
uses one bounded service exchange and one protected save. Its private local
service and in-memory keyring seams are not configurable product inputs.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib auth::establishment --locked -- --test-threads=1
```

Nine offline tests cover exact persistent bounds and versions, positive versus
missing/zero/malformed/expired claims, real HTTP request headers, rejection,
redirects, throttling, invalid content, and declared or streamed oversized
responses. They also cover safe setup/write failures, cancellation, timeout,
and caller drop before and during a real blocking synthetic `set_secret` call.
The worker retains the pending reservation until it exits. Pre-write stop
preserves the old entry; an unconfirmed started write is `save_indeterminate`.
Cancellation handles do not retain a completed reservation.

The tests use real isolated Windows reservation objects, but no native
credential store or live account. Windows `auth login` now starts pairing;
browser setup remains incomplete. These are core lifecycle checks, not Chrome/Edge product login
or hosted CI evidence. macOS and Linux establishment are deferred.

## Isolated browser feasibility

The development-only [browser runner](../scripts/browser-tests/run.mjs) uses
regular installed Chrome and Edge on Windows. It loads the
[synthetic extension](../scripts/browser-tests/extension/manifest.json) through
`Extensions.loadUnpacked` over a DevTools pipe. See the official
[Puppeteer extension guide](https://pptr.dev/guides/chrome-extensions) and
[Chrome testing guide](https://developer.chrome.com/docs/extensions/how-to/test/end-to-end-testing).
It does not use the removed unpacked-extension command-line loading method.

Use Node.js 24 or later and PowerShell 7. The lockfile pins `puppeteer-core`
25.16.0. No browser is downloaded. Dependencies use the machine's default npm
registry. Node.js is development tooling, not a product runtime.

```powershell
npm ci --prefix .\scripts\browser-tests --ignore-scripts --no-audit --no-fund
npm test --prefix .\scripts\browser-tests
npm run feasibility --prefix .\scripts\browser-tests -- --browser chrome
npm run feasibility --prefix .\scripts\browser-tests -- --browser edge
```

The runner builds the [Rust fixture host](../src/beyond-gate-core/examples/browser-handoff-fixture.rs)
through `scripts\cargo.ps1`, with Visual Studio 2022 Build Tools on Windows:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 build -p beyond-gate-core --example browser-handoff-fixture --features browser-fixture --locked --quiet
```

The example requires `browser-fixture`. Normal product builds do not enable it.
Its pending reply comes from the shared fixture, not an authenticated CLI.
Its final reply is `unsupported_contract`, never a validated or saved result.
Neither the runner nor the host opens a credential store.

Each run owns a fresh directory under `target\browser-feasibility`, a fresh
browser profile, and a unique native-host key under that browser's HKCU
`NativeMessagingHosts` namespace. It does not replace existing keys or edit
client settings. The manifest permits only the actual test extension origin,
except in the deliberate wrong-origin rejection case.

Only `BeyondGateSyntheticSession` at `login.beyond-gate.invalid` is read.
These attributes are invented. The test permission grants cookie capability
for that fake host; code further restricts the name and exact metadata.
An explicit test consent action and a valid synthetic pending reply must precede
the handoff query. The separate cookie-API setup check seeds and reads only that
invented cookie; it is not a product consent flow or popup test.
A local proxy rejects HTTP and CONNECT traffic and never forwards requests.
The test does not navigate to an account site or use a personal profile.

### Local evidence and limits

Local checks passed on Windows kernel 10.0.26100 with Node.js 26.12.1 and
`puppeteer-core` 25.16.0.
Both browsers were regular installed builds, not bundled Chromium or Chrome for
Testing. Each browser passed these five native cases: missing registration,
wrong allowed origin, no consent, no pending login, and native receipt.
The host report confirmed hello and submit receipt. The two started hosts in
each browser exited without forced termination. The owned keys, profiles, and
proxy were removed or closed. All 14 extension unit tests passed.

| Browser | Actual version | Extension loading | Cookie API | Native cases | Cleanup |
|---------|----------------|-------------------|------------|--------------|---------|
| Chrome | 156.0.8078.74 | DevTools pipe | Passed | Passed | Passed |
| Edge | 156.0.4314.50 | DevTools pipe | Passed | Passed | Passed |

The runner also reports the actual Windows kernel, Node.js, and browser versions.
The [CI workflow](../.github/workflows/ci.yml) defines a separate Windows job for
each browser. It pins Node.js 26.12.1 and
[`actions/setup-node` v7.1.0](https://github.com/actions/setup-node/releases/tag/v7.1.0).
It retains all existing Rust OS jobs and uses no account secret or uploaded
transcript. Missing required infrastructure fails the job. These new Actions
jobs have passed on earlier revisions. A later repeated Chrome startup failure
is tracked in [#55](https://github.com/PlagueHO/beyond-gate/issues/55).
Local passes do not prove that a hosted failure is fixed.

### Safe startup diagnostics

Both browser runners emit a `starting` JSON record on stderr before the launch attempt.
It reports the installed executable's version without starting another browser,
plus the browser flavor, OS, Node.js, and pinned driver versions. This record
does not indicate a successful launch or a passed test.

A launch failure adds a bounded `launch` object to the failed JSON record.
It includes the launch stage, elapsed milliseconds, a fixed cause category,
and whether the driver observed process start or exit. Known protocol errors
can include an allowed startup method name. At most eight allowed startup
method names and a received-message count identify pipe progress without
recording protocol payloads. A process exit code is included only when the
driver's launch error provides it. Unclassified errors remain failed results.
Observed late replies and process exit add separate inspection fields.
These fields are absent when no such event was observed.
They do not replace the original failure snapshot or clear its failure.
An explicit flag records whether the driver had requested browser close when
the launch error was caught. A later stack can reflect that shutdown request.

The runner does not print raw errors, stacks, arbitrary cause chains, browser
output, full executable or profile paths, command lines, or environment data.
It does not enable Puppeteer's `dumpio` option. Chrome logging goes to an owned
`startup.log` inside the test directory. On launch failure, the runner reads
at most 16 KiB and reports only allowed source filenames and fixed error
categories. Raw log contents are never printed or uploaded. Cleanup removes
the log with the owned directory. Missing and unreadable logs are explicit.
The runner also bounds captured startup stderr to 16 KiB and returns only the
same safe categories. A failed launch can report fixed process counters,
known child-process types, Chrome module presence, and owned profile milestones.
At most five ordered thread-state/wait-reason tuples distinguish individual
waits without exposing thread IDs. These enumeration indices do not prove
debugger-thread identity.
During observation only, the collector can read public CodeView build IDs
from an already loaded browser executable or ELF module. These IDs select
public symbols, not accounts or profiles. At most two fixed module labels
and hexadecimal build IDs leave the collector. PDB paths, image bytes, and
process-memory values do not. This does not read browser files before launch.
These IDs describe backing files. A debugger must still verify that its
symbols match the loaded module before a function can be identified precisely.
In manual `startup-stacks` mode, each runner also reports these IDs on stderr
after all its browser cases succeed, before cleanup. This separate record
does not require another startup failure or run a stack probe. An unavailable
inspection is explicit. Default runs do not request this post-case inspection.
Fixed pipe byte counters, buffer lengths, and end/close flags distinguish
transport progress without reading or retaining a protocol payload.
The observer waits for Node.js's `spawn` event before checking the exact executable
and owned profile. It releases all observation listeners after each launch.
Process inspection has a separate five-second diagnostic limit;
it does not extend a browser or protocol deadline. No raw process paths,
command lines, module lists, or stderr leave the collector.
An offline Windows test checks this collector against an owned synthetic
Node.js process and invented profile markers. It checks actual process access
on the hosted runner without starting another browser or reading account data.

Cleanup still attempts every owned resource. If both an operation and cleanup fail, the operation remains
the primary error and `cleanup_failures` reports fixed resource labels.
Cleanup failure alone also fails the test.
Directory removal uses bounded filesystem retries for transient errors such as
Windows file locks. Cleanup diagnostics include only fixed resource labels and
allowlisted error codes, never paths or raw error messages.
After collecting failed-launch evidence, the runner aborts the owned browser
through Puppeteer's launch signal and waits for process exit before directory
cleanup. A five-second exit-wait limit reports a cleanup failure, not success.
The driver can return a launch error while its asynchronous browser close is
still pending. Removing the profile at that point can fail while files are open.
A controlled offline test also runs the real driver against an owned synthetic
process that never replies to its pipe. The original protocol timeout must
remain a failure. The process must exit before its directory is removed.

The shared launcher keeps the fifteen-second browser launch timeout. Both real
browser flows allow up to 35 seconds for initial DevTools protocol setup after
a cold start. This is a bounded response deadline, not a retry. The runner does
not skip a browser, change browser flavor, or change any native-messaging or
product-flow assertion.
CI requires three separate feasibility runs with fresh profiles. These are
mandatory cold-launch cases, not success-on-retry behavior. Any failed run
fails the step even if a later run passes. Each run must complete its cleanup.

For startup investigation, a manual CI run can select `startup-sampling`.
This starts three separate Windows runners per browser. Normal push and PR
checks still use one runner per browser and retain their existing check names.
Each extra runner retains every required test and deadline. This mode increases
hosted-runner use; it does not convert an earlier failure into a pass.
A manual run can also select `startup-stacks` to prepare Microsoft's debugger
on the disposable runners. This option is separate from fresh-runner sampling.
The [pinned SDK installer](https://learn.microsoft.com/windows/apps/windows-sdk/downloads)
is checked against its SHA-256 checksum and Microsoft signature. Setup selects
only Debugging Tools for Windows. It refuses to run on a normal local machine.
Setup also uses [SymChk](https://learn.microsoft.com/windows-hardware/drivers/debugger/using-symchk)
to prepare matching `ntdll.dll` symbols from the
[Microsoft public symbol server](https://learn.microsoft.com/windows-hardware/drivers/debugger/microsoft-public-symbols).
This separate preparation has a thirty-second limit and retains only verified
public Windows symbols. It does not read or preload Chrome files.
If preparation fails, the failed setup verdict stays. A later probe reports
missing or ambiguous symbols and can still collect export-only hints.
It does not select an arbitrary PDB, download symbols during capture, or
report that missing symbols loaded.

On Chrome runners, this manual preparation also downloads two pinned public
PDBs from the [official Chrome symbol server](https://www.chromium.org/developers/how-tos/debugging-on-windows/#symbol-server).
Their public build IDs were observed after Chrome `156.0.8078.80` completed
its required cases. Each download has a thirty-second limit and a 128 MiB
size limit. SHA-256 checks verify the pinned bytes. This network-only step
does not read installed browser files or run Chrome. Other browser builds
can have different IDs. CDB must honor CodeView records and cannot use
mismatched-PDB overrides. Its normal export fallback remains available for
modules without PDBs. The stricter global `SYMOPT_EXACT_SYMBOLS` option is
disabled because it also removes useful Windows export hints.
See [symbol options](https://learn.microsoft.com/windows-hardware/drivers/debugger/symbol-options)
and [module reload matching](https://learn.microsoft.com/windows-hardware/drivers/debuggercmds/-reload--reload-module-).
Separate flags report actual PDB-loaded module rows, not just prepared files.
Missing or unmatched symbols are not a cause finding.
Fixed C++ hints cover early DLL initialization and file preread. Unknown C++
functions keep their frame position but leave only an `other` hint.

An optional [noninvasive stack probe](https://learn.microsoft.com/windows-hardware/drivers/debugger/noninvasive-debugging--user-mode-)
checks the exact executable and owned profile argument. It holds the process
handle open to prevent PID reuse. It reads at most 32 frames from debugger
thread zero and eight frames from each of the next four threads, then detaches.
The after-failure probe temporarily suspends the already failed target.
Process counters are collected first so this suspension cannot change them.
Network symbol lookup and debugger shell commands are disabled. The probe
does not create memory dumps, inspect values, or write raw debugger output.
Its fixed buffers hold at most 16 KiB of output and 4 KiB of stderr.
Both pipes continue to drain after these storage limits. Excess bytes are
discarded so they cannot block debugger exit. Quiet mode reduces startup noise.
Only allowed module names and fixed function hints leave the collector.
Ordered frame hints preserve the call sequence. Windows loader hints use the
prepared local symbols. The probe reports whether those symbols loaded.
Export hints can be the nearest export, not the exact waiting function.
They do not establish a cause without other evidence.
The debugger has a three-second limit. Its wrapper has an eight-second limit.
Neither limit changes a browser or protocol deadline. Probe failure remains
explicit and does not clear the launch failure. Browser abort and cleanup
still follow the probe. An owned synthetic Node.js process checks the actual
probe on the hosted runners and must respond after debugger detach.
In this explicit investigation mode, a failed probe check does not skip the
remaining browser checks. The job still fails. Default checks keep their
normal step conditions.
Fixed Boolean fields identify debugger gallery, engine, symbol-path, and
stack-marker progress, known attach failures, and target exit during the probe.
No raw debugger output leaves the collector. A nonzero debugger exit retains
these fixed progress fields and its exit code.

In `startup-stacks` mode only, a launch that still has no protocol replies
after ten seconds starts one early observation. The early probe uses
[CDB's `-pvr` option](https://learn.microsoft.com/windows-hardware/drivers/debugger/cdb-command-line-options)
to leave the target running. The fifteen-second launch timeout and each
protocol timeout remain unchanged. The timer is canceled when launch ends.
An observed reply prevents this early capture. This trigger is not a sleep,
retry, browser prewarm, or startup workaround. Diagnostic work can affect
timing, and running-thread stacks are less reliable than suspended stacks.

The early record identifies its pending-launch phase and its actual start
and completion times. It must not be treated as an atomic snapshot or assumed
to have completed before shutdown. On launch failure, this observation is
joined and reported instead of starting another stack probe. The original
failure count and protocol-method snapshot stay separate. If launch succeeds,
the observation is a separate stderr record, not another passed test.
Both launch outcomes join any pending collector before removing listeners or
allowing profile cleanup. Unexpected inspection errors keep a typed cause
and report only its safe category; they do not replace the original launch
failure. Separate owned-process tests check both debugger modes.

```powershell
gh workflow run ci.yml --ref <branch> -f startup-sampling=true -f startup-stacks=true
```

The [first diagnostic hosted run](https://github.com/PlagueHO/beyond-gate/actions/runs/41420080293)
passed both browsers' feasibility and product-flow checks at `001a59e`.
It reported regular Chrome `156.0.8078.48` with Puppeteer `25.16.0`.
The original startup failure did not recur. This pass does not establish a
startup fix or a root cause. The earlier failed jobs do not contain the missing
launch evidence.

The [next diagnostic run](https://github.com/PlagueHO/beyond-gate/actions/runs/41421876546/job/125199095766)
reproduced the launch failure with regular Chrome `156.0.8078.80` on image
`20261030.294`. `Target.setDiscoverTargets` timed out after 15,375 milliseconds
with no protocol messages received. The process started but had not reported
exit when the error was captured. Edge passed. This identifies the failed
startup boundary, not the reason Chrome did not answer.

The [repeated hosted run](https://github.com/PlagueHO/beyond-gate/actions/runs/41425928582/job/125218197284)
failed its first two mandatory launches with the same silent protocol boundary
and no startup log. Its third launch passed all five native cases, but the
step correctly remained failed. A local initialized Chrome created its owned
startup log, and twelve separate local cold launches passed. This narrows the
hosted investigation to early startup without establishing its cause.

The [next instrumented run](https://github.com/PlagueHO/beyond-gate/actions/runs/41436385092/job/125247052790)
passed Chrome but exposed this cleanup race in Edge. The first Edge launch
had zero protocol replies, an active process with renderer and GPU children,
and a failed directory cleanup. Its later cases passed but did not clear the
failure. The driver's `profile-in-use` category does not prove that a foreign
browser used the unique profile. The startup cause remains unknown.

Cleanup closes the native port, verifies an owned host's executable path and
start time before stopping its specific PID if necessary, removes only its
marked native-host key, closes the browser and proxy, and verifies the test
directory's parent before removal. Cleanup failures produce a failed result
with fixed diagnostics, not raw profile paths or peer messages.
A forced runner termination can prevent cleanup. Inspect the exact owned
directory and key before removal; never delete a browser namespace or temporary
root. The runner does not clean up the user's earlier session-only prototype.

This is transport feasibility only. It does not authenticate application peers,
connect to `auth login`, execute all 63 state recipes, prove production cookie
attributes, implement a user popup, validate an account, or save a session.
Linux and macOS browser/native registration remain untested.

### Windows cookie-profile admission checks

The selected
[Windows contract](browser-handoff.md#selected-windows-cookie-contract) has three
parser checks beside the message module and three additional paired-flow checks.
All six passed locally on Windows with invented cookie bytes. The complete
default and feature-enabled workspace tests also passed.

Parser checks cover both protocols, exact admission at 2,552 bytes, rejection
at 2,553 bytes, invalid cookie syntax, exact profile names, and unchanged synthetic
prefix checks. Paired tests reject changing the profile before authorization or
after binding, including a submit with the correct transaction. Receipt transfer
accepts only the production profile and emits no saved-login result. No browser,
real account, live request, or native credential entry is used.

One additional native-process check rejects production profiles at both fixture
ingress points and preserves successful synthetic receipt with
`unsupported_contract`, never saved success. All ten native-process checks
passed. The test copies only known synthetic setup and the feature-built binary
into a newly owned build directory; cleanup removes only those fixed files.

The guarded non-Windows test requires `unsupported_profile`. Local Windows
checks cannot execute that platform branch; later hosted Linux/macOS Rust jobs
passed. The user-reported Edge metadata remains separate from these offline
tests. Diagnostic removal was confirmed during the approved product check below.

## Run locally without credentials

Use PowerShell 7.4 or later. Start at the repository root.

```powershell
pwsh -NoProfile -File .\scripts\install-test-tools.ps1
pwsh -NoProfile -File .\scripts\test-e2e-harness.ps1
pwsh -NoProfile -File .\scripts\start-live-e2e.ps1 -Selection contracts
pwsh -NoProfile -File .\scripts\start-live-e2e.ps1 -Selection full
```

The first command can pass without credentials. The second must currently fail
with explicit blocked live cases. Neither command requests a cookie, exchanges
a token, opens the native credential store, or reads real client settings.
Build failure stops execution.

The launcher uses `scripts\cargo.ps1` for every Cargo invocation. On Windows,
it selects Visual Studio 2022 Build Tools in the same process as Cargo.
Executables built with `e2e-isolation` go into `target\manual-e2e`, not the normal
binary directory. PowerShell remains development tooling, not a product runtime.

To run already built binaries and save only safe case results:

```powershell
pwsh -NoProfile -File .\scripts\test-e2e.ps1 `
    -BinaryDirectory .\target\manual-e2e\debug -Selection contracts `
    -ReportPath .\target\capability-summary.json
```

Raw stdout and stderr stay in bounded memory. Reports contain fixed case names,
classifications, and a zero live request budget. They do not contain child
arguments, exception details, credentials, account names, resource identifiers,
private URLs, response bodies, or book text. No raw transcript is uploaded.

## Shared input for approved live suites

Get separate explicit approval for each live suite's hosts, operations, request
budget, stop conditions, and cleanup. Input reuse does not authorize another scope.
Do not run live suites during offline validation.

Before an approved live session, open an unrecorded interactive PowerShell 7 terminal.
Use PowerShell 7.4 or later for the Pester suites.
Ask once for `CobaltSession` with masked input in that terminal.
Assign the value directly to the process environment.
Run each separately approved suite in the same terminal with `-UseEnvironment`.
Reuse the value only for that session.

This example runs only the separately approved five-attempt API scope:

```powershell
try {
    $env:BEYOND_GATE_COBALT_SESSION = Read-Host -Prompt 'CobaltSession' -MaskInput
    & .\scripts\test-live-api.ps1 -ApproveLive -UseEnvironment
    if ($LASTEXITCODE -ne 0) { throw 'Approved live API suite failed.' }
}
finally {
    if (Test-Path Env:\BEYOND_GATE_COBALT_SESSION) {
        Remove-Item Env:\BEYOND_GATE_COBALT_SESSION
    }
}
```

Keep the `finally` cleanup for success, failure, and cancellation.
Do not print or save the value or put it in commands, chat, logs, or reports.
Do not set it in user-wide or machine-wide environment storage.
Offline Pester checks must not request or use a real session value.
The separate ignored authentication probe does not support this environment input.

## Live public and authenticated API integration

This separate opt-in Pester suite sends real D&D Beyond requests through the
production Rust `discover_library` operation. It is not a synthetic integration
test. One test checks the complete public/private sequence and metadata joins.
It does not test CLI or MCP adapter output, book text, characters, or campaigns.
The existing capability inventory and ordinary CI still have a zero live budget.
Despite its name, `start-live-e2e.ps1` does not run this live API suite.

### Fixed scope and limits

Review this scope before you authorize a run:

| Operation | Exact target | Maximum attempts |
|---|---|---|
| Public configuration GET | `https://www.dndbeyond.com/api/config/json` | 1 |
| Session exchange POST | `https://auth-service.dndbeyond.com/v1/cobalt-token` | 2 |
| Authenticated Web-catalog GET | `https://api.dndbeyond.com/library/sources?platform=Web` | 1 |
| Authenticated ownership GET | `https://api.dndbeyond.com/library/sources/me` | 1 |

The total limit is five HTTP attempts. A normal run uses four attempts because
both protected GETs share one bearer. Production session handling can exchange
again if the bearer expires before the second GET. Each protected GET permits
at most one exchange. A failed exchange or resource read stops the sequence.
There are no retries, redirects, proxies, automatic pagination, or browser
operations. Do not repeat a failed run to bypass denial or bot protection.

The production reader has a 30-second operation deadline. Each request uses a
five-second connection limit and a 15-second request limit. GET responses are
limited to 1 MiB each. The exchange response is limited to 64 KiB.
Public configuration and catalog collections are limited to 1,000 records.
Ownership is limited to 100 records and 1,000 observations. All raw ownership
must name validated public sources. Only visible Web-catalog sources produce
books. Empty output, invalid data, conflicts, or incomplete collections fail.
These are local safety and contract limits, not upstream API guarantees.

### Run with a supplied session

Use PowerShell 7.4 or later on Windows or Linux. Run from the repository root.
Install Pester once, then run the live command in an interactive terminal:

```powershell
pwsh -NoProfile -File .\scripts\install-test-tools.ps1
pwsh -NoProfile -File .\scripts\test-live-api.ps1 -ApproveLive `
    -ReportPath .\target\live-api-summary.json
```

`-ApproveLive` authorizes only the targets and limits above for that invocation.
The command builds the ignored Rust integration test before it requests a
`CobaltSession` through hidden input. Cargo uses `scripts\cargo.ps1`, including
Visual Studio 2022 Build Tools on Windows. Build tools never receive the supplied
credential. Missing approval fails before any build, input, or HTTP activity.
The ignored test also requires its own exact non-secret scope acknowledgment.
Ordinary `cargo test` does not execute it.

If you already supplied the token through the product's process environment,
select that input explicitly:

```powershell
pwsh -NoProfile -File .\scripts\test-live-api.ps1 -ApproveLive -UseEnvironment
```

This reads `BEYOND_GATE_COBALT_SESSION`. It does not fall back to saved input or
prompt input. Do not put a real token in a shell command, chat, configuration,
fixture, or report. Remove your environment variable after the run.

The launcher passes the selected value only to the one test process. It removes
credential references after success or failure and stops its child after a
timeout. Process input never opens, writes, or deletes native credential storage.
The launcher does not change a user-owned environment variable. Temporary
managed strings remain subject to runtime memory cleanup; this is not a claim
that every memory copy can be erased.

Exit 0 means the complete production API contract passed. Any missing input,
rejected session, denial, timeout, malformed response, contract failure, build
failure, or test failure returns a nonzero exit code. Pester-style output contains
only counts and fixed failure labels. Optional JSON reports contain the fixed scope and
maximum budget, not an observed attempt count or raw Pester records. Credentials,
bearers, account identifiers, ownership details, book metadata, response bodies,
and raw child diagnostics are not printed or saved.

### Offline validation and live acceptance

Run `scripts\test-e2e-harness.ps1` for synthetic launcher and report guards.
Run the ignored test file's ordinary tests without enabling the live case:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core `
    --test live_api --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core `
    --lib library::discovery::tests --locked
```

The library tests use local HTTP servers to check request counts, cookie-free
public requests, authenticated reads, malformed responses, byte limits, denied
access, cancellation, and stops without retries or redirects.
No live run or real credential access was performed when this suite was added.
A later user-run invocation reported successful library integration. This
acceptance covers only the library scope, not other entities or adapter output.

## Live selected entity integration

`scripts\test-live-entities.ps1` checks all 12 implemented entity families through
their production Rust readers. A full run contains 24 cases: one list and one
explicitly selected detail per family. It does not discover all upstream entity
types, scan every page, or test CLI/MCP output. Some production readers use
checked website HTML rather than a JSON API. Both kinds send real requests.
Ordinary CI and the capability inventory remain offline.

### Select records locally

Copy the example to the ignored `target` directory. Replace its placeholders
with locally selected identifiers. Do not commit account selections or tokens.

```powershell
New-Item -ItemType Directory -Path .\target -Force | Out-Null
Copy-Item .\scripts\e2e\live-entities.example.json .\target\live-entities.json
```

The full scope requires every family. A focused `-Entity` run requires only
that family's entry; you can remove the other entries from its selection file.
Unknown fields, duplicate selectors, invalid IDs, invalid query fields, explicit
null context, and files larger than 16 KiB fail before hidden input or requests.
Unselected entries do not add operations. Selection data cannot supply URLs.

Use the book ID and class/subclass IDs from their existing metadata. Character,
campaign, monster, background, feat, and species IDs are canonical positive
numbers. A spell ID is its full numeric website slug, such as the synthetic
`1-example-spell`. Subclasses require the explicit `parent_id`; the runner does
not scan other parents. Equipment and magic items use a numeric website ID or
complete website slug and an explicit one-based listing `page`. Get the slug
from the corresponding CLI list JSON. A numeric equipment ID must appear on
the selected listing page because the list replaces the local ID-to-slug index.
The item checks use the same website readers as CLI and MCP.

Monster, background, feat, and spell `query` objects use their existing production
query schemas. Monster lists use `skip` and `take`; spell lists use `page`.
The default monster batch is `skip: 0, take: 10`; the default spell page is 1.
The selected detail need not appear in that list, except for numeric equipment
IDs. No continuation is followed automatically.

### Approved requests and limits

Review the [production contracts](api-catalog.md) before running the suite.
The fixed destinations are:

| Families | Production routes |
|---|---|
| Session exchange | `auth-service.dndbeyond.com/v1/cobalt-token` |
| Public configuration | `www.dndbeyond.com/api/config/json` |
| Book | `api.dndbeyond.com/library/sources?platform=Web`, `/library/sources/me`, and the checked canonical book page |
| Character | `character-service.dndbeyond.com/character/v5/characters/list?userId={accountId}` and `/character/v5/character/{id}?includeCustomItems=true` |
| Campaign | `www.dndbeyond.com/api/campaign/stt/user-campaigns` and `/api/campaign/stt/active-short-characters/{id}` |
| Class/subclass | `character-service.dndbeyond.com/character/v5/game-data/classes?sharingSetting=2` and `/character/v5/game-data/subclasses?sharingSetting=2&baseClassId={parent}` |
| Monster | `monster-service.dndbeyond.com/v1/Monster` with the selected JSON query, `/v1/Monster/{id}`, and public configuration for resolved detail |
| Background/feat | `www.dndbeyond.com/backgrounds`, `/feats`, and the corresponding `character-service.dndbeyond.com/character/v5/game-data/backgrounds` or `/feats` collection with `sharingSetting=2` |
| Species | `www.dndbeyond.com/species` and `character-service.dndbeyond.com/character/v5/game-data/races` |
| Spell | `www.dndbeyond.com/spells` with the selected website query and `/spells/{slug}` |
| Equipment/magic item | `www.dndbeyond.com/equipment` and `/magic-items` listings and their selected detail pages; numeric magic-item lookup also uses its tooltip and one name-filtered listing |

The reviewed worst-case attempt budgets include public reads and possible
session exchanges. Shared session reuse can reduce actual attempts.

| Family | List | Detail | Combined |
|---|---:|---:|---:|
| Book | 5 | 6 | 11 |
| Character | 3 | 2 | 5 |
| Campaign | 2 | 4 | 6 |
| Class | 3 | 3 | 6 |
| Subclass, selected parent | 5 | 5 | 10 |
| Monster | 3 | 3 | 6 |
| Background | 2 | 3 | 5 |
| Feat | 2 | 3 | 5 |
| Species | 2 | 2 | 4 |
| Spell | 2 | 2 | 4 |
| Equipment | 3 | 3 | 6 |
| Magic item | 2 | 4 | 6 |
| **Total** | | | **74** |

Book detail means outline only, not section text. Class/subclass detail remains
metadata-only. Campaign detail includes its selected active roster.
Collection-backed detail readers can download one bounded collection before
selecting the record. Background and species collections have a 2 MiB input cap.
Other response limits, result limits, row limits, access, and URL checks remain unchanged.
Equipment listing replaces the local public ID-to-slug hint index.

The sequence stops at the first error, denial, rate limit, timeout, or unsupported
contract. Later cases are blocked, never passed. There are no automatic retries,
redirects, proxies, browser operations, or pagination. The sequence deadline is
600 seconds; the child timeout is 610 seconds with a 620-second outer deadline.
Captured child output is limited to 16 KiB. Production request limits remain
five seconds for connection and 15 seconds per request; exchanges are capped at
64 KiB, ordinary responses at 1 MiB, and the two selected collection responses
at 2 MiB.

### Run the selected scope

Use PowerShell 7.4 or later on Windows or Linux:

```powershell
pwsh -NoProfile -File .\scripts\install-test-tools.ps1
pwsh -NoProfile -File .\scripts\test-live-entities.ps1 `
    -SelectionFile .\target\live-entities.json -ApproveLive `
    -ReportPath .\target\live-entities-summary.json
```

For one family, use `-Entity`, for example:

```powershell
pwsh -NoProfile -File .\scripts\test-live-entities.ps1 `
    -SelectionFile .\target\live-entities.json -Entity spell -ApproveLive
```

`-ApproveLive` authorizes only that invocation's selected scope and limits.
It does not authorize other runs, native storage, content extraction, or access
control bypass. Missing approval fails before selection access or builds.
The launcher builds the ignored test, then validates selections through a
separate non-network preflight before it requests hidden `CobaltSession` input.
All selected Pester cases share one live Rust process, not one process per case.

Use `-UseEnvironment` only to select `BEYOND_GATE_COBALT_SESSION` explicitly.
Input has no saved-credential fallback. The process-only input, cleanup, and
managed-memory limits are the same as the library suite above. Remove your own
environment variable after the run. Never put a token in the selection file.

Exit 0 requires every selected case to pass. A focused success does not claim
full entity coverage. Reports contain only fixed case IDs, status, safe reasons,
scope, and the maximum attempt budget, not measured counts or raw results.
They do not contain selected IDs, account data, metadata, credentials, or text.

### Entity offline checks and acceptance

```powershell
pwsh -NoProfile -File .\scripts\test-e2e-harness.ps1
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core `
    --test live_entities --locked
```

Ordinary Rust tests leave the live and selection-preflight cases ignored.
Synthetic tests check strict selection input, exact limits, failure stops,
timeouts, protocol validation, one-process execution, input order, and cleanup.
One approved full run stopped at the background detail response limit after
13 cases passed. Separate approved runs checked the remaining families. Across
these runs, 20 distinct cases passed. Background and species details exceeded
the response limit, feat detail returned an invalid response, and magic-item
detail rejected a redirect. That run did not pass full live entity coverage. A later
focused run passed background list and detail with the revised collection
limit. Feat list passed, but feat detail failed with `read_failed`; the run
stopped before species. A later focused run passed feat list and detail and
species list, but species detail failed with `read_failed`. A redacted diagnostic found ten
repeated ID groups with different type IDs; the selected ID was among them.
The reader now permits distinct positive types on other records but rejects an
ambiguous selection. A subsequent focused live core check passed species list
and detail with a different unique ID. A different magic-item detail check
failed with `authenticated_read_failed`. A later bounded CLI check passed a
fresh magic-item list and selected detail for Akmon, then updated the local
selection. One subsequent approved full `scripts\test-live-entities.ps1` run
passed all 24 cases with the updated selections through the production core
readers. This live result does not verify CLI/MCP process output or access to
other selections. The offline checks above use synthetic data.

## Offline Pester contracts

### Pester discovery and fixtures

The suite pins [Pester 6.2.0](https://github.com/pester/Pester/releases/tag/6.2.0).
The setup script installs only that version in the current user's module scope.
It does not change a machine-wide module or repository policy.
Use `scripts\install-test-tools.ps1 -Check` to verify setup without installation.
The runners reject a missing version instead of installing during a test.

`test-e2e.ps1` and `test-e2e-harness.ps1` remain the public commands.
Their configuration lives in `scripts\e2e\pester.psm1`, not in test files.
It uses `New-PesterConfiguration` and parameterized containers.
The runners print Pester-style start, failure, and count summaries on stderr.
Failure details use fixed safe labels. The capability runner keeps its allowlisted
JSON schema on stdout. Raw Pester output, CI error annotations, debug output,
code coverage, and XML test-result exports are disabled. Assertion errors can
contain actual values. Do not enable raw exports or upload Pester result objects.

Each test file constructs its own data in `BeforeDiscovery` and imports its
fixtures in `BeforeAll`. No file depends on another file's discovery state.
`BeforeEach` and `AfterEach` own per-test processes and synthetic directories.
MCP cases start a fresh initialized server for each check, for both direct and
CLI-started transport. Each case checks response framing and clean shutdown.
Failed setup and cleanup prevent a successful capability report.
Native cases use independent isolated identities and verify all three
feature-built executables before storage access.

The `Harness` tag covers inventory, redaction, process limits, cleanup,
synthetic dispatch failures, workflow restrictions, and report mapping.
The `Contracts`, `Cli`, and `Mcp` tags cover real built executables.
The `Live` and `Native` tags identify prerequisite-gated cases.
The complete runner retains every inventory case, including skipped cases.
Filtering is for focused checks only; it cannot establish complete coverage.

Run one file independently with the same safe configuration:

```powershell
Import-Module Pester -RequiredVersion 6.2.0
Import-Module .\scripts\e2e\pester.psm1 -DisableNameChecking
$configuration = New-E2ePesterConfiguration `
    @((Join-Path $PWD 'scripts\e2e\Mcp.Tests.ps1')) @{
        BinaryDirectory = (Join-Path $PWD 'target\manual-e2e\debug')
        Deadline = [datetime]::UtcNow.AddSeconds(180)
    }
$result = Invoke-Pester -Configuration $configuration
$result | Select-Object TotalCount, PassedCount, FailedCount, SkippedCount
```

Use the same pattern for `Cli.Tests.ps1`, `Harness.Tests.ps1`,
`Dispatch.Tests.ps1`, and `Reporting.Tests.ps1`.
For `Prerequisites.Tests.ps1`, pass `Selection = 'contracts'` in container data
to avoid native selection. Do not supply `ApproveNativeStorage` without
separate explicit approval.

### Pester status and report mapping

| Pester result | Capability status and reason |
| --- | --- |
| Passed required test | `passed`, `verified` |
| Failed assertion | `failed`, `contract_mismatch` |
| Failed bounded fixture | `failed`, fixed fixture reason |
| Other failure | `failed`, `harness_error` |
| Skipped live prerequisite | `blocked`, `live_prerequisites` |
| Skipped native case in contracts selection | `not_applicable`, `not_selected` |
| Skipped unapproved native case in full selection | `blocked`, `native_approval_required` |
| Skipped approved native case on another platform | `blocked`, `native_platform` |
| Unexpected skip, inconclusive, or unrun case | `failed`, `untested` |

Known prerequisites use discovery-time skips. Runtime skips are not used
to hide failures. Missing, unknown, and duplicate cases cannot pass coverage.
Discovery and block failures produce a fixed infrastructure failure.
Native and file cleanup failures retain their fixed infrastructure case names.
No raw exception message enters the report.

The current contracts selection reports 246 passed, 144 blocked live cases,
and four not-applicable native cases. It returns exit 0 and
`full_coverage: false`. Full selection returns nonzero while any required
prerequisite is blocked. The live request budget stays zero on all platforms.
Child processes discard inherited product session input and launcher secrets.
Ordinary CI runs the harness and contracts selection on all three platforms.
The manual workflow remains Windows-only. Hosted execution is not proof of
native-store or live-account acceptance.

### Pester migration validation

Local Windows checks used Pester 6.2.0 and PowerShell 7.4 or later.
The original harness passed 184 custom assertions before conversion.
The converted harness passed 50 Pester tests, including mocked cleanup failures.

| Command | Local result |
| --- | --- |
| `pwsh -NoProfile -File .\scripts\install-test-tools.ps1 -Check` | Passed; exact Pester version available. |
| `pwsh -NoProfile -File .\scripts\test-e2e-harness.ps1` | Passed; 50 synthetic tests. |
| `pwsh -NoProfile -File .\scripts\start-live-e2e.ps1 -Selection contracts` | Passed; exit 0. All 358 case IDs, statuses, and reasons match the original sanitized contracts report. |
| `pwsh -NoProfile -File .\scripts\test-e2e.ps1 -BinaryDirectory .\target\manual-e2e\debug -Selection full` | Expected exit 1; 224 passed and 134 blocked. No native approval was supplied. |
| `pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --test inventory --locked` | Passed; inventory matches the CLI parser. |

Each test file also passed independently. Live requests remained at zero.
Native storage was not accessed. Linux and macOS CI uses the same configured
suite, but hosted results were not observed during local migration checks.

## Approved Windows product login verification

The user separately approved this local product test after hosted CI passed.
It is not the manual live-resource suite and does not enable that suite.
The user selected Edge Dev, not the separately installed stable Edge build.

| Browser | Version | Human pairing and saved result | New CLI status | Local logout |
|---------|---------|--------------------------------|----------------|--------------|
| Chrome | 156.0.8078.74 | Passed; actual product CLI exit 0 | `stored-unverified` | Passed |
| Edge Dev | 158.0.4357.0 | Passed; actual product CLI exit 0 | `stored-unverified` | Passed |

The OS was Windows kernel `10.0.26100`. Default-feature product binaries were
built with the repository wrapper and Visual Studio 2022 Build Tools.
They ran from an explicit stable local installation outside source and `target`.
Both browsers confirmed the pinned extension ID before handoff.
The user controlled sign-in and entered each generated key only in the browser.
The agent did not capture the console key, password, cookie, bearer, or claims.
A session-only runner recorded only browser labels and product CLI exit codes.

Each browser completed one product login. Success required the real fixed
direct-service validation, native protected save, and final acknowledgement.
There was no fixture service, cookie API replacement, memory store, proxy, retry,
or resource read. The approval allowed one exact `CobaltSession` query and one
POST to `https://auth-service.dndbeyond.com/v1/cobalt-token` per browser.
No other handoff was started. Request counts follow the tested single-request
product contract; no private network transcript was captured.

Four native status calls covered initial absence, persistence after each login
in a new CLI process, and final absence. Three logout calls covered both saved
entries and repeated deletion. The first restart assertion used incorrect
wording. The observed output matched the source contract; the assertion was
corrected without another credential read.

The user removed both test extensions and closed their login windows.
Matching native-host removal passed for both browsers. Only the owned manifests,
extension files, binaries, and installation directory were removed.
The earlier temporary Edge metadata diagnostic was also confirmed removed.
The protected product entry was absent at the end. All private-test approval
budgets are consumed; another test requires a new exact approval.

[Hosted CI run 41282317197](https://github.com/PlagueHO/beyond-gate/actions/runs/41282317197)
passed separate stable Chrome and Edge synthetic jobs and all three Rust OS jobs.
The earlier run passed browser jobs but found non-Windows unused helpers and a
missing Windows fixture build; those failures were fixed before this successful run.
Stable Edge has synthetic CI evidence, not a separate real-account pass.
macOS and Linux product browser login remain deferred.

Saved evidence describes validation at login time. Local status does not prove
current upstream usability or expiry. Reusable authenticated CLI/MCP sessions,
refresh, live resource reads, and upstream revocation remain separate work.
No PR, release, or merge occurred during this verification.

## Isolated native storage

Native storage tests require separate explicit credential-access approval.
Do not run the following command merely because a plan or PR was approved:

```powershell
pwsh -NoProfile -File .\scripts\start-live-e2e.ps1 `
    -Selection full -ApproveNativeStorage
```

This tests only synthetic bytes in Windows Credential Manager. It does not
perform live authentication. Other platforms report native cases as blocked.
Windows-hosted execution itself is not proof that its credential service works.
Only a successful approved native run supports that claim.

The separately approved local Windows run passed all four `native.auth.*`
assertions: absent, stored-unverified, logout, and repeated logout. The final
absence assertion and owned entry/file cleanup completed without a reported
cleanup failure. Only the random synthetic `beyond-gate-e2e` entry was accessed;
no product entry or account was used.

The full command returned exit 1, not full success: 102 cases passed, 47 live
cases remained blocked, and five installation-harness cases failed with
`harness_error`. The failed cases were Claude Code preview/conflict, Copilot CLI
preview/malformed settings, and VS Code conflict. These results must remain
separate from the passed native assertions. No failure cause or product-login
success is established by the safe harness classification.

The later [retained Windows package check](desktop-acceptance.md#retained-ci-candidate-verification)
passed all 18 synthetic installation cases without native storage approval.
That run found and fixed a separate stale Windows redirected-login expectation.
Its credential-free selection then passed with 108 passed cases, 50 blocked live
cases, and four unselected native cases. This does not explain the earlier five
installation failures or add new native-store evidence.

See the [desktop acceptance matrix](desktop-acceptance.md#remaining-acceptance-matrix)
for later native-store evidence and remaining gaps.

The off-by-default `e2e-isolation` feature changes only credential identity.
The fixed service is `beyond-gate-e2e`. The account is a random 32-character
lowercase hexadecimal run context. `BEYOND_GATE_E2E_CONTEXT` carries that
non-secret context. `BEYOND_GATE_E2E_NATIVE_APPROVED=1` is also required before a
test build opens storage. Missing or invalid context fails before native access.
There is no fallback to the product `beyond-gate` / `local-session` entry.

The suite checks both adapters and the feature-required `e2e-session` helper
before enabling storage. The hidden `--e2e-context-check` handshake exists only
in feature builds. The helper accepts `check`, `seed`, or `cleanup`; it has no
credential-import input and seeds only synthetic bytes. Normal builds retain
their current credential identity and have no test handshake.

Tests check absent status, stored-unverified status, logout, and repeated logout.
They delete only their own isolated entry. This proves feature-built process
behavior, not native-store behavior of an unmodified release binary.

If abrupt termination prevents cleanup, use the context printed before native
access or in the cleanup warning. In the same approved Windows account, set the two non-secret
test variables and run only the feature helper:

```powershell
$env:BEYOND_GATE_E2E_CONTEXT = '<the 32-character test context>'
$env:BEYOND_GATE_E2E_NATIVE_APPROVED = '1'
.\target\manual-e2e\debug\examples\e2e-session.exe cleanup
Remove-Item Env:\BEYOND_GATE_E2E_CONTEXT
Remove-Item Env:\BEYOND_GATE_E2E_NATIVE_APPROVED
```

Never delete the product entry as test cleanup. A forced OS shutdown can also
leave a uniquely named `Beyond Gate E2E <context>` temporary directory. Inspect
that exact directory before removing it. Do not remove a broad temporary root.

## Manual GitHub Actions

The [manual workflow](../.github/workflows/live-e2e.yml) has only
`workflow_dispatch`. It has no push, PR, schedule, or reusable-workflow trigger.
The default selection is `full`, so missing live coverage cannot look successful.

Run reviewed `main` code only. The workflow rejects other repository/ref
combinations and repeated run attempts. It checks out the dispatched commit.
A new attempt needs a new explicit dispatch and submission identifier.
The workflow must first exist on `main`; a local workflow file does not register
it for dispatch. See GitHub's
[`workflow_dispatch` reference](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#onworkflow_dispatch).

The workflow uses `windows-latest`, as requested. This currently selects Windows
Server 2025, but the label can move. It records the actual OS/image separately.
It checks for or installs Visual Studio 2022 Build Tools before Cargo.
It does not use a newer Visual Studio installation as a replacement.
See the [GitHub runner reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners).

To dispatch the current credential-free subset from an authenticated GitHub CLI:

```powershell
pwsh -NoProfile -File .\scripts\dispatch-live-e2e.ps1 -ContractsOnly
```

You need permission to dispatch Actions on `PlagueHO/beyond-gate`.
The helper fixes the repository and `main` ref. It generates a unique non-secret
submission identifier. It does not read or upload an account cookie.
Dispatch acceptance is not a successful test result.

For the GitHub UI path, select **Actions > Manual capability tests > Run
workflow**. Select `main`. Generate an identifier with
`[guid]::NewGuid().ToString('N')`. Enter it as `submission_id`.
Select `contracts` for offline-only execution. Read and select the acknowledgment.
Leave native approval false unless that separate store test is approved.
Updating a secret and clicking **Run workflow** are separate operations; the
current blocked workflow requires no account secret.

Only case names and classifications enter the job summary. The workflow uploads
no account artifacts and uses no account secret. The job limit is 30 minutes.
Each process has a 20-second limit, each MCP session has a 30-second limit, and
the suite has a 180-second execution limit after compilation.

Child-tree cleanup is best effort. A forced OS shutdown, process termination,
or parent crash can prevent cleanup. The harness kills only its own active
process trees. It does not search for or stop other processes by name.

## Fresh credentials: disabled until production prerequisites exist

`dispatch-live-e2e.ps1` without `-ContractsOnly` exits nonzero before hidden input
or GitHub secret access. There is deliberately no readiness override.
The workflow does not resolve any account secret. Do not create one for this
stage.

The tested future submission boundary uses this design:

1. Verify trusted code, production session use, selected resources, exact
   hosts/endpoints, supported transport, and enforced request limits.
2. Request fresh `CobaltSession` through hidden input in an unrecorded interactive
   terminal. Never collect it in chat, arguments, source, fixtures, workflow
   inputs, or MCP input.
3. Generate one secret name, `BEYOND_GATE_E2E_<submission ID>`. Do not reuse a
   slot. Stop if it exists. Upload with `gh secret set` stdin, never `--body`
   or a plaintext file.
4. Dispatch with only the non-secret identifier. Stop if upload or dispatch
   fails. Do not retry an uncertain dispatch.
5. Match only that identifier's run. Bound queue waiting to 120 seconds and
   total helper waiting to 600 seconds. On failure, cancel the identified run
   where possible. Delete only the submission's own secret.

The lifecycle functions are tested with stubbed `gh` responses and synthetic
cookies. They are not an enabled live path. No product cookie or bearer format
is selected here. The cookie and exchanged bearer token remain different
credentials. Do not assume either lifetime.

Future UI use must create a new uniquely named repository Actions secret
immediately before a separate dispatch. A repository writer needs the
permissions required by GitHub to manage Actions secrets and dispatch runs.
The workflow token remains read-only; it does not gain secret-management rights.
No cleanup PAT or repository policy change is added.

The local helper owns cleanup. After an interrupted helper, inspect the matching
run and delete only its recorded secret:

```powershell
gh secret delete BEYOND_GATE_E2E_<SUBMISSION_ID> --repo PlagueHO/beyond-gate
```

Repository secrets are available to eligible workflows during their retention
window. Unique names prevent accidental replacement by later submissions, not
access by trusted repository writers. GitHub reads repository secrets when a run
is queued. Deleting a secret does not revoke a queued run's copy or revoke the
upstream cookie. Concurrency alone does not bind a mutable secret to a dispatch.
See [Actions secrets](https://docs.github.com/en/actions/reference/security/secrets)
and [GitHub CLI secret input](https://cli.github.com/manual/gh_secret_set).

Secret values stay in memory where possible. The BSTR used by the helper is
cleared. .NET strings and OS or tool copies cannot be guaranteed to be erased.
No plaintext file, product environment credential input, public import command,
or MCP credential parameter is added.

## Live prerequisites and limits

The live request budget is **zero**. No authentication host, resource host, or
live operation is enabled in this suite. Current unsupported-contract processes
do not make account requests. The ignored authentication probe remains separate
and requires its own approval.

Future activation needs verified production exchange and session use in both
adapters, exact HTTPS hosts and paths, schemas, and a narrow test-only transport.
Define an approved total budget across CLI and MCP, not merely a count of child
processes. Enforce actual requests, including fresh access checks and retries,
at the production request boundary. Synthetic budget tests cannot prove
enforcement in a production path that does not exist.

Require one explicitly selected character, campaign, book, and section from an
approved test account. Define the required book access and continuation data
before a run. Keep selections in memory; do not commit snapshots or identifiers.
Missing required resources must be blocked or failed, never passed.

Retain the 1,000-entry outline, 4,096 UTF-8 byte section, and 16 KiB continuation
limits. Continue only the explicitly selected section within the total budget.
Do not enumerate books or cache their content.

Stop on rejected or expired credentials, access denial, rate limiting, unexpected
redirects, or bot protection. Do not change permissions or provoke upstream
failures. Keep rejection, unavailable-service, malformed-data, and expiry tests
deterministic and offline. Do not automatically refresh or retry authentication.

## Library metadata probe

The ignored Windows unit tests in `auth::session::library_probe` are separate
from the #27 suite and its zero request budget.
It requires separate explicit approval for protected credential access and the exact
three-attempt scope. Ordinary tests and CI skip it.
A non-secret `BEYOND_GATE_LIBRARY_PROBE_APPROVAL` acknowledgment is an execution guard,
not independent permission. The schema-only test `approved_live_library_metadata`
requires `issue-32-metadata-three-attempts`. The separately approved follow-up test
`approved_live_library_contract_checks` requires
`issue-32-metadata-contract-three-attempts`; the earlier acknowledgment cannot admit it.
Do not run the test just because that acknowledgment is known or set.
Isolated `e2e-isolation` builds are rejected before native storage access.

The fixed sequence is one `AUTH-01` exchange, GET `LIB-01`, then GET `LIB-02`.
The probe makes no storage writes or deletes. It keeps secrets and raw responses
in process memory only. Transport has no redirects, retries, proxies, or compression.
It uses a 5-second connection cap, 15-second request cap, and 60-second complete
probe cap. The existing exchange caps its body at 64 KiB; each metadata body is
capped at 1 MiB. Structural inspection is capped at 1,000 records per collection.
Any failure stops the sequence. No source URL, continuation, or book text is fetched.

Output is restricted to fixed schema names and JSON types, response byte counts,
and safe ownership-type presence classifications. Unknown keys become a marker.
It never prints scalar values, headers, account or source records, or raw responses.
The acknowledgment must be removed from the launching process after the run.
The fixed credential entry is left unchanged.

The separately approved schema-only run on 2026-11-04 succeeded in exactly three attempts.
The separately approved follow-up stopped after two attempts with a failed contract
check: the source response exceeded the existing 100-record page cap.
It also reported that not every source matched the conservative book-path rule.
It skipped the ownership request instead of continuing after failure.
Both scopes are consumed. See the [safe results](api-survey.md#approved-native-library-metadata-check).
The result does not prove complete library discovery, sharing contexts, or
successful production CLI/MCP reads.

Run only the synthetic checks without approval or credentials:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib library_probe --locked
```

These checks use invented responses and loopback HTTP. They verify approval gating,
redaction, malformed shapes, count equality, source joins, source paths, record caps,
byte and attempt caps, and no retry or redirect behavior.
They do not load protected storage or contact live services.

## Mobile book metadata probe

Issue #33 has a test-only Windows probe in
`auth::session::library_probe::mobile_probe`.
One separately approved run completed on 2026-11-06. That scope is consumed;
another live run needs new approval.
At that diagnostic stage, the native book contract gate was blocked and
production outline and section reads remained unsupported. The later
[approved page-level contract](architecture.md#live-book-reads) permits the
implemented website reader. This mobile probe does not establish that reader.

The fixed scope is one read of the protected session entry and one POST
to `https://www.dndbeyond.com/mobile/api/v6/available-user-content`.
The pinned [candidate transport](api-survey.md#direct-mobile-routes-in-the-companion-tool)
sends the reusable cookie in the form field `token`, not a bearer header.
This different credential transport needs separate explicit approval.
It is not a fallback for the website's purchase redirect.
No live request was made during implementation or offline checks.

The ignored `live_mobile_metadata` test requires the non-secret
`BEYOND_GATE_BOOK_PROBE_APPROVAL` acknowledgment
`issue-33-mobile-metadata-one-attempt`. This is an execution guard, not permission.
Missing or earlier acknowledgments and `e2e-isolation` builds fail before protected
storage access. Do not select ignored tests or set the acknowledgment without
separate approval for the exact scope.

The probe makes no bearer exchange, credential write/delete, retry, redirect,
proxy request, source-page request, book-code request, or book download.
It uses a 5-second connection cap, 15-second request cap, 30-second complete
deadline, and 1 MiB response cap. Only identity-encoded JSON with HTTP 200 is
accepted. It caps raw license records and total nested entities at 1,000 each.
Any failure stops the sequence.

Output contains fixed schema names and JSON types, aggregate counts, and
`content_access=unverified`. Unknown field names and all scalar values are omitted.
License types and ownership fields never become access grants. No account data,
book identifiers, download URLs, credentials, or raw responses are logged or saved.
Owned cookie and form buffers are cleared on drop. Dependency, parsed JSON, and
transport-owned copies cannot be guaranteed to be erased.
After a separately approved run, remove the acknowledgment from the launcher and
stop its process. The fixed protected entry must remain unchanged.

Run only the synthetic checks without approval or credentials:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib mobile_probe --locked
```

These Windows checks use invented data and loopback HTTP. They check acknowledgment
and target guards, form encoding, record and byte bounds, safe summaries, media
types, the actual POST body/headers, request timeout, and refusal to retry or
follow redirects. They do not prove the candidate's
current availability, read-only semantics, ownership meaning, or content access.
The #27 suite's live request budget remains zero.

### Approved metadata result

The approved run made one POST and accepted HTTP 200 with a 12,596-byte JSON
response. Structural inspection found 8 license records and 478 nested entities.
It confirmed `Licenses`, `EntityTypeID`, `Entities`, numeric `id`, and boolean
`isOwned` fields in this response. It did not establish their access meaning.
The result remained `content_access=unverified`.

The exact selected test passed:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib auth::session::library_probe::mobile_probe::live_mobile_metadata --locked -- --ignored --exact --nocapture
```

Only that ignored test ran. There was no bearer exchange, retry, redirect,
book-code request, or content read. The protected entry was not changed.
The launcher removed its acknowledgment and the test process exited.
Only structural output and aggregate counts were retained.
This result is not CLI/MCP acceptance or approval for another request.

## Website cookie probe

Issue #33 has a second ignored Windows test in
`auth::session::library_probe::website_probe`.
The user separately approved a cookie-only investigation after the earlier
bearer-only purchase redirect. This is not a production credential fallback.
Its one approved request completed on 2026-11-06. That scope is consumed.

The exact scope is one read of the fixed protected session entry and one GET to
`https://www.dndbeyond.com/sources/dnd/cos/introduction`, using only the existing
`CobaltSession` cookie. It makes no bearer exchange and uses no other credentials,
browser impersonation, proxy, retry, redirect, other page, or credential write/delete.
Connection, request, and complete deadlines remain 5, 15, and 30 seconds.
The response cap is 1 MiB. Only HTTP 200, identity encoding, and one `text/html`
media-type header are accepted. Missing fixed structure or known challenge markers
stop the check. The probe does not extract text or parse a DOM.

The ignored `live_website_cookie` entry requires
`BEYOND_GATE_BOOK_PROBE_APPROVAL=issue-33-website-cookie-one-attempt`.
This non-secret guard is not permission. Earlier acknowledgments and
`e2e-isolation` builds fail before protected storage access.
Each live execution needs separate approval for its exact scope.

The approved run passed:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib auth::session::library_probe::website_probe::live_website_cookie --locked -- --ignored --exact --nocapture
```

Only that ignored test ran. Its single HTTP 200 response had 257,524 HTML bytes.
Fixed article, section, and canonical-URL literals were present. Output remained
`content_access=unverified`. These observations do not prove DOM structure,
preview status, ownership, or full-book access.

No raw HTML, headers, text, identifiers, or credentials were retained.
The cookie and response buffers are zeroizing. Dependency-owned credential and
transport copies cannot be guaranteed to be erased. The protected entry was
unchanged. The launcher removed the acknowledgment and the process exited.
No further request is approved. The #27 suite's live budget remains zero.

Run the five synthetic website checks without credentials:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib website_probe --locked
```

They check separate approval and target guards, redacted literal observations,
the actual cookie-only GET, terminal failures, exact byte limits, and no retry
or redirect. Shared probe tests cover the same fixed transport deadlines.
The shared body reader rejects duplicate media-type headers for JSON and HTML.
These checks do not enable production book reads.

## Protected chapter structure probe

The user selected Chapter 1 at
`https://www.dndbeyond.com/sources/dnd/cos/into-the-mists`.
A separate approval permitted one protected-entry read and three ordered GETs:
the selected source with the existing cookie, this chapter with the same cookie,
and this chapter without credentials as the final control.
The anonymous client has no credential headers. No request follows its result.

The Windows-only `auth::session::library_probe::structure_probe` module uses
the test-only `scraper` dependency with default features disabled.
It does not execute scripts, serialize HTML, return text, or cache content.
Output keys are static labels; values are counts. Canonical links and unique
containers are required. The source and chapter paths are fixed, not token inputs
or automatically followed outline links.

The ignored `live_protected_structure` test requires the separate non-secret
`BEYOND_GATE_BOOK_PROBE_APPROVAL=issue-33-protected-structure-three-attempts`
guard. Earlier guards and `e2e-isolation` builds fail before protected reads.
Knowing a guard is not approval. The scope has no bearer exchange, other identity,
other credentials, browser impersonation, proxy, retry, redirect following,
other page, credential write/delete, or content cache.

Limits remain 5 seconds to connect, 15 seconds per request, 30 seconds total,
1 MiB per body, and 1,000 raw outline anchors before classification.
Unexpected responses, denied authenticated requests, challenges, ambiguity,
and limits stop the remaining sequence. A final anonymous redirect or refusal is
reported as a control outcome with an unknown reason; its body is not read.
Neither it nor a successful page becomes a general access grant.

The separately approved run on 2026-11-06 passed:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib auth::session::library_probe::structure_probe::live_protected_structure --locked -- --ignored --exact --nocapture
```

Only that ignored test ran. Source and chapter HTTP 200 responses had 246,103 and
356,402 HTML bytes. The parsed outline had 81 raw links, including one duplicate,
and three fragment targets for the selected chapter.
All three matched IDs in its single article. The final anonymous GET returned
HTTP 307; no redirect or retry followed. There were exactly three attempts.
See the [survey result](api-survey.md#approved-protected-chapter-structure-and-control)
for the remaining safe counts and their limits.

Only classifications, booleans, and counts were retained. Raw HTML, text, private
fragment sets, headers, and credentials were not retained. Cookie and raw body
buffers are zeroizing. Parsed DOM and dependency-owned copies cannot be
guaranteed to be erased. The fixed entry was unchanged. The launcher removed
the guard and the process exited. This scope is consumed; another live request
needs new approval. The #27 suite's live budget remains zero.

Run its five synthetic checks without credentials:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib structure_probe --locked
```

They check counts and redaction, raw bounds, canonical paths, ambiguity, hidden
attributes, known challenges, separate approval, exact authentication order,
actual wire headers, the final anonymous redirect, and no fourth attempt.
They do not enable production reads or prove full-book authorization.

## Offline validation

The ignored Windows `library::discovery::tests::approved_live_metadata_comparison`
checks fixed `CFG-01` and `LIB-01` routes, not ownership or book content.
It requires separate approval for at most three HTTP attempts, including the
protected exchange, with a 60-second complete deadline and 1 MiB catalog caps.
Its current acknowledgment is `issue-32-corrected-config-comparison-three-attempts`;
knowing the value is not permission. The earlier
`issue-32-config-comparison-three-attempts` acknowledgment is rejected.
Both comparison scopes are consumed. The original run found complete ID matches,
but its diagnostic did not support a relative source-link form.
The separately approved corrected run validated metadata for 170 of 177 library
records. It did not resolve the four records lacking attribution. See the
[comparison evidence](api-survey.md#alternative-configuration-catalog-comparison).

Run its approval, synthetic metadata-join, and safe-link guards without credentials:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib metadata_comparison_guards_use_synthetic_records --locked
```

The separate ignored `library::discovery::tests::approved_live_category_comparison`
checks named-category membership before strict metadata validity. Its earlier acknowledgment
was `issue-32-hidden-category-three-attempts`; that scope is consumed, not reusable
permission. The user approved at most three attempts on 2026-11-06: public
configuration, protected exchange, then bearer-only catalog. It kept the 60-second
total deadline, existing response caps, and no retries, redirects, ownership calls,
book reads, credential changes, or raw retention.

The check found eight hidden records among 177 library records, including all
four without attribution. Two of the remaining 169 records still failed both
metadata mappings. It stopped with `InvalidMetadata`. No production behavior
changed. See the [category comparison evidence](api-survey.md#approved-hidden-category-comparison).
Run its synthetic approval, category-join, completeness, and metadata guards:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib category_comparison --locked
```

The same ignored entry now rejects that acknowledgment. Its separately approved
failure-class scope uses `issue-32-category-failure-classes-three-attempts`.
That scope is also consumed. It reports fixed failure classes and tests only the
proposed whitespace and supplied legacy-link trials in memory. It does not enable
production changes. All 169 non-hidden records passed the trial mappings; the two
remaining current failures were title formatting. See the
[failure-class evidence](api-survey.md#approved-metadata-failure-class-diagnostic).
Run all discovery and failure-class guards offline, with live entries ignored:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-core --lib library::discovery::tests --locked
```

```powershell
pwsh -NoProfile -File .\scripts\test-e2e-harness.ps1
pwsh -NoProfile -File .\scripts\cargo.ps1 test -p beyond-gate-cli --test inventory --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test --workspace --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test --workspace --all-features --locked
```

Ordinary Rust tests use synthetic stores and loopback fixtures, not native
storage or live accounts. Library missing-session and cancellation checks also
use local public-classification fixtures. The script checks bounded output and input, protocol
errors, process and suite deadlines, cleanup, report redaction, inventory
omissions, failure propagation, readiness, and submission lifecycle failures.
It does not dispatch a workflow or upload a secret.
Ordinary CI runs these synthetic harness checks on its platform matrix. It does
not run native-store cases or the manual account suite.

Run the other [workspace checks](../CONTRIBUTING.md#workspace-checks) and
[Markdown checks](../CONTRIBUTING.md#markdown-and-local-links) after changes.
