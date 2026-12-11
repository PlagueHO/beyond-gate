# CLI command reference

**Current status:** `beyond-gate` supports help, version output, shell completions,
local session status and logout, Windows/Linux session validation, and local MCP
start and registration. Windows login, explicit browser setup, and the native host
are implemented.
Approved Chrome and Edge Dev login/save/restart/logout checks passed.
Windows `book list` has bounded live metadata transport through the shared stored session.
Web-catalog scope, category selection, and title cleanup are implemented and verified natively.
Windows `book outline/read` now use fresh library evidence and checked canonical
cookie pages. Their production source path has synthetic process checks.
Native adapter acceptance passed for one selected chapter with matching outlines
and initial chunks. Live continuation and sharing remain unchecked.
Character and campaign reads use fixed, bounded operations through selected
process-only or saved input on Windows and Linux. Synthetic process checks cover matching
CLI/MCP data. No live character or campaign acceptance has been run.
Default and JSON class/subclass output contains metadata only through bounded
Windows/Linux catalog reads. Explicit HTML and Markdown can read one checked selected
page. Browser metadata contracts were inspected under separate
approvals. Native class/subclass acceptance has not been run.
Monster commands return one metadata page, including locked entries, or unchanged
selected detail. Fresh detail codes 1 and 2 permit raw detail. Code 4 denies
detail; unverified codes, including 3, are unsupported for detail.
A scoped native diagnostic observed detail code 2. Live CLI output remains unverified.

See [native installation](installation.md) for binary setup and
[authentication design](authentication-design.md#local-session-commands) for protected storage
requirements. See the [MCP reference](mcp.md) for matching tools and stdio usage.

## Syntax, help, and version

```text
beyond-gate <command> [arguments] [options]
beyond-gate --help
beyond-gate --version
beyond-gate help <command> [subcommand]
beyond-gate <command> --help
beyond-gate <command> <subcommand> --help
```

`-h` and `--help` show help. `-V` and `--version` show the root executable version.
Version is a root option, not an option on every subcommand. Help and version
requests write to stdout and exit with code 0. No credentials or network are used.
The generated `help` command also supports nested paths, such as
`beyond-gate help book read`.
Root help explains what Beyond Gate does, how to sign in on Windows, and how to
try a first read. Every protected resource and read action explains that it needs
a saved sign-in. Each help page starts with a plain-language summary, then shows
its usage, arguments, and options before detailed notes. Use `--help` on a resource
or action for its inputs and output. Root help does not append
release-status notes from the architecture and support documentation. Help wraps
to the terminal width and uses a maximum width of 100 columns.

With no arguments, the CLI shows a stacked Unicode Braille logo before the existing help
on stderr and exits with code 2. BEYOND is white and GATE is red when stderr's
terminal supports color. Redirected output, `NO_COLOR`, `CLICOLOR=0`, and
terminals without color use the same uncolored artwork. `CLICOLOR_FORCE=1`
forces color, including in redirected output, unless `NO_COLOR` is set.
Explicit help and version requests do not show the logo.

The terminal font must support Unicode Braille characters. The artwork is embedded
in the executable. It was generated locally from `assets/beyond-gate-logo.png`
with [ascii-image-converter 1.13.1](https://github.com/TheZoraiz/ascii-image-converter/releases/tag/v1.13.1),
using `--braille --dimensions 80,18 --threshold 50`. The converter is an authoring
tool, not a build or runtime dependency.

A resource without its action, an unknown option, or invalid arguments
produce usage information on stderr and exit with code 2. A resource is `auth`,
`character`, `campaign`, `class`, `subclass`, `species`, `spell`, `monster`,
`background`, `feat`, `equipment`, `magic-item`, `book`, or `mcp`.

In the syntax below, angle brackets mark required values. Square brackets mark
optional values. Replace placeholders before use; do not type the brackets.
Identifiers are opaque strings, not necessarily numbers. Empty identifiers,
leading or trailing whitespace, and control characters are rejected before the
operation. The CLI does not infer a source URL from an identifier.

## Command index

| Command | Purpose | Current behavior |
|---------|---------|------------------|
| [`auth login`](#auth-login) | Validate and save through a selected sign-in method | Windows browser pairing; Windows/Linux `--prompt` or `--from-env` |
| [`auth install`](#auth-install-and-auth-uninstall) | Register a native browser host | Windows; explicit directory, preview, and confirmation |
| [`auth uninstall`](#auth-install-and-auth-uninstall) | Remove matching native setup | Windows; preserves other installations |
| [`auth status`](#auth-status) | Inspect local credential presence | Implemented; no upstream validation |
| [`auth validate`](#auth-validate) | Make one fresh session check | Windows/Linux; safe JSON, selected input |
| [`auth import`](#auth-import) | Retain supplied-input login compatibility | `--prompt` or `--env`; protected storage required |
| [`auth logout`](#auth-logout) | Clear selected input | Implemented; `--stored` selects saved deletion; no upstream revocation |
| [`character list`](#character-list) | List character summaries | Windows/Linux; bounded complete response |
| [`character show`](#character-show) | Select one character | Windows/Linux; fixed source route |
| [`campaign list`](#campaign-list) | List campaigns and associations | Windows/Linux; `--active-only` selects the active collection |
| [`campaign show`](#campaign-show) | Select one campaign and active roster | Windows/Linux; selected roster only |
| [`class list/show`](#class-and-subclass-metadata) | Browse class identity and attribution | Windows/Linux; metadata only |
| [`subclass list/show`](#class-and-subclass-metadata) | Browse subclasses with parent context | Windows/Linux; scoped or bounded global metadata |
| [`species list/show`](#species-metadata-and-selected-detail) | Browse website metadata and selected raw detail | Windows/Linux; detail route is a candidate; live access unverified |
| [`monster list/show`](#monster-pages-and-detail) | Read one metadata page or selected raw detail | Windows/Linux; raw detail requires fresh access code 1 or 2 |
| [`background list/show`](#background-metadata-and-selected-detail) | Browse metadata or select one raw definition | Windows/Linux; complete bounded source reads; focused live core check passed |
| [`feat list/show`](#feat-metadata-and-detail-status) | Browse feat metadata or select one raw definition | Windows/Linux; bounded protected collection |
| [`equipment list/show`](#equipment-source-pages-and-raw-detail) | Website-filtered list and checked equipment HTML | Windows/Linux; numeric show uses last-result public hints |
| [`equipment search`](#item-website-searches) | Search one website page with name, ranges, and source options | Windows/Linux; metadata only; native acceptance unverified |
| [`magic-item list/show`](#magic-item-server-filters-and-website-detail) | Apply website filters before paging; show reads checked description HTML | Windows/Linux; show accepts numeric ID or complete website slug |
| [`magic-item search`](#item-website-searches) | Use website option filters on one page | Windows/Linux |
| [`spell list/show`](#spell-pages-and-selected-html) | Browse one explicit page or structured detail from checked HTML | Windows/Linux; browser structure checked; native acceptance unverified |
| [`book list`](#book-list) | List Web-catalog book metadata and access evidence | Windows discovery verified |
| [`book outline`](#book-outline) | Read complete bounded navigation | Windows checked source pages |
| [`book read`](#book-read) | Read one bounded section chunk | Windows checked source pages |
| [`mcp start`](#mcp-start) | Start the sibling stdio server | Implemented |
| [`mcp install`](#mcp-install) | Register the server with a local client | Implemented; confirms before writing |
| [`completions`](#completions) | Generate a shell completion script | Implemented |

## List name filters

Every resource `list` command accepts `--name <NAME>` or `-n <NAME>`.
Existing server and website filters keep their matching and pagination behavior.
No command searches additional pages automatically.

| Commands | Name search and result scope |
|---|---|
| `character list` | Local name match after validation of the complete account collection, at most 100 records |
| `campaign list` | Local name match in the selected standard or active collection, at most 100 records; no rosters |
| `species list` | Local name match on the checked fixed website page, at most 1,000 cards; observed pagination fails |
| `book list` | Local title match after full Web-catalog and ownership validation; catalog cap 1,000 records |
| `class list`, `subclass list` | Existing local name match after bounded complete discovery; parent selectors and sort order stay unchanged |
| `monster list` | Existing server-side literal search before explicit `--skip` / `--take` pagination |
| `spell list` | Existing website name filter before explicit `--page` pagination |
| `equipment list`, `magic-item list` | Existing website name filters before explicit `--page` pagination |
| `feat list`, `background list` | Existing website name filters on bounded collections |

The new character, campaign, species, and book filters use case-insensitive
literal substring matching. `vented` matches `Invented`. Book searches match
`title`; the other three match `name`, not raw fields, IDs, or source labels.
Lowercase conversion does not remove accents or normalize Unicode.
Wildcards, regular expressions, and fuzzy matching are not supported.
Use nonempty, unpadded text without control characters, at most 256 UTF-8 bytes.
Invalid filters fail before session access with exit code 2.

Local filters preserve row data, order, and duplicate names. Missing names do not
match a supplied filter; without a filter, they remain in the result.
No matches returns a successful empty list in the selected output format.
All source validation and limits apply before filtering. An invalid or incomplete
source still fails, even when the filter would exclude its records.
An empty local result means no match in the validated returned collection.
It does not prove that no match exists in data that was not fetched.
These four new filters are CLI-only; matching MCP tool inputs remain unchanged.
`book outline` does not accept `--name`.

## Output formats

Every list command and `book outline` defaults to a text table with column
headers and an underline row. Every show command defaults to `--output text`:
labelled fields with indented objects and numbered array entries.
The complete selected record is shown, including unknown nested data.
Null, empty strings, empty arrays, and empty objects remain explicit.

Use `--output markdown` for a show record formatted for agents or documents.
Fields use readable labels and Markdown lists. Known nested description HTML
converts locally for text output without an additional request. Explicit
Markdown converts one supported selected HTML source into headings, paragraphs,
lists, tables, code, and links. If no supported HTML source exists, Markdown
formats the original record. An explicit unavailable source still fails.
Conversion does not execute HTML or fetch linked resources. Unsupported
conversion structures fail explicitly rather than returning partial content.
Text and Markdown records permit at most 8 MiB of output and 128 nested data
levels. Selected HTML conversion permits 1 MiB input, 256 DOM levels, and
100,000 nodes. Controls and untrusted Markdown/HTML syntax are escaped.

Existing JSON fields and keys inside `raw` remain unchanged. D&D Beyond supplies
keys such as `moreDetailsUrl` and `url`. Beyond Gate uses snake_case fields such
as `source_url` and `more_details_url` for its projections. Readable labels,
such as "Source URL", do not rename the JSON data. CLI options use kebab-case.

All shows retain `--output json`, `--output table`, and `--output tsv`.
Lists retain table, JSON, and TSV. `-o` and `--format` are aliases for
`--output`. Scripts that previously used the show default must now request
`--output json`. JSON output keeps the full original structured result.
`--no-headers` applies only to table and TSV. It hides table underlines too.

Every show accepts `--output html`, but succeeds only with a supported source.
It returns one checked subtree or existing inline description, never a whole
website document. Missing or unsupported sources fail with no result on stdout.
HTML remains untrusted data; the CLI does not render it or load linked assets.

`--html-field <FIELD_PATH>` selects one documented snake_case source for HTML
or Markdown. It is not an arbitrary JSON pointer, upstream key, URL, or CSS
selector. Resource-specific validation runs before session access.

| Resource | Supported source fields | Selected content |
|----------|-------------------------|------------------|
| Spell and magic-item | `source_url` | Existing checked `raw_html`; no second page read |
| Background and feat | `source_url`, alias `raw.more_details_url`, `raw.description` | Checked numeric detail page, or explicit inline description |
| Class and subclass | `more_details_url` | Primary class content without subclasses; exact subclass fragment with matching parent and heading |
| Character | Fixed nested definition fields below | One checked background, feat, class, subclass, or feature fragment |
| Equipment | `source_url` | Checked description subtree from the canonical equipment page; no second fetch |
| Species and monster | `raw.description`, when present | Inline content after the existing checked detail read; linked page layouts remain unsupported |
| Campaign | None established | Ordinary record Markdown; explicit HTML fails |

Character selectors map to the existing upstream camelCase keys:

```text
raw.background.definition.more_details_url
raw.classes[0].definition.more_details_url
raw.classes[0].definition.class_features[0].more_details_url
raw.classes[0].subclass_definition.more_details_url
raw.classes[0].subclass_definition.class_features[0].more_details_url
raw.feats[0].definition.more_details_url
```

Indices are zero-based canonical decimals from 0 through 999, without padding.
Only these fixed paths are evaluated; unknown raw fields remain unchanged.
Character `source_url`, `raw.race.more_details_url`, and `raw.readonly_url`,
campaign `source_url`, species `raw.more_details_url`, and monster `source_url`
or alias `raw.url` have no supported selected-page contract.

With one supported page link, selection is automatic. Several supported page
links require `--html-field`; the error lists their safe field names and stops
before the page request. Aliases do not count twice. Inline descriptions are
eligible when no supported page is selected, or through explicit selection.
There is no fallback after an attempted page fails.

Record resolution and the optional cookie-only page share one session identity
and deadline. URL origin, selected ID, canonical URL, content boundary, and exact
fragment are checked. Redirects, denied access, challenge pages, active content,
missing fragments, and unrelated account/comment UI fail. No arbitrary URL,
additional page, or linked asset is fetched. Candidate count is capped at 1,000;
selected definition names are capped at 1,024 UTF-8 bytes.

`book read`, auth, completions, and MCP output are unchanged.
Result data stays on stdout. Diagnostics stay on stderr.

```text
beyond-gate character show hero
beyond-gate character show hero --output markdown
beyond-gate character show hero --output json
beyond-gate spell show 900001-invented-spell --output html --html-field source_url
beyond-gate character show hero --output markdown --html-field raw.classes[0].definition.more_details_url
beyond-gate equipment show 900001-invented-item --output html --html-field source_url
```

The identifiers above are synthetic, not live account data.

## Item website searches

Search actions remain available. Equipment and magic-item lists use the same
website operations and filters. API show and the retained core API readers
remain unchanged; search does not fetch selected detail.

```text
beyond-gate equipment search --cost-min 2 --cost-max 2 --weight-min 2 --weight-max 2 -o json
beyond-gate equipment search --source-category-id 1 --page 2 -o json
beyond-gate magic-item search --type-id 9 --charges yes --partnered-content no -o json
```

Use current website option IDs, not API labels or definition keys. The examples
show argument syntax; they do not establish current option availability.

| CLI flag | MCP field | Meaning |
|----------|-----------|---------|
| `--name` | `name` | Website name filter, at most 256 UTF-8 bytes |
| `--page` | `page` | One explicit website page, default 1 |
| `--source-id` | `source_ids` | Repeat distinct website source IDs |
| `--source-category-id` | `source_category_ids` | Repeat distinct category IDs |
| `--cost-min`, `--cost-max` | `cost_min`, `cost_max` | Equipment inclusive bounds in GP |
| `--weight-min`, `--weight-max` | `weight_min`, `weight_max` | Equipment inclusive bounds in lbs |
| `--type-id` | `type_ids` | Magic type checkboxes |
| `--rarity-id` | `rarity_ids` | Magic rarity options |
| `--tag-id` | `tag_ids` | Magic tag options |
| `--magic-bonus` | `magic_bonuses` | Distinct bonuses 1, 2, or 3 |
| `--effect-type-id` | `effect_type_id` | One magic effect type |
| `--effect-subtype-id` | `effect_subtype_id` | Requires its declared parent effect type |
| `--weapon-subtype-id` | `weapon_subtype_ids` | Magic weapon subtype options |
| `--armor-subtype-id` | `armor_subtype_ids` | Magic armor subtype options |
| `--condition-id` | `condition_ids` | Magic condition options |
| `--attached-spell-id` | `attached_spell_ids` | Magic attached-spell options |
| `--attunement` | `attunement` | Magic yes/no/any, default any |
| `--charges` | `charges` | Magic yes/no/any, default any |
| `--partnered-content` | `partnered_content` | Magic yes/no/any, default no |

Equipment has no website type filter. Names must be nonempty, unpadded, and
control-free. Repeated IDs must be positive and distinct: at most 50 per filter,
and 256 combined. Page is one-based with a local maximum of 1,000,000.
Numeric bounds must be finite and nonnegative; minimum cannot exceed maximum.
Unknown fields and explicit null fail. Invalid local input fails before session
access. Option membership is checked against the returned form.

The website defines matching. Returned selections must echo supported filters.
Type checkbox state is set by website JavaScript, not by the raw server markup.
Search checks type option membership and every nonempty row's displayed type.
An empty result cannot independently prove type enforcement.
Effect-subtype membership uses the listing's declared JSON preload. Every
relationship must match the returned type and subtype option sets. A subtype
under the wrong parent fails as invalid input. Missing or changed preload
bindings fail explicitly; malformed or duplicate relationships fail the page.
No website script is executed or fetched by search.

JSON contains `entries`, `source_url`, `filters`, and `pagination` with `page`
and nullable `next_page`. Every entry contains website `id`, complete `slug`,
`name`, and canonical `source_url`. Equipment adds displayed `cost` and `weight`
strings. Magic adds displayed `type`, `rarity`, `attunement`, and `notes` strings.
Notes contain only the listing's passive text with normalized whitespace, at most
1,024 UTF-8 bytes. Missing or blank notes return an empty string. Duplicate notes,
unsafe content, and oversized text fail the page. Equipment still excludes notes.
No full descriptions, raw API definitions, access grants, ownership claims,
or inferred totals are returned. Website identities cannot select API `show`.
Empty JSON retains filters and pagination.

Use `--output table|tsv|json` and `--no-headers` as with existing lists.
Each operation uses one identity-bound cookie listing GET with a 60-second
deadline, 100-row cap, and 1 MiB HTTP body and compact-result caps.
Existing padded table limits remain. Every row and page link must validate.
Denied access, expiry, challenges, malformed content, unsupported filters,
and inconsistent pagination fail without partial output. No next page is
followed automatically. Native account acceptance and full live filter
enforcement remain unverified.

## Equipment source pages and raw detail

`equipment list` uses the same [website filter contract](#item-website-searches)
as `equipment search`. All seven filters are sent to `/equipment` before
the website selects a page. It no longer reads a mixed API page for lists.
Website list/search IDs are not API definition keys for `show`.

```text
beyond-gate equipment list [--name <NAME>]
  [--cost-min <NUMBER>] [--cost-max <NUMBER>]
  [--weight-min <NUMBER>] [--weight-max <NUMBER>]
  [--source-id <ID>]... [--source-category-id <ID>]...
  [--page <PAGE>] [--output <FORMAT>] [--no-headers]
beyond-gate equipment list --name dagger --cost-max 10 --weight-max 2 -o json
beyond-gate equipment show <ID_OR_SLUG> [--include-raw-html] [--output <FORMAT>]
```

List defaults to page 1 and table output. Show rejects a page and defaults
to labelled text. Use `--output json` to retain pagination even when no equipment rows
exist. Table and TSV columns are `id`, `name`, `cost`, and `weight`.
There is no website `filter_type`. Website IDs/slugs, checked links, filters,
and pagination remain in JSON, without mixed-source counts or raw definitions.
Repeat the filters with `--page <next_page>` for explicit continuation.
`equipment search` remains available with the same query and JSON contract.
Use JSON to get the next page. `--format` and
`-o` are aliases for `--output`. JSON rejects `--no-headers`.

Pages are one-based integers from 1 through 1,000,000. List reads one
identity-bound cookie website listing with at most 100 displayed rows.
The shared website filter table defines all options, ranges, and input bounds.
It checks actual form options and supported echoes before returning metadata.
No API mapping, fallback, rules, inferred totals, or automatic continuation is added.

Each successful equipment list/search atomically replaces an equipment-only
public hint index with that result's checked `id` and complete `slug`, at most
100 entries and 64 KiB. It stores no names, content, credentials, account IDs,
filters, or access status. An empty result clears the entries. A write failure
fails the list/search; it is not reported as success.

The index is `%LOCALAPPDATA%\beyond-gate\equipment-hints.json` on Windows.
On Linux it is `$XDG_CACHE_HOME/beyond-gate/equipment-hints.json`, or
`$HOME/.cache/beyond-gate/equipment-hints.json` when XDG is absent.
The selected root must be absolute; an invalid selected root never falls back.
Delete this public file to clear hints. It is not a credential store.

Copy a numeric ID from the most recent successful equipment list/search to show.
Numeric show requires that exact ID in the index; it never guesses a slug or
joins names. Missing, malformed, oversized, conflicting, or unreadable hints
fail explicitly. A complete website slug works without an index.
Both forms select exactly one canonical cookie detail GET through a fresh
session. A stale slug can fail identity, access, or missing-record checks.
Hints are not access grants and never replace these checks.

Show checks canonical URL, numeric ID, complete slug, title, equipment layout,
and passive description markup. It returns `id`, `slug`, `name`, `source_url`,
and complete `raw.description_html`, including displayed equipment statistics.
Optional `--include-raw-html` adds only the checked description subtree.
HTML and Markdown use that subtree without another request.
Comments, footer, and aside UI are excluded. Passive unknown markup survives;
scripts, active controls, protected content, and malformed selected markup fail.
HTML is untrusted data, not upstream raw JSON.

Compound API keys, leading zeroes, URLs, padded IDs, page selectors, and list
filters fail before session access. Bounds remain 1 MiB per body/result,
60 seconds per operation including hint IO, and 8 MiB for padded tables.
No API/configuration read, content cache, scan, fallback, retry, or automatic
continuation is added. The separate core API readers remain unchanged.
Selected Windows in-process CLI acceptance passed: the name-filtered list
returned Dagger ID `3`, then numeric show checked `3-dagger`, its canonical URL,
complete description presence, raw_html absence, and empty stderr.
Standalone native account acceptance, wider equipment, live MCP/Linux, and real
owned/shared behavior remain unverified.
See the [source evidence](api-survey.md#equipment-and-magic-item-research)
and [matching MCP tools](mcp.md#equipment_list-and-equipment_show).

## Magic-item server filters and website detail

`magic-item list` uses the same [website filter contract](#item-website-searches)
as `magic-item search`, including all Basic and Advanced Filters.
It sends the name and other restrictions as query parameters to `/magic-items`
before the website selects a page. It no longer filters a mixed API page locally.

```text
beyond-gate magic-item list [--page <PAGE>] [--name <NAME>]
  [--homebrew <exclude|only>]
  [--type-id <ID>]... [--rarity-id <ID>]... [--tag-id <ID>]...
  [--charges <yes|no|any>] [--attunement <yes|no|any>]
  [--partnered-content <yes|no|any>] [--output <FORMAT>] [--no-headers]
beyond-gate magic-item list --name dagger
beyond-gate magic-item list --name dagger --charges yes --effect-type-id 1 --effect-subtype-id 312 -o json
beyond-gate magic-item show <SLUG> [--include-raw-html]
  [--output <FORMAT>] [--no-headers]
beyond-gate magic-item show 900001-invented-dagger --output json
```

List defaults to page 1 and table output. Attunement and charges default to
`any`; partnered content defaults to `no`. All option-ID filters, effects,
weapon/armor subtypes, conditions, attached spells, sources/categories,
defaults, and input bounds are in the linked website filter table.
Legacy `--type`, `--rarity`, and `--tag` label flags are replaced by
`--type-id`, `--rarity-id`, and `--tag-id`. Unknown flags fail explicitly.

`--homebrew exclude` is the default and keeps the existing official catalog.
`--homebrew only` reads one page from `/homebrew/magic-items`.
The option follows the monster command pattern, but mixed `include` is not
supported: these are separate catalogs with separate pagination.
Homebrew accepts the same name, type, rarity, tag, bonus, effect, subtype,
condition, attached-spell, attunement, and charges filters.
Source IDs, source-category IDs, and any explicit partnered-content choice
fail before session access in homebrew-only mode. These controls are absent
from the homebrew form. Author and rating filters are not added.
Homebrew rows return the same metadata fields; `notes` is empty because this
listing has no notes field. No author or collection data is returned.

```text
beyond-gate magic-item list --homebrew only --name invented --output json
beyond-gate magic-item show 900101 --output json
beyond-gate magic-item show 900101-invented-dagger --output json
```

The IDs and name above are synthetic. Each successful homebrew list/search
atomically replaces a separate public last-result ID-to-slug index, at most
100 entries and 64 KiB. It stores only checked IDs/slugs, never names, content,
credentials, account IDs, filters, or access status. Write failures fail the
command. An empty result clears the index. Equipment uses its separate index.
Numeric homebrew show needs its exact ID in this last result.
A matching hint selects one canonical detail GET with fresh access and identity
checks; it never grants access. Full slugs need no index or prior listing.
An absent hint or unconfigured cache directory keeps the existing official
numeric lookup described below. Invalid configured paths and malformed or
unreadable indexes fail without fallback.
The 60-second deadline includes hint IO. Blocking file workers can finish after
cancellation. No homebrew selector is added to show.

Table/TSV columns are `id`, `name`, `type`, `rarity`, `attunement`, and `notes`.
There are no tags, source, or paging columns. JSON returns website entries,
canonical links, active `filters`, `source_url`, and `pagination.page` /
nullable `next_page`, without mixed-source counts or raw API fields.
Repeat the filters with `--page <next_page>` for explicit continuation;
the CLI does not get further pages automatically.
`magic-item search` remains available with the same query and JSON contract.

Show accepts a numeric ID from list output or a complete website slug.

```text
beyond-gate magic-item list --name dagger
beyond-gate magic-item show 253604
```

API definition keys, URLs, and `--page` are rejected before session access.
Full slugs keep one cookie GET to the fixed `/magic-items/<SLUG>` route.
Numeric IDs without a homebrew hint use at most three cookie GETs under one fresh session and deadline:
fixed numeric tooltip metadata, one name-filtered listing page, then canonical detail.
The tooltip's checked name is a search hint, not an identity key or complete content.
Its original title must be valid passive metadata. Unused tooltip body styling
or malformed markup does not gate the title or weaken final detail checks.
Original detail HTML failures report
`magic item detail original HTML failed validation`.
Akmon's original detail failure was a stray closing `</p>`.
The lookup uses page 1 with partnered content unrestricted, checks every row,
and selects only the exact numeric ID's checked link. If the ID is absent,
show fails explicitly; use the complete slug from list JSON instead.
There is no generated slug, content cache, API scan, or automatic continuation.
It returns `id`, `slug`, `name`, `source_url`, and `raw.description_html`.
The description is complete checked HTML, not upstream API JSON.
Unknown passive markup survives. One exact same-item `cobaltVcmList` registration
is excluded as page bookkeeping; it is not executed or used as an access grant.
Other scripts, active controls, unsafe attributes,
protected content, malformed layout, and canonical identity mismatches fail.
HTML errors in surrounding UI do not reject a valid item. Original item markup
must not change during later page repairs. The only accepted original error is
the HTML5 empty-paragraph repair for a stray closing `</p>`. This preserves text.
Other original markup errors still fail.
Comments and surrounding UI are excluded. The body and result stay within
1 MiB per response/result; the whole operation stays within 60 seconds.
No linked books are read.
`--include-raw-html` adds the checked `detail-content` subtree; default JSON
omits `raw_html`. HTML and Markdown use the same read. HTML is untrusted data:
do not execute, trust, log, or cache it. Denial, expiry, 404, challenges,
unsupported content, and bounds return no detail.
Equipment show and the retained core API magic readers remain unchanged.

Website filters and the API item source remain separate. A checked API
`filter-search=dagger` request returned the same unfiltered page; that website
parameter is not used as an API filter. The earlier API reader remains in core,
but CLI/MCP magic lists now use the explicit website source.
Native Windows CLI acceptance passed for the selected Bracer of Flying Daggers
full-slug detail. A separately approved numeric `show 253604` check also passed.
An approved Windows in-process numeric `show 1752516` check passed after the
empty-paragraph repair, with matching identity/source, complete description
presence, default raw_html absence, and empty stderr.
The tooltip uses `application/x-javascript`; it is parsed as data without execution.
Wider page coverage, live MCP acceptance, complete live filter enforcement,
and real owned/shared behavior remain unverified. Homebrew account acceptance
remains unverified. No fallback, rules engine, account write, content cache,
or automatic continuation is added.
See the [research notes](api-survey.md#magic-item-local-filter-research)
and [MCP tools](mcp.md#magic_item_list-and-magic_item_show).

## Feat metadata and detail status

```text
beyond-gate feat list --output json
beyond-gate feat list --name invented --partnered-content any --format tsv
beyond-gate feat list --prerequisite-subtype-id <option-id> --tag-id <option-id>
beyond-gate feat show <id>
```

List reads the fixed `/feats` website GET form through the selected
session. It returns `id`, `name`, `source`, and `source_url` in website order,
not descriptions, snippets, prerequisites text, or rules. Duplicate names
remain separate when their IDs differ. Returned links never select a fetch.

| Option | Shared input and limit |
|--------|------------------------|
| `--name` / `-n` | Literal unpadded text, at most 256 UTF-8 bytes |
| `--prerequisite-subtype-id` | One positive `u32` website option ID |
| `--tag-id` | Up to 50 distinct positive website tag IDs |
| `--source-id` | Up to 50 distinct positive website source IDs |
| `--source-category-id` | Up to 50 distinct positive website category IDs |
| `--partnered-content` | `yes`, `no`, or `any`; default `no` |

Repeat only the three multi-select ID flags. The prerequisite control is
single-select; its IDs are not feat record IDs. IDs must exist in the same
response's form, and requested values must be echoed. None of these inputs
is an access grant. There is no page, skip, take, or automatic continuation.
An empty result requires the observed explicit marker. Missing structure,
unknown paging, conflicting IDs, and incomplete results fail without output.
List is bounded to 1,000 rows, 1 MiB response/result, and 30 seconds.

Show validates a canonical positive decimal `u64` ID, reads public source
configuration, then makes one fixed bearer GET to the checked feat collection.
It validates the terminal envelope and every row before returning one selected
definition with `id`, `name`, `source_url`, `sources`, `is_repeatable`,
`repeatable_parent_id`, and unchanged `raw`. Unknown source extensions,
prerequisites, and child fields survive. A missing selected ID means that it is
absent from this checked collection. No ownership or sharing is inferred.
The selected link must match its ID. Other rows may use a canonical link to
their declared repeatable parent, even if the parent is not in the collection.

The collection and selected result are limited to 1,000 definitions/references
and 1 MiB; show has a 60-second deadline. An oversized collection fails even
when the selected definition would fit. No selected-ID request, parent
traversal, grouping, eligibility calculation, rules engine, cache, or
metadata-only fallback is added. Invalid IDs exit with code 2.

See the [MCP tools](mcp.md#feat_list-and-feat_show) and
[source contract](api-catalog.md#feat-browse-and-detail-status).
The approved structural pass confirmed the collection shape and size.
Native CLI/MCP acceptance and broader owned/shared coverage remain unverified.

## Background metadata and selected detail

```text
beyond-gate background list --output json
beyond-gate background list -n acolyte --skill-id 240 --skill-id 241 --partnered-content any -o tsv
beyond-gate background show <id>
```

List reads one filtered website result. Show selects one raw source definition
from a fresh complete authenticated collection, not a guessed detail route.
Both use the shared Windows/Linux session and fail without partial output.

| CLI option | MCP field | Website control |
|------------|-----------|-----------------|
| `--name`, `-n` | `name` | `filter-name` |
| Repeated `--skill-id` | `skill_ids` | `filter-skills` |
| Repeated `--tag-id` | `tag_ids` | `filter-tags` |
| Repeated `--source-id` | `source_ids` | `filter-source` |
| Repeated `--source-category-id` | `source_category_ids` | `filter-source-category` |
| `--partnered-content yes/no/any` | `partnered_content` | `filter-partnered-content` |

Name is literal, nonempty, unpadded, control-free text within 256 UTF-8 bytes.
Each ID filter permits at most 50 unique positive `u32` values. IDs must be
options in the returned website form, not assumed API IDs or access grants.
Partnered content defaults to `no`, as on the website. `any` leaves this filter
unspecified. There is no `page`, `skip`, or `take`; paging was not verified.
The encoded query is at most 16 KiB.

List JSON is an array of metadata objects with `id`, `name`, `source`, and
`source_url`. `source` is the displayed source label, not ownership evidence.
Duplicate names survive. Duplicate IDs fail. Empty results require the known
website marker. Missing structure, challenge pages, and paging fail.
No rules text or per-row detail request is part of list.

Show requires one canonical positive decimal ID that fits `u64`, without
leading zeroes. It reads public configuration, then the fixed authenticated
background collection with `sharingSetting=2`. It checks every record and
source reference before selection. JSON contains `id`, `name`, `source_url`,
`sources`, and the unchanged selected `raw` definition. Unknown raw fields
and source-reference extensions survive. A missing ID means absent from that
complete checked collection. Website and API coverage are not assumed equal.
No full website page or source-book text coverage is claimed.

Both actions support `--output` / `-o` with `json`, `table`, or `tsv` and
`--format` as an alias. List defaults to table; show defaults to labelled text
and also supports Markdown.
`--no-headers` works only with table/TSV. Columns use the JSON field order
above; structured show cells use compact JSON with the shared escaping rules.
Padded tables are preflighted against 8 MiB before output.

Local bounds are 1,000 raw rows/definitions, 1,000 references per definition,
2 MiB for the show collection, 1 MiB for other responses and compact results,
and 30/60 seconds for list/show. The observed 1,160,568-byte collection
exceeded the former 1 MiB cap. A later focused live core check passed.
Show does not truncate, cache content, or invent a server-side ID filter.
Denial, rejected/expired sessions, missing records, invalid input, malformed
data, incomplete results, unsupported operations, and limits remain distinct.
Local input errors exit 2; source/read errors exit 1. Errors leave stdout empty.
Ctrl-C cancels the shared read.

The first-party reader returns definitions directly without the monster access
map. No numeric access code or ownership claim is inferred. Unexpected access
fields are unsupported. Native compatibility, native account acceptance, and
real sharing remain unverified. See the [source contract](api-catalog.md#background-read-contract)
and [matching MCP tools](mcp.md#background_list-and-background_show).

## Monster pages and detail

```text
beyond-gate monster list
beyond-gate monster list --name wolf --cr-max 2 --size-min-id 4 --size-max-id 5 --output json
beyond-gate monster list -n wolf --cr-max 2 --skip 10 --take 10 --format tsv
beyond-gate monster list --homebrew include --name wolf --output json
beyond-gate monster list --homebrew only --name wolf --output json
beyond-gate monster show <id>
```

`list` makes one bearer JSON request to the fixed monster service.
It checks each metadata row and its reported numeric access code before output.
Locked entries remain in the page. No raw content or detail-access grant is returned.
It never retrieves monster website HTML, falls back to HTML, filters locally,
or traverses the catalog. Session validation and exchange can precede the read.
`--name` / `-n` is a literal server-side search, not local filtering.
Names permit at most 256 UTF-8 bytes without padding or control characters.

`--skip` is a `u32` source offset, default 0. `--take` is a `u32` count,
default 10, with a local range of 1-100. These replace `--page`.
The 100-record ceiling is local policy, not a verified upstream maximum.
`--size-min-id` and `--size-max-id` replace arbitrary `--size-id` selections.
Mythic and Partnered Content options are unsupported and explicitly rejected.
The old default exclusion of partnered content no longer applies.
`--homebrew exclude` is the default and keeps official-only results.
Use `--homebrew include` for official and homebrew results together.
Use `--homebrew only` for homebrew-only results. The service applies this
selector before pagination; the CLI does not filter returned rows.
Source filters remain unchanged in all three modes.
The [official client source](api-survey.md#homebrew-monster-query-contract)
establishes these request modes, not live homebrew availability.
Public, private, collected, and shared homebrew coverage remains unverified.

| CLI options | Matching MCP fields | Values |
|-------------|---------------------|--------|
| `--name`, `-n`; `--skip`, `--take` | `name`; `skip`, `take` | Literal text; unsigned offset; count 1-100 |
| `--homebrew` | `homebrew` | `exclude` (default), `include`, or `only` |
| `--cr-min`, `--cr-max` | `cr_min`, `cr_max` | Literal `0`, `1/8`, `1/4`, `1/2`, or integer 1 through 30 |
| `--type-id`, `--subtype-id` | `type_ids`, `subtype_ids` | Service filter IDs |
| `--size-min-id`, `--size-max-id` | `size_min_id`, `size_max_id` | Size bounds: 2 Tiny, 3 Small, 4 Medium, 5 Large, 6 Huge, 7 Gargantuan |
| `--environment-id`, `--alignment-id` | `environment_ids`, `alignment_ids` | Service filter IDs |
| `--sense-id`, `--save-proficiency-id`, `--skill-proficiency-id` | `sense_ids`, `save_proficiency_ids`, `skill_proficiency_ids` | Service filter IDs |
| `--resistance-id`, `--damage-immunity-id`, `--condition-immunity-id`, `--vulnerability-id` | `resistance_ids`, `damage_immunity_ids`, `condition_immunity_ids`, `vulnerability_ids` | Service filter IDs |
| `--language-id`, `--movement-id`, `--tag-id` | `language_ids`, `movement_ids`, `tag_ids` | Service filter IDs |
| `--source-category-id`, `--source-id` | `source_category_ids`, `source_ids` | Service filter IDs, not ownership grants |
| `--armor-class-min`, `--armor-class-max` | `armor_class_min`, `armor_class_max` | Optional nonnegative `u32` bounds |
| `--average-hp-min`, `--average-hp-max` | `average_hp_min`, `average_hp_max` | Optional nonnegative `u32` bounds |
| `--legendary`, `--has-lair` | `legendary`, `has_lair` | Explicit `true` or `false`; omission is unrestricted |

Repeat ID flags for multiple values. MCP uses arrays instead. Each field permits
at most 50 unique positive `u32` IDs; the aggregate limit is 256 IDs.
IDs are filter values, not names or access grants. No website form is retrieved
to validate selected options. CR bounds use literal ratings; the core converts
them to service IDs, including CR 24 to ID 29. Reversed ranges and duplicate
IDs fail. The encoded query is capped at 16 KiB.
See the [JSON query evidence](api-survey.md#json-only-monster-query-contract).

List JSON is `{"entries":[...],"pagination":{"skip":0,"take":10,"total":18,"next_skip":10}}`.
Each entry contains string `id`, `name`, checked `source_url`, readable `access`,
and numeric `access_code` copied from the response.
`access` describes website availability, not native detail authorization:

| Reported code | `access` | Meaning |
|---------------|----------|---------|
| 1, 2, or 3 | `available` | The official monster client permits access; ownership and sharing are not distinguished |
| 4 | `stat_block_locked` | Encounter use can remain available, but the stat block is locked |
| Other | `unknown` | No verified availability label; the numeric code is preserved |

The official client reads legacy status from a separate `isLegacy` field.
No ownership, sharing, or legacy label is inferred from access codes.
Codes must be nonnegative integers within `u64`; code 4 and unverified numeric
codes do not block metadata output. Use `next_skip` with the same filters and `take`
to continue. Null means no next batch. It is not a grant or a stable snapshot.
No continuation is fetched automatically. Duplicate names remain separate IDs.
Tables show only `id`, `name`, `source_url`, `access`, and `access_code`.
TSV repeats `skip`, `take`, `total`, and `next_skip` in each row.
Use JSON or TSV for continuation metadata; table output omits all four pagination fields.
`total` is the service's matching count, not a permitted-record count.
The response must contain the complete requested batch and exact access keys.
Invalid or unrepresentable `u32` pagination fails instead of producing an end marker.
An empty result retains its source metadata, including a nonzero total when
`skip` is beyond the end. No request fills or follows a batch.

`show` makes one fresh selected request. Its JSON adds unchanged `raw`, including
unknown statistics, nested structures, source references, and description
fields. It does not substitute list metadata for detail. Raw fields are data,
not instructions. Missing fields are not invented. No rules year, ownership
label, complete stat-block coverage, or complete source-book text is inferred.
To show a homebrew result, pass its returned `id` to `monster show <id>`.
Show has no homebrew selector. It checks the selected record's fresh access
and identity in the same way as an official record. Homebrew status is not a grant.

By default, after the detail access and identity checks, `show` makes one credential-free
GET to `https://www.dndbeyond.com/api/config/json`. A separate `resolved` block
adds configured names for alignment, CR, size, type, subtypes, environments,
condition immunities, damage adjustments, languages, movements, senses, skills,
saving throws, and ability scores. For example, an ability entry can contain:

```json
{"statId":1,"value":12,"name":"Strength","lookup_status":"resolved"}
```

Scalar references use `id`, `name`, and `lookup_status`. Nested entries retain
their original IDs, values, notes, and extensions. An unknown ID keeps its number
with `name: null` and `lookup_status: "unresolved"`; it is not guessed or dropped.
Absent fields stay absent and null fields stay null. Source IDs, account IDs,
and record identifiers are not mapped. Lookup names do not change access or
calculate combat rules. Each used configuration table and raw reference array
has a local limit of 1,000 entries. Malformed or unavailable configuration fails
the whole detail read without partial output or an automatic raw-only fallback.
List requests do not fetch lookup configuration. Native lookup acceptance
remains unverified.

Use `monster show <id> --raw --format json` as an explicit backup without lookup
mapping. `--raw` skips the public configuration request and omits `resolved`.
It keeps the existing detail envelope, including identity, source URL, access
metadata, and unchanged `raw`. It does not return the bare source object.
Access checks, source validation, and body/result/deadline limits still apply.
The flag also applies when you select another output format. It is not a list
option. Mapping stays enabled when you omit `--raw`.

List defaults to table; show defaults to labelled text and supports Markdown.
Both support `--output` / `-o`
and its `--format` alias, with table, JSON, or TSV. `--no-headers` works only
with table and TSV. Padded tables are capped at 8 MiB; use JSON or TSV if a
table exceeds that bound. Compact core JSON and each source body are capped
at 1 MiB. The whole operation is capped at 30 seconds.

`show` requires a fresh scalar access code of 1 or 2 and preserves that code
in the result. Code 4 returns access denied. Code 3 and other unverified
numeric codes are unsupported. A successful metadata list does not authorize a detail read.
Missing or malformed access codes, malformed fields, duplicate IDs, inconsistent
pagination, and exceeded limits fail. Any invalid row fails the whole page without partial stdout.
HTTP 404 means selected record not found; HTTP 403, rejected sessions, and
expired sessions remain distinct. Syntax and local range errors exit 2 before
session access. Removed flags and MCP fields also fail before session access.
Source response and other operation failures exit 1.
Detail IDs must be positive canonical decimal strings within `u64`, without
leading zeroes, signs, or URLs. No retries, redirects, automatic pagination, source
link fetches, or content cache are added.

See the [matching MCP tools](mcp.md#monster_list-and-monster_show) and
[query and browser evidence](api-survey.md#json-only-monster-query-contract).
Native account acceptance, large batches, complete live filter enforcement,
and owned/shared access remain unverified.

## Class and subclass metadata

```text
beyond-gate class list
beyond-gate class list --name Fighter
beyond-gate class list -n fight --output json
beyond-gate class show 2190879
beyond-gate class show 10
beyond-gate subclass list
beyond-gate subclass list --name Champion
beyond-gate subclass list --class-id 2190879
beyond-gate subclass list --class-id 10 --name Champion --output json
beyond-gate subclass show 7001 --class-id 2190879
beyond-gate subclass show 7001
```

The two Fighter IDs were observed. Subclass `7001` and Champion are illustrative,
not retained live subclass observations. Names find candidates; IDs select records.
`--name` / `-n` uses local case-insensitive substring matching. `fight` and `ght`
both match Fighter. Keep duplicate names. There is no query language, wildcard,
fuzzy search, remote name filter, or implicit current/legacy preference.
Filters must be nonempty, unpadded, control-free, and within 256 UTF-8 bytes.
Class IDs must be positive canonical decimal integers that fit `u64`.

Lists default to table. Show defaults to labelled text and supports Markdown.
Both support `--output` / `-o`,
the `--format` alias, and `table`, `json`, or `tsv`. `--no-headers` is invalid
with JSON. Table/TSV uses identity, name, parent, and source-ID columns.
JSON lists contain `kind`, `id`, `name`, `parent_class_id`, and `source_ids`.
JSON show also contains `is_homebrew`, `slug`, `more_details_url`, and `sources`.
Optional metadata is null when absent. Invalid supplied metadata fails.
The [MCP reference](mcp.md#class_list-and-class_show) gives the shared JSON shape.

Class/subclass tables are limited to 8 MiB (8,388,608 bytes). Before allocating
padded output, the CLI counts escaped UTF-8 cells, character-based column padding,
separators, newlines, and headers when selected. A table above this limit fails
with exit code 1, an explicit stderr diagnostic, and empty stdout. Metadata is
never truncated. Use JSON or TSV for a bounded result that exceeds the table
limit; these formats do not add column padding and keep their existing behavior.

Show is metadata-only. It does not return descriptions, feature text, equipment
text, spell rules, or raw definitions. Unknown source-reference metadata is
preserved in `sources`; arbitrary unknown definition fields are excluded.
This intentionally narrows lossless raw-definition detail to metadata.
Source IDs, names, and `is_homebrew` do not establish year, legacy/current state,
ownership, sharing, or permission to read rules text.

Only subclasses accept `--class-id`. Without it, discovery reads every checked
parent sequentially. Equal subclass IDs under different parents remain distinct.
An unscoped ambiguous show fails and requires a parent. A missing selected parent
fails before any subclass request. No direct detail route or metadata link is fetched.
Results sort by lowercase name, original name, numeric parent, then numeric ID.

Each operation checks public source configuration and fresh protected catalogs.
The global parent cap is 32. The combined raw class/subclass cap is 1,000 before
filtering. Each response is at most 1 MiB; all resource bodies, including
configuration, total at most 8 MiB. Compact canonical JSON results are at most
1 MiB before formatting. The whole operation is at most 120 seconds, including
session waits. There are no retries, redirects, or automatic continuation.
Class/scoped operations can accept more than 32 roots within the raw-record cap.
Conservative maximum explicit HTTP counts, including possible bearer exchanges,
are 3 for class, 5 for scoped subclass, and 67 for global subclass operations.

Empty lists require complete successful discovery. Missing IDs mean absent from
the checked default catalog scope, not globally nonexistent. Denial, session
expiry/rejection, invalid metadata, incomplete discovery, ambiguity, and exceeded
bounds fail without partial results. macOS production session use remains
unsupported. Native compatibility, live global traversal, and real sharing are
unverified. More live account tests require separate approval.

## Species metadata and selected detail

```text
beyond-gate species list
beyond-gate species list --name origin
beyond-gate species list --output json
beyond-gate species show 17
```

List returns an array with `id`, `name`, `source`, `source_url`, and
`is_legacy`. It parses the fixed public page. `--name` / `-n` applies the
[local matching rule](#list-name-filters) to checked card names. No server-side
name query or paging input is inferred. Observed pagination fails; the filter
does not search another page. Show defaults to labelled text and
adds `raw`, which preserves the selected source record and unknown fields.
IDs are positive canonical decimal integers that fit `u64`. List defaults to
a table. Both commands support `--output` / `-o`, the `--format` alias, and
`table`, `json`, or `tsv`. Show also supports text and Markdown.

Show reads the fixed `/character/v5/game-data/races` collection once and
selects an ID from that fresh response. It does not request the displayed
website link. The response must have a successful character-service envelope,
an array `data`, and null `pagination`. Repeated collection IDs require distinct
positive `entityRaceTypeId` values. A selected ID matching multiple records
fails as ambiguous. Missing or malformed page structure, conflicting IDs,
denied reads, unsupported paging, and over-limit results fail without partial
output. The list has a 1,000-entry, 1 MiB, and 30-second limit.
Show has a 1,000-record, 2 MiB collection response, 1 MiB result, and
60-second limit.

Browser evidence confirms the public page structure, not detail access. The
candidate detail route still lacks live response and access evidence. See the
[API survey](api-survey.md#species-and-legacy-race-candidate) and
[matching MCP tools](mcp.md#species_list-and-species_show).

## Authentication commands

Authentication commands never accept credential values as arguments.
Do not use `--auth-key <CobaltSession>`. Argument values can appear in process
listings, shell history, and captured diagnostics. Shell variable expansion does
not remove process-argument exposure. Use hidden input or environment input.

For Windows/Linux reads and validation, source order is explicit `--auth-prompt`,
environment `BEYOND_GATE_COBALT_SESSION`, then saved input. Invalid selected input never falls
back. Process-only use does not open a native store.

Use `beyond-gate --auth-prompt character list` or
`beyond-gate --auth-prompt auth validate` for one hidden-input operation.
Stdin and stderr must be terminals; stdout can be redirected. Escape or Ctrl+C
cancels. Login, import, MCP, setup, status/logout, and completions refuse this
global flag. Use `auth login --prompt` to validate and save hidden input.
Use Ctrl+Shift+V or the terminal's Paste command.
Ctrl+V can send only a shortcut instead of the clipboard text.
Ignoring that shortcut does not paste the value. The terminal must send the text;
Beyond Gate does not read the clipboard directly.
Ctrl+D submits on every platform. Enter and pasted line breaks invalidate the
input without submitting. Invalid input stays hidden until Ctrl+D or cancellation.
Input has a 2,552-byte limit and a five-minute deadline.
Local argument and book selection validation use the same path with or without
the flag. With the flag, they run before the hidden prompt opens.

### auth import

```shell
beyond-gate auth import --prompt
beyond-gate auth import --env
```

These compatibility forms retain their behavior. Prefer `auth login --prompt`
and `auth login --from-env` for supplied-input login.
Select exactly one input. Each command explicitly requests fresh validation and
protected save. `--env` requires the environment variable to be present.
The stored cookie uses the existing versioned envelope; derived bearers remain in
memory. Rejected input never opens storage. Store failures remain explicit;
an unconfirmed started write returns `save_indeterminate` without automatic retry.

### auth login

```shell
beyond-gate auth login
beyond-gate auth login --prompt
beyond-gate auth login --from-env
```

Every login form validates and requests a protected save. Select at most one
method option. Both options are flags; neither accepts a credential value.

| Method | Input and requirements |
|--------|------------------------|
| No option | Existing Windows browser pairing. Environment presence does not change this selection. |
| `--prompt` | Hidden `CobaltSession` input on Windows/Linux. Stdin and stderr must be terminals; stdout can be redirected. Ctrl+D submits; Escape/Ctrl+C cancels. |
| `--from-env` | Reads the fixed `BEYOND_GATE_COBALT_SESSION` variable on Windows/Linux. Requires no terminal or browser. Do not pass a value or variable name after the flag. |

`--prompt` and `--from-env` cannot be combined. Selected input never falls back
to another source or browser pairing. Missing, empty, malformed, or rejected
environment input fails explicitly. Prompt selection ignores environment input.
Supplied-input login uses the same validation, protected-save, cancellation, and
uncertain-write behavior as `auth import`. Validation finishes before storage
opens. A locked or unavailable store remains an error; no plaintext fallback exists.
macOS production reads remain gated.

The global `--auth-prompt` is process-only and is not accepted for login.
`auth login --auth-prompt` exits with code 2 and directs you to `--prompt`.

For browser login on Windows, all three standard streams must be interactive
terminals. Redirected streams fail before runtime, key generation, endpoint
creation, network, or storage.
The command reserves one logon-local pending slot and displays a one-use key on
an owned alternate screen. The pending lifetime is at most five minutes.
Ctrl+C cancels the operation. A second pending login fails with `busy`.

An authorized browser host must prove key possession before cookie authorization.
The terminal display closes after pairing. The shared core then validates the
production-bound cookie and confirms a protected save. Only final browser receipt
confirmation permits a successful command result on stdout. Failure uses stderr
and exit code 1; an unconfirmed started save reports `save_indeterminate`.
Success uses exit code 0 and the fixed text contract:

```text
saved: Beyond Gate session; validation=service_validated; expiry=unknown.
```

The native executable is `beyond-gate-native-host.exe`.
Install it and the manual browser package through the
[explicit setup procedure](authentication.md#use-the-browser-extension).
The command does not open a website or install components automatically.
Approved real Chrome and Edge Dev login, protected save, restart/status, and
logout checks passed. Browser versions and remaining limits are in the
[verification record](testing.md#approved-windows-product-login-verification).
See the [Windows runtime contract](browser-handoff.md#windows-runtime-integration).

macOS and Linux retain the unsupported browser-login error. Use process-only
input or supplied-input login on Linux instead. No password collection or
credential-bearing MCP input is added.
The developer authentication probe is not product login.

### auth install and auth uninstall

Windows host setup requires an explicit stable local installation directory.
That directory must be outside source and `target` trees. Installation requires
`beyond-gate.exe` and `beyond-gate-native-host.exe` there. Windows test archives
include the native host and the separate `beyond-gate-browser.zip`.

Preview the selected browser without writing:

```powershell
beyond-gate auth install edge --directory C:\Tools\BeyondGate --dry-run
beyond-gate auth install chrome --directory C:\Tools\BeyondGate --dry-run
```

Remove `--dry-run` to request confirmation. The command writes a browser-specific
public JSON manifest in that directory. It registers the exact pinned extension
origin in the selected browser's per-user native-host key, in the 32-bit view.
The registry leaf and its default value are created in one Windows transaction.
An existing leaf must match; the command does not overwrite it.

Conflict checks cover user and machine keys in both registry views. Edge checks
its Chromium and Chrome fallback locations too. A foreign path, malformed
manifest, extra registry value, or child key stops setup. Machine-wide and
fallback keys are not modified. A failed operation can leave public setup files
or registrations; inspect the previewed locations before retrying.

Preview removal with the original installation directory:

```powershell
beyond-gate auth uninstall edge --directory C:\Tools\BeyondGate --dry-run
beyond-gate auth uninstall chrome --directory C:\Tools\BeyondGate --dry-run
```

Removal requires confirmation. It removes only matching selected-browser
per-user leaves. Ownership checks and registry deletion share one Windows
transaction. It preserves binaries, other browsers, and machine-wide keys.
It retains a manifest if another checked registration still uses it. Edge can
still use a Chrome fallback after its explicit registration is removed.
A moved installation requires removal with its old directory before registration
of the new one.

Registry entries, manifests, and launch mapping are
[trusted installed configuration](authentication-design.md#browser-login-window).
Setup does not read cookies, make account requests, or access the credential
store. Neither setup nor a preview proves successful browser login.
macOS and Linux setup fail explicitly before filesystem or registry access.

### auth status

```shell
beyond-gate auth status
```

Reports the selected source without upstream validation. With environment input,
it checks local syntax and reports `source=environment; provided-unverified`.
It does not open a store. Without environment input, it checks saved presence.
Use `auth status --stored` to select saved presence explicitly.
Success writes one line with a `source=...;` prefix, a space, and one state:

| State prefix | Meaning |
|--------------|---------|
| `absent:` | No local Beyond Gate session is stored |
| `stored-unverified:` | Local session material exists; upstream usability is not checked and expiry is unknown |
| `provided-unverified:` | Process-only input passed local syntax checks; upstream usability is not checked |

Status does not modify the credential. A locked store or other storage failure
is an error, not an absent session. Storage errors exit with code 1 and use stderr.
This command can trigger an OS access or unlock dialog.

### auth validate

```shell
beyond-gate auth validate
```

On Windows and Linux, uses the selected input and makes one fresh exchange
through the shared core. No credential, URL, or account argument is accepted.
Success writes this JSON object on stdout and exits with code 0:

```json
{"validation":"service_validated","expiry":"unknown","bearer_expiry":"future"}
```

Stored presence or earlier cached evidence cannot substitute for fresh validation.
The result does not establish cookie expiry, content access, or a protected save.
Errors use safe shared categories on stderr with exit code 1 and no result on
stdout. Missing or rejected sessions require new user-controlled input.
Ctrl+C cancels pending validation. macOS retains `unsupported_platform`
for production reads before credential or service access.
See [lifecycle bounds and failures](authentication-design.md#session-lifecycle).

### auth logout

**Warning:** Saved-source logout deletes Beyond Gate's local credential entry.

```shell
beyond-gate auth logout
```

Environment-source logout clears only the current owner's input and cached evidence.
It preserves saved credentials and cannot erase the parent environment.
A new process can receive that value again. It makes no store calls.
Use `auth logout --stored` to select saved deletion explicitly.

Saved-source logout deletes only that entry, without reading its secret. An absent entry
is also success. It writes one text line to stdout and exits with code 0 after
successful deletion or absence. The line states that upstream revocation is not
implemented and the browser session can remain active.

Logout clears its core owner's cached evidence. Other processes detect deletion
at their next protected load; an in-flight request is not recalled.
A started native deletion can finish after a timeout or caller cancellation.
Logout does not log the browser out or revoke the upstream session. It can remove
invalid stored local data. Storage failures exit with code 1 and use stderr.
This command can trigger an OS access or unlock dialog.

Saved-entry status/logout use Windows Credential Manager, macOS login Keychain, or Linux
Secret Service. No plaintext fallback exists. See
[protected-store selection and recovery](authentication-design.md#protected-store-selection-and-recovery)
for the fixed entry identity, backend requirements, and failure recovery.

## Resource commands

All resource reads use fixed origins and the selected process-only or stored session.
Book outline/read also repeat fresh library and page-level access checks.
Character and campaign success outputs are offline-tested. No live character
or campaign acceptance has been run.

### List and show options

`character list`, `character show`, `campaign list`, `campaign show`,
`book list`, and `book outline` share these options:

| Option | Values | Default | Effect |
|--------|--------|---------|--------|
| `-o, --output <FORMAT>` | `table`, `json`, `tsv`; shows also accept `text`, `markdown` | `table` for lists; `text` for shows | Select result presentation |
| `--format <FORMAT>` | Same as `--output` | Same as `--output` | Alias for `--output` |
| `--no-headers` | Flag; no value | Headers included | Omit table headers and underlines or TSV column names |

`--no-headers` outside table or TSV is invalid usage, with exit code 2.
There are no account, URL, or fixture options.

### character list

```text
beyond-gate character list [--name <NAME>] [-o, --output <FORMAT>] [--no-headers]
beyond-gate character list -n hero -o json
```

Lists character summaries. No positional arguments are required.
Table and TSV columns are `id`, `name`, and `source_url`, in that order.
JSON is an array of [character objects](#character-and-campaign-objects), including
the structured `raw` field. Source order is preserved.
`--name` / `-n` uses the [local matching rule](#list-name-filters) on validated
character names. Missing names do not match; raw fields are not searched.

The operation requests the account's default character collection. It accepts
only a complete response with zero offset, a total matching the returned count,
and no more than 100 records. It does not infer or follow pagination.
Invalid options fail with code 2. Session, transport, response, completeness,
and limit failures use code 1 with empty stdout.

### character show

```text
beyond-gate character show <id> [-o, --output <FORMAT>]
```

Requires one character identifier and accepts text, Markdown, table, JSON, or TSV.
The default is labelled text. The JSON success contract is one
[character object](#character-and-campaign-objects), not an array.
It preserves the supplied data without interpreting game rules. A missing
source record returns an explicit error.

Invalid identifiers fail with code 2. Session, transport, and response failures
use code 1.

### campaign list

```text
beyond-gate campaign list [--active-only] [--name <NAME>] [-o, --output <FORMAT>] [--no-headers]
beyond-gate campaign list --active-only -n invented -o json
```

Lists campaigns without loading rosters. `--active-only` selects the active
campaign collection directly; without it, the default user-campaign collection
is used. No positional arguments are required. Table and TSV columns are
`id`, `name`, `source_url`, and
`character_ids`, in that order. JSON is an array of
[campaign objects](#character-and-campaign-objects), including `raw`.
The `character_ids` value is `null` because the list does not load a roster.
`--name` / `-n` uses the [local matching rule](#list-name-filters) on campaign
names after validation. With `--active-only`, it searches only the active
collection. Missing names do not match. No other collection or roster is fetched.

The source response is bounded to 100 records. Invalid options fail with code 2.
Session, transport, malformed-response, and limit failures use code 1 without a
partial successful list.

### campaign show

```text
beyond-gate campaign show <id> [-o, --output <FORMAT>]
```

Requires one campaign identifier and accepts text, Markdown, table, JSON, or TSV.
The default is labelled text. The operation reads the default user-campaign collection,
then requests only the selected campaign's active roster. The success contract
is one
[campaign object](#character-and-campaign-objects), not an array.
The `character_ids` field describes that active roster. `raw` preserves both
the campaign summary and roster response; this does not assert that the roster
is the full campaign membership.

Invalid identifiers fail with code 2. A campaign absent from the returned
collection is an explicit not-found error. Session, transport, and response
failures use code 1.

### book list

```text
beyond-gate book list [--name <NAME>] [--format <FORMAT>] [--no-headers]
beyond-gate book list -n invented -o json
```

Lists Web-catalog book metadata and separate access observations. No positional arguments are
required. Table and TSV columns are `id`, `title`, `access`, and `source_url`, in
that order. JSON is an array of [book objects](#book-objects), including `evidence`.
Catalog visibility and prior purchase or sharing observations do not grant access
to a later read.
`--name` / `-n` uses the [local matching rule](#list-name-filters) on book
titles after complete catalog, configuration, and ownership validation.
Matching entries keep all access observations and evidence. No additional
discovery or book content is fetched.

Windows discovery uses fixed public configuration, source, and ownership GETs without retries or
automatic continuation. The complete operation has a 30-second deadline. Each
response has a 1 MiB cap. The unpaged catalog has a 1,000-record cap; ownership
has a 100-record cap. Raw evidence and output observations each have a 1,000-entry
cap before duplicate removal. `totalCount` must equal the returned collection
size. Known continuation markers, malformed data, conflicting metadata,
ownership IDs absent from public configuration, or exceeded limits fail the entire operation.

Public configuration excludes only the named `Hidden Sources` category.
All raw ownership IDs must match validated public configuration. Configured
ownership-only sources outside the Web catalog do not create entries.
They are not reported as unavailable. Unknown evidence on any source still fails.
Invalid visible title
whitespace is trimmed and collapsed; valid titles remain unchanged.
Empty titles, non-whitespace controls, and invalid links still fail.
Configuration titles and links are not fallback metadata.

Purchase comes only from `ownership[].type: "owned"`; account sharing comes from
`"shared"`. Free and catalog flags are not grants. Missing or empty ownership
remains `unknown`, not `unavailable`. Source attribution uses a validated book
path, or a supplied validated D&D Beyond marketplace URL when the path is absent.
Metadata links are never fetched.

Success returns complete data with code 0. Discovery and session failures use
code 1 and empty stdout. Invalid options use code 2. Ctrl+C cancels the operation.
macOS production session use remains unsupported.
Earlier native CLI acceptance failed `InvalidMetadata`; MCP was skipped.
Later diagnostics validated category selection and title cleanup without broader
URL rules. That mapping is now implemented and checked offline. Fresh native CLI
acceptance passed catalog preparation but failed `UnmatchedOwnership`: ownership
referenced a source absent from the full raw catalog. MCP was skipped.
The user then approved Web-scoped results after a diagnostic classified seven
ownership-only IDs, all present in configuration. Fresh native acceptance passed:
CLI and MCP returned matching metadata and evidence for 169 books, including
36 purchased and 133 unknown. All live scopes are consumed.
Real shared-access observations remain unverified.

### book outline

```text
beyond-gate book outline <book-id> [--format <FORMAT>] [--no-headers]
```

Requires one book identifier. The success contract is a complete outline with at
most 1,000 entries. Table and TSV columns are `id`, `title`, `parent_id`, and
`source_url`, in that order. JSON uses an
[outline envelope](#outline-and-section-objects), not a bare entry array.

Use the numeric book ID returned by `book list`. Windows/Linux reads require fresh
positive library evidence and one checked canonical source page. Unknown access,
unsafe links, unsupported layouts, and malformed sources return no outline.
At most 1,000 raw anchors are allowed before filtering or duplicate-role handling.
The result preserves nested list hierarchy; fragment links otherwise belong to
their chapter. Repeated navigation targets have distinct stable opaque IDs.
Invalid parser input or list options use code 2. Invalid numeric IDs and shared
operation failures use code 1. See [book bounds and continuation](#book-bounds-and-continuation).

### book read

```text
beyond-gate book read <book-id> <section-id> [--continuation <TOKEN>]
```

Requires explicit book and section identifiers. The only action-specific option
is `--continuation`, an optional string. Omit it for an initial read.
The success contract is one JSON
[section object](#outline-and-section-objects) with at most 4,096 UTF-8 text bytes.
There are no format, header, whole-book, or automatic continuation options.

Use a section ID from `book outline`, not a heading label or URL.
Each Windows/Linux read repeats fresh metadata, outline, and selected-page checks.
Native adapter acceptance passed for one selected chapter. Synthetic local
services cover continuation and failure cases; live continuation remains unchecked.
Parser-invalid identifiers, missing arguments, and malformed or oversized input
tokens fail with code 2 before the live operation. Noncanonical book IDs and
invalid opaque section IDs fail with code 1 before credential access.
A syntactically valid token does not enable live access.

In the offline contract, denied or unknown access, unavailable content,
unsupported sections, source failures, invalid metadata, wrong-scope or
invalid-position continuation, and changed sources fail with code 1.
Failure to encode a required output token also fails with code 1, not a result
that hides remaining text.

## Output contracts

Offline checks verify the following output contracts. Examples use invented
data, not live account results. JSON uses standard escaping and preserves
structured values. CLI JSON is pretty-printed with a final newline.

### Character and campaign objects

| Field | JSON type | Included in |
|-------|-----------|-------------|
| `id` | String | Character and campaign |
| `name` | String or `null` | Character and campaign |
| `source_url` | HTTPS URL string or `null` | Character and campaign |
| `character_ids` | Array of strings | Campaign only |
| `raw` | Any supplied JSON value, including `null` | Character and campaign |

Lists return arrays. Show commands return one object with the same fields.
`raw` retains the entire supplied JSON value, including unknown nested fields.
It is not a quoted JSON string. Optional metadata is `null`, not invented from an
identifier. Campaign associations are not resolved or rewritten.

### Book objects

| Field | JSON type | Meaning |
|-------|-----------|---------|
| `id` | String | Opaque book identifier |
| `title` | String | Book metadata, not content |
| `access` | String | Summary label from the observations below |
| `source_url` | HTTPS URL string | Book attribution |
| `evidence` | Array of objects | Separate catalog, purchase, and sharing observations |

Access labels are `purchased`, `shared`, `purchased_and_shared`, `unavailable`,
and `unknown`. A purchase or sharing grant can remain valid in one observation
even if a separate context denies access. Without a grant, catalog-only or unknown
evidence prevents an `unavailable` summary.

| Evidence `kind` | Other fields |
|-----------------|--------------|
| `catalog_only` | None |
| `purchased` | `state`: `granted`, `unavailable`, or `unknown` |
| `shared_with_account` | `state`: `granted`, `unavailable`, or `unknown`; no context identifier |
| `shared` | `context_id`: string; `state`: `granted`, `unavailable`, or `unknown` |

These fields describe supplied observations. They are not permanent permissions.

### Outline and section objects

An outline contains `book_id` (string), `source_url` (HTTPS URL string), and
`entries` (array). Each entry has these fields:

| Field | JSON type | Meaning |
|-------|-----------|---------|
| `id` | String | Section identifier |
| `title` | String | Navigation title |
| `parent_id` | String or `null` | Parent entry; `null` for a root |
| `source_url` | HTTPS URL string | Entry attribution |

Entries retain source order; a parent can appear later in the array.
A section result has these fields:

| Field | JSON type | Meaning |
|-------|-----------|---------|
| `book_id` | String | Selected book |
| `section_id` | String | Selected section |
| `source_url` | HTTPS URL string | Section attribution |
| `text` | String | One bounded chunk of original text |
| `next_cursor` | String or `null` | Explicit continuation token, or end |
| `is_complete` | Boolean | `true` when no text remains |
| `max_text_bytes` | Integer, `4096` | Text-byte cap, not total JSON size |

### Table and TSV rules

Table output aligns columns with spaces and adds an underline below each column
header. TSV separates cells with tabs and uses
one physical line per row. Both include headers unless `--no-headers` is set.
Both escape cell contents:

| Original value | Cell representation |
|----------------|---------------------|
| Backslash | `\\` |
| Tab | `\t` |
| Newline | `\n` |
| Carriage return | `\r` |
| Other control character | `\u{hex}`, such as `\u{1b}` |

Missing optional metadata becomes an empty cell. `character_ids` is compact JSON
inside one escaped cell. Undo cell escaping before parsing that cell as JSON.
JSON output instead keeps original values with standard JSON escaping.
There is no automatic color or terminal-dependent format change.
No rows or fields are silently truncated.

Empty JSON lists are `[]`. Empty outlines retain `book_id`, `source_url`, and
`"entries": []`. Empty tables contain headers and underlines. Empty TSV results
contain only headers. Both emit no bytes when
`--no-headers` is set. Operation failures are not empty successful results.

### Book bounds and continuation

Every live outline, section, and explicit continuation checks fresh positive
library evidence and current canonical cookie-page structure. Unknown or
catalog-only evidence cannot enable a read, including public/free-looking sources.
The same session identity must supply metadata and content. A session change
returns `session_changed`; retry the operation. Neither prior results nor tokens grant access.
See the [page-level contract](architecture.md#live-book-reads) for supported scope.

Outlines allow at most 1,000 raw entries, including duplicates. Section output
contains at most 4,096 UTF-8 text bytes. This cap excludes JSON escaping, source
attribution, and continuation bytes. It is not a whole-response or source-memory
limit. HTML conversion preserves meaningful text, headings, lists, tables, and
sidebars with deterministic whitespace. Chunking preserves those normalized bytes.
A chunk can end before the cap to preserve a UTF-8 boundary or a complete line.

A nonterminal result has a string `next_cursor` and `is_complete: false`.
Request the next chunk explicitly with the same book and section identifiers:

```text
beyond-gate book read <book-id> <section-id> --continuation <returned-token>
```

This is syntax, not a successful live-read example. The CLI never follows a token
automatically. At the end, including an empty section, `next_cursor` is `null` and
`is_complete` is `true`. There is no bulk export or book-content cache.

Treat tokens as opaque. The current wire format uses a `bg1.` prefix and URL-safe,
unpadded base64 containing strict JSON metadata. The complete token is limited
to 16,384 encoded bytes (16 KiB), including the prefix. It contains book and
section identity, revision, source URL, and byte position, not text or credentials.
It is not encrypted, signed, or an access grant.

Parsing rejects invalid encoding, versions, fields, and metadata without echoing
the token. Source-dependent checks reject wrong scope, changed revision or URL,
and invalid byte positions after fresh access is checked. A token never selects
a URL to fetch. An oversized required output token is an explicit failure.

## Local MCP commands

### mcp start

```shell
beyond-gate mcp start
```

Starts the sibling `beyond-gate-mcp` executable directly, without a shell.
No positional arguments or action-specific flags are accepted. Install both
native binaries in the same directory; Windows uses `.exe` filenames.
The command inherits stdin, stdout, and stderr and passes through the server's
exit status. A missing companion or launch failure produces a diagnostic on
stderr and code 1.

The server waits for MCP protocol messages. It is not an interactive terminal
prompt. During serving, stdout contains protocol messages only. See
[startup and lifecycle](mcp.md#startup-and-lifecycle) for direct startup,
initialization, and transport closure.

### mcp install

**Warning:** Without `--dry-run`, confirmation permits changes to user-level
client settings. Review the proposed entry before answering.

```text
beyond-gate mcp install <client> [--dry-run]
```

Requires one client value from this table:

| `client` | Command required on `PATH` | User-level settings |
|----------|----------------------------|---------------------|
| `vscode` | `code` | Copilot Global: `mcp-config.json` under `COPILOT_HOME`, otherwise `~/.copilot` |
| `claude-code` | `claude` | `~/.claude.json` |
| `copilot-cli` | `copilot` | `mcp-config.json` under `COPILOT_HOME`, otherwise `~/.copilot` |

`~` means the current user's home directory. An explicitly empty `COPILOT_HOME`
is an error, not a request for the default. VS Code and Copilot CLI share this
configuration. Project settings are not changed.

The optional `--dry-run` flag defaults to off. It previews without a prompt or
write. It still requires the companion binary, selected client, and valid
existing settings. To preview, for example:

```shell
beyond-gate mcp install vscode --dry-run
```

The installer registers `mcpServers.beyond-gate` with the absolute sibling MCP
executable path and `args: []`. VS Code and Copilot CLI also receive
`type: "local"`. It stores no credentials or remote URL.

For a new entry, stdout shows the target path and proposed entry. Without
`--dry-run`, the prompt is `Apply this change? [y/N]`. Only `y` or `yes`, after
trimming whitespace and ignoring case, permits a write. Any other response,
including empty input or EOF, cancels successfully with no settings change.
There is no `--yes` flag.

An identical existing entry is a successful no-op, without a prompt.
A different entry with the same name is a conflict, not an overwrite.
The installer preserves unrelated JSON values and checks settings again after
confirmation. Missing settings can be created. Malformed JSON, a non-object root
or `mcpServers` value, unresolved paths, a missing client or companion, permission
failures, and input/output failures are explicit errors with code 1.
Preview, cancellation, repeat installation, and successful registration use code 0.
Invalid client names or options use code 2.

Registration does not enable live reads. For discovery and removal, see
[client registration](mcp.md#client-registration).

## completions

```text
beyond-gate completions <shell>
```

Requires one of `bash`, `elvish`, `fish`, `powershell`, or `zsh`.
No action-specific options are accepted. The command writes a completion script
to stdout and exits with code 0. A missing or unknown shell is usage error 2.
Output failures use code 1.

Scripts come from the same clap definition as parsing and help. They contain
commands and options, not dynamic account identifiers. Generation does not access
credentials or the network.

For Bash with bash-completion installed:

```bash
mkdir -p "$HOME/.local/share/bash-completion/completions"
beyond-gate completions bash > "$HOME/.local/share/bash-completion/completions/beyond-gate"
```

For PowerShell 7:

```powershell
$completionDirectory = Split-Path -Parent $PROFILE
New-Item -ItemType Directory -Force -Path $completionDirectory | Out-Null
$completionPath = Join-Path $completionDirectory 'beyond-gate-completions.ps1'
beyond-gate completions powershell | Set-Content -LiteralPath $completionPath -Encoding utf8
. $completionPath
```

Review the generated script before adding this line to the PowerShell profile
for later sessions:

```powershell
. (Join-Path (Split-Path -Parent $PROFILE) 'beyond-gate-completions.ps1')
```

## Exit codes and streams

| Exit code | Meaning |
|-----------|---------|
| `0` | Successful command, help, version, or canceled/no-op installation |
| `1` | Operation, storage, unsupported live operation, serialization, or output failure |
| `2` | Invalid usage, including malformed or oversized input continuation |

`mcp start` passes through the child process status rather than replacing it with
these adapter codes.

Result data, local session messages, completion scripts, and installer previews
and prompts go to stdout. Diagnostics go to stderr. During MCP serving, stdout
is reserved for protocol messages. Resource operations validate and serialize
before writing results, but a stream failure can leave partially written bytes.
Output failures, including a failed diagnostic write, do not report success.

Offline operation errors preserve distinctions such as denied access, unknown
access, rejected sessions, malformed sources, and invalid continuation.
A rejected session does not prove expiry. Browser login remains unavailable;
never supply a password, cookie, or token as a workaround.

## Spell pages and selected HTML

```shell
beyond-gate spell list --output json
beyond-gate spell list --class-id 17 --class-id 18 --level 0 --level 9 -o json
beyond-gate spell list --class-id 17 --class-id 18 --level 0 --level 9 --page 2 -o json
beyond-gate spell show 900001-invented-spell
beyond-gate spell show 900001-invented-spell --output json
beyond-gate spell show 900001-invented-spell --include-raw-html --output json
beyond-gate spell show 900001-invented-spell --output markdown
beyond-gate spell show 900001-invented-spell --output html --html-field source_url
```

These IDs and names are synthetic. Use page 2 only if `pagination.next_page`
returns 2. Repeat the same filters when requesting another page.
Show requires the complete `slug` from a list row: the numeric-ID/slug
key from a website link, not the numeric `id` alone. Bare IDs, names, URLs,
escapes, and padded text fail before session access.
The key permits at most 256 ASCII bytes.

Spell errors distinguish browser challenges, missing supported detail containers,
and active or protected markup inside selected content. These failures return no
spell content. The command does not bypass a challenge or relax an access check.

| CLI flag | MCP field | Website control |
|----------|-----------|-----------------|
| `--name`, `-n` | `name` | `filter-search` |
| `--page` | `page` | `page` |
| `--class-id` | `class_ids` | `filter-class` |
| `--level` | `levels` | `filter-level` |
| `--school-id` | `school_ids` | `filter-school` |
| `--casting-time-id` | `casting_time_ids` | `filter-casting-time` |
| `--attack-type-id` | `attack_type_ids` | `filter-attack-type` |
| `--save-id` | `save_ids` | `filter-save-required` |
| `--damage-type-id` | `damage_type_ids` | `filter-damage-type` |
| `--condition-id` | `condition_ids` | `filter-condition` |
| `--tag-id` | `tag_ids` | `filter-tags` |
| `--source-id` | `source_ids` | `filter-source` |
| `--source-category-id` | `source_category_ids` | `filter-source-category` |
| `--verbal` | `verbal` | `filter-verbal` |
| `--somatic` | `somatic` | `filter-somatic` |
| `--material` | `material` | `filter-material` |
| `--concentration` | `concentration` | `filter-concentration` |
| `--ritual` | `ritual` | `filter-ritual` |
| `--partnered-content` | `partnered_content` | `filter-partnered-content` |

Repeat option flags for distinct IDs. Current and legacy class IDs stay distinct.
Levels are 0 through 9; zero means cantrips. Schools use option IDs 3 through 10.
Each other option filter allows at most 50 unique positive IDs. All option
filters together allow at most 256 IDs. The returned GET form must contain each
requested option and must echo consistent selections. IDs are not access grants.
Name allows 256 UTF-8 bytes. Page is a positive `u32`, default 1.
Encoded queries allow at most 16 KiB.

Boolean flags take `true` or `false`. Omission leaves that restriction unset.
The website uses `1`/`2` for concentration and `t`/`f` for other booleans.
Partnered content takes `no` (default), `any`, or `yes`.

List JSON returns `entries` and `pagination` with `page` and `next_page`.
Each entry contains `id`, `slug`, `name`, `level`, `school`, and `source_url`.
Website order is preserved. Table and TSV add page fields to each row.
The explicit empty marker returns no entries, not an error. Missing or
conflicting rows and paging fail the whole page. There is no automatic
continuation, selected-detail fan-out, or class/level API scan.

Show defaults to labelled text, with the selected HTML converted to readable text.
Explicit JSON returns `id`, `slug`, `name`, `source_url`, and `raw`.
Full source HTML is omitted by default in text, JSON, table, TSV, and Markdown
record fields. Add `--include-raw-html` to include `raw_html`.
It contains the actual HTML string, not a second converted description.
Text output applies terminal-safe escaping; JSON preserves the HTML string.
`raw` is a structured projection from HTML, not an upstream JSON response.
Its `level`, `casting_time`, `range_area`, `components`, `duration`, `school`,
`attack_save`, and `damage_effect` fields retain displayed values as strings.
It also contains `description_html` (the description's inner HTML),
`available_for` (displayed class text), and `source` (displayed attribution).
No rules, units, class IDs, ownership, or access codes are inferred.
Text output labels these fields and converts the description locally.
Only checked spell and item `raw.description_html` fields use this conversion.
Character and campaign extension strings stay inert, including HTML-named fields.
Text escapes terminal controls; Markdown also escapes markup in those strings.
Table and TSV include the complete `raw` object as one cell.
Explicit Markdown converts that same selected subtree locally. Explicit HTML
returns only that subtree with a final newline. No additional page read is added.
Only the checked `detail-content` subtree is serialized. Unknown elements and
stat fields survive. Serialization can normalize HTML.
One exact `cobaltVcmList` registration script is excluded from all spell output
as page bookkeeping. Its fixed content type and selected spell ID must match.
It must have no external source; duplicate or modified scripts still fail.
The registration never grants access and is never executed.
Treat `raw_html` and `raw.description_html` as untrusted text.
Do not execute them, render them as trusted HTML,
log it, or cache it. Unexpected scripts, forms, and account/comment containers
inside that subtree fail the operation. Surrounding page chrome is not copied.

Spell and monster commands share list/show organization, output flags and
defaults, structured JSON, bounded results, and explicit errors. Spell lists
keep website `page`/`next_page`; monster `--skip`/`--take` are not spell flags.
Spell show keeps the complete key rather than a numeric-only selector.
Spells have no monster access codes or lookup configuration request.
There is no spell `--raw` flag: unlike monster show, nothing needs to be skipped.
Use `spell list --help` and `spell show --help` for filter meanings and examples.

Both operations validate the session and selected response on every call.
They permit one cookie-only HTML read and at most one session exchange within
30 seconds. Limits are 100 raw listing rows, 1 MiB per response, 1 MiB compact
JSON, and the existing 8 MiB table presentation cap. Excess output fails; fields
are not truncated. HTTP 403 is denied, HTTP 401 is rejected rather than proven
expired, and HTTP 404 on detail means missing. Unsupported access structures
return no content. Monster access codes do not apply.

The user confirmed one native selected spell read after the registration correction.
Browser structure checks are not broader native acceptance. Native cookie
compatibility, denied HTML, ownership, sharing, and unchecked filter combinations
remain unverified. See the [spell source contract](api-catalog.md#spell-read-contract)
and [MCP tools](mcp.md#spell_list-and-spell_show).

## Contract sources

The reference follows the [clap definition](../src/beyond-gate-cli/src/command.rs),
[runner](../src/beyond-gate-cli/src/lib.rs),
[serializers](../src/beyond-gate-cli/src/output.rs), and
[registration code](../src/beyond-gate-cli/src/mcp.rs).
The [CLI process tests](../src/beyond-gate-cli/tests/cli.rs) and
[synthetic adapter tests](../src/beyond-gate-cli/tests/adapter_process.rs)
check help, usage, output, errors, and explicit continuation without live accounts.
