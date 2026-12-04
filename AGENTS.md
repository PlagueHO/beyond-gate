# Beyond Gate - agent operations

## Commands

Use the repository-selected Rust toolchain. Cargo installs its declared dependencies.
Keep `Cargo.lock` committed.

On Windows, load **Visual Studio 2022 Build Tools**, not the newest Visual Studio
installation. Use PowerShell 7 and the wrapper for each Cargo invocation:

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 test --workspace --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 clippy --workspace --all-targets --locked -- -D warnings
```

On Windows, run every Cargo command below through the wrapper as shown above.
It loads `Launch-VsDevShell.ps1` with `-Arch amd64 -HostArch amd64 -SkipAutomaticLocation`
and runs Cargo in the same process. Separate tool calls do not share environment
changes. Do not use unrestricted `vswhere -latest` or machine-specific linker paths. See
[Contributing](CONTRIBUTING.md#windows-build-environment) for direct setup and
[Copilot App tasks](CONTRIBUTING.md#github-copilot-app-tasks) for manual tasks.

```powershell
pwsh -NoProfile -File ./scripts/cargo.ps1 build --workspace --locked
pwsh -NoProfile -File ./scripts/cargo.ps1 fmt --all -- --check
pwsh -NoProfile -File ./scripts/cargo.ps1 clippy --workspace --all-targets --locked -- -D warnings
pwsh -NoProfile -File ./scripts/cargo.ps1 test --workspace --locked
pwsh -NoProfile -File ./scripts/cargo.ps1 test --workspace --doc --locked
pwsh -NoProfile -File ./scripts/cargo.ps1 doc --workspace --no-deps --document-private-items --locked
```

The wrapper sets `RUSTDOCFLAGS` to `-D warnings`; set it yourself for direct documentation builds.
VS Code and Copilot App tasks use these same commands. See
[developer setup](CONTRIBUTING.md#local-development) for native and container setup.
PowerShell 7 is needed for the development scripts on all platforms.
Task names use matching subject-first labels in both editors.
See the [task index](docs/development.md#developer-task-index).
Use `scripts/run.ps1 cli` or `scripts/run.ps1 mcp` for build-before-run execution.
The helper keeps build diagnostics off product stdout and preserves product streams.
Use `scripts/test-developer-workflow.ps1` for offline native launch and task checks.
`scripts/validate-workspace.ps1` stops on the first failed ordinary workspace check.
The root Dockerfile is a separate local runtime image, not the development container.
Build it with `docker build --tag beyond-gate:local .`, then run
`scripts/test-runtime-container.ps1` with a running Linux Docker engine.
Docker checks disable network access and do not access account credentials.
Do not add a TTY or background detachment to a client-owned MCP stdio command.
Do not add application data-folder configuration or credential-store mounts.

The end-to-end Pester suite requires PowerShell 7.4 or later and Pester 6.2.0.
Run `pwsh -NoProfile -File .\scripts\install-test-tools.ps1` for pinned setup.
Run `pwsh -NoProfile -File .\scripts\test-e2e-harness.ps1` for synthetic checks.
The separate `scripts\test-live-api.ps1` suite uses real public and protected API
requests through the production library reader. Review its scope in `docs\testing.md`.
It requires `-ApproveLive` and process-only input. Do not run it during offline checks.
The separate `scripts\test-live-entities.ps1` checks a list and one selected detail
for each of 12 implemented families. It requires local selection JSON and separate
`-ApproveLive` approval. Its full scope has a 74-attempt maximum and stops on failure.
See `docs\testing.md`; do not run either live suite during offline validation.
Before an approved live test session, open an interactive PowerShell 7 terminal.
Ask the user once for `CobaltSession` with `Read-Host -MaskInput`.
Assign the result directly to `$env:BEYOND_GATE_COBALT_SESSION` in that terminal.
Run each approved live suite from the same terminal with `-UseEnvironment`.
Reuse the value for that session so the user does not enter it for each suite.
Use `try`/`finally` to remove the process variable after success, failure, or
cancellation. Never print or save the value, put it in commands or chat, or set
it in user-wide or machine-wide environment storage.
This input does not replace separate approval for each live scope.
Offline Pester checks must not prompt for or use a real session value.
Run `pwsh -NoProfile -File .\scripts\start-live-e2e.ps1 -Selection contracts`
for built CLI/MCP checks without live or native credentials.
For focused process checks, use:

```powershell
pwsh -NoProfile -File ./scripts/cargo.ps1 test -p beyond-gate-cli --test cli --locked
pwsh -NoProfile -File ./scripts/cargo.ps1 test -p beyond-gate-cli --test adapter_process --locked
pwsh -NoProfile -File ./scripts/cargo.ps1 test -p beyond-gate-mcp --test cli --locked
```

For Markdown changes, install the pinned development tool once and run both
style and offline local-link checks:

```powershell
pwsh -NoProfile -File .\scripts\install-doc-tools.ps1
pwsh -NoProfile -File .\scripts\check-docs.ps1
```

The shared rumdl configuration includes root guidance, `docs`, and Markdown
templates under `.github`. Do not replace local checks with network link checks.

For Rust dependency changes, use the pinned advisory and license policy:

```powershell
pwsh -NoProfile -File .\scripts\install-dependency-tools.ps1
pwsh -NoProfile -File .\scripts\check-dependencies.ps1
pwsh -NoProfile -File .\scripts\check-dependencies.ps1 -Offline
pwsh -NoProfile -File .\scripts\test-dependency-checks.ps1
```

Normal checks refresh RustSec. Offline checks require cached dependencies and
advisory data no more than seven days old. Both use `deny.toml` for all targets,
features, build dependencies, and test dependencies.
See [dependency checks](CONTRIBUTING.md#rust-dependency-advisory-and-license-checks)
for the current blocking advisories and exception rules.
Do not suppress failures without explicit approval.
Use [SECURITY.md](SECURITY.md) for private vulnerability reporting.

For the documentation website, use Node.js 24 or 26 and the pnpm version pinned
in `docs/package.json`. These are development tools, not product runtimes.
Install with `pnpm --dir docs install --frozen-lockfile`.
Run `pnpm --dir docs build` and `pnpm --dir docs test`.
Browser checks need installed Chrome or Edge, or `CHROME_PATH`.
See [site development](docs/development.md#documentation-site) for preview commands
and the separate five-theme comparison build. Do not publish the site as part of checks.
The [documentation website](https://danielscottraynsford.com/beyond-gate/) passed
automatic and manual deployment acceptance. Keep `/beyond-gate/` and the configured domain.
See [Pages deployment](docs/development.md#pages-validation-and-deployment) for
manual runs, recovery, and acceptance limits.
Check deployment refusal cases with
`node --test .\docs\tests\pages-deployment.test.mjs`.

## Layout

| Path | Responsibility |
|------|----------------|
| `src/beyond-gate-core` | Local sessions, offline HTTP policy, record assembly, and bounded book reads |
| `src/beyond-gate-cli` | CLI parsing, output, completions, local MCP start/install, and process tests |
| `src/beyond-gate-mcp` | Local rmcp stdio server, read tools, and protocol process tests |
| `docs` | Architecture, login design, and linked roadmap |
| `scripts` | Cargo environment setup, documentation checks, and offline package checks |
| `.github/workflows` | Checks and native binary packaging |
| `.devcontainer`, `.vscode` | Portable development environment and manual editor tasks |

Follow the [roadmap's development policy](docs/roadmap.md#development-policy-and-technical-status).
The historical permission stop gate is removed; live features still need technical contracts.

## Change checklist

1. Read the relevant design document and implementation issue.
2. Keep the current implementation boundary unless the issue changes it.
3. Change the smallest responsible crate.
4. Add offline tests for affected behavior.
5. Update usage, design decisions, and `CHANGELOG.md` as needed.
6. Run the checks above for Rust changes; check documentation-only changes against repository evidence.
7. Report checks that could not run.

Use CLI `tests/cli.rs` for exit codes and output streams, CLI
`tests/adapter_process.rs` for synthetic successful output and continuation, and
MCP `tests/cli.rs` for protocol checks. Parser-only tests do not replace them.

## CI pipeline

- **Rust checks** run on Linux, macOS, and Windows.
- **Formatting, clippy, tests, doctests, rustdoc, and build must pass.**
- **Missing public documentation fails compilation; unsafe code is forbidden.**
- Review checks useful documentation for private functions; rustc does not enforce it.
- Release packaging uses the same checks before optimized builds on fixed native runners.
- Packaging checks checksums, archive contents, extracted binaries, and rejection cases.
- Manual packaging uploads artifacts only; a version tag can create a draft release.
- No workflow publishes Cargo crates.
- Documentation CI runs pinned rumdl style and offline file/anchor checks.
- Documentation PR builds are read-only and cannot deploy. Successful current
  default-branch push or manual runs deploy only checked production output.
  The Pages job uses narrow permissions, the existing environment, serialized
  deployment, and a fresh default-branch SHA check. Automatic and manual live acceptance passed.
- Copilot setup applies to GitHub Actions sessions, not desktop or cloud sandboxes.
- Rust dependency CI uses the same pinned checker, full-graph policy, and
  controlled failure tests as local checks. Existing CodeQL and secret scanning
  remain separate and unchanged.

## Conventions

| Concern | Rule |
|---------|------|
| Workspace metadata | Inherit package version, edition, license, and lints |
| Files | UTF-8, LF, final newline; use EditorConfig and rustfmt |
| Changes | Keep each commit focused; use the PR template |
| Changelog | Use Keep a Changelog categories under `Unreleased` |

## Permission boundaries

- Local source edits and offline checks are normal development work.
- Get explicit approval before live account tests or credential access.
- Do not enable the ignored live authentication test during offline checks.
- Define hosts, operations, request budgets, stop conditions, and cleanup before live tests.
- Get explicit approval before releases, crate publication, or repository policy changes.
- Do not merge a PR without an explicit request.
- Stop and report an access denial; do not bypass it.
- See [MAINTAINERS.md](MAINTAINERS.md) for ownership and dependency/release review.

See [.github/copilot-instructions.md](.github/copilot-instructions.md) for authoring rules.
