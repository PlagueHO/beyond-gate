# Beyond Gate - agent operations

## Commands

Run from the repository root with PowerShell 7 and the repository-selected Rust toolchain.
**On Windows, use this wrapper for every Cargo invocation.**
It loads **Visual Studio 2022 Build Tools** and runs Cargo in the same process.
Do not select the newest Visual Studio automatically or add machine-specific linker paths.
Separate shell calls do not retain the developer environment.

```powershell
pwsh -NoProfile -File .\scripts\cargo.ps1 build --workspace --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 fmt --all -- --check
pwsh -NoProfile -File .\scripts\cargo.ps1 clippy --workspace --all-targets --locked -- -D warnings
pwsh -NoProfile -File .\scripts\cargo.ps1 test --workspace --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 test --workspace --doc --locked
pwsh -NoProfile -File .\scripts\cargo.ps1 doc --workspace --no-deps --document-private-items --locked
```

For Markdown changes, run the shared style and offline file/anchor checks:

```powershell
pwsh -NoProfile -File .\scripts\check-docs.ps1
```

Install missing tools with [Markdown setup](CONTRIBUTING.md#markdown-and-local-links).
Do not replace local checks with network link checks.

| Task | Commands and requirements |
|------|---------------------------|
| Native or container setup | [Development setup](CONTRIBUTING.md#local-development), [runtime image](docs/development.md#local-runtime-container) |
| Focused CLI/MCP process tests | [Workspace checks](CONTRIBUTING.md#workspace-checks) |
| Offline validation, tasks, CLI/MCP launch | [Task index](docs/development.md#developer-task-index), [native execution](docs/development.md#native-build-and-run) |
| Pester setup and credential-free contracts | [Manual capability suite](CONTRIBUTING.md#manual-capability-suite) |
| Rust advisory/license checks and exceptions | [Dependency policy](CONTRIBUTING.md#rust-dependency-advisory-and-license-checks) |
| Site tools, themes, Pages checks and limits | [Site development](docs/development.md#documentation-site), [deployment](docs/development.md#pages-validation-and-deployment) |

## Layout

| Path | Responsibility |
|------|----------------|
| `src/beyond-gate-core` | Sessions, HTTP policy, shared bounded reads, and record assembly |
| `src/beyond-gate-cli` | clap commands, output, completions, local MCP setup, and process tests |
| `src/beyond-gate-mcp` | rmcp stdio server, read tools, and protocol process tests |
| `docs` | User guides, design contracts, research, testing, and roadmap |
| `scripts` | Development setup, offline checks, and opt-in live suites |
| `.github/workflows` | CI, native packaging, and documentation deployment |
| `.devcontainer`, `.vscode` | Portable development setup and manual tasks |

## Change checklist

1. Read the issue and [development policy](docs/roadmap.md#development-policy-and-technical-status).
2. Read the affected contract below before changing its implementation.
3. Keep the current boundary unless the issue explicitly changes it.
4. Change the smallest responsible crate; add offline tests for affected behavior.
5. Update usage, design decisions, and `CHANGELOG.md` as needed.
6. Run relevant checks and report failures or checks that could not run.

| Contract or evidence | Required reference |
|----------------------|--------------------|
| Shared reads, resource limits, access, and parser exceptions | [Architecture](docs/architecture.md) |
| Selectors, filters, output, continuation | [CLI](docs/cli.md), [MCP](docs/mcp.md) |
| Source-specific details and retained native acceptance | [API survey](docs/api-survey.md) |
| Session selection, protected storage, and platform limits | [Authentication design](docs/authentication-design.md) |
| Synthetic versus live evidence and acceptance limits | [Testing](docs/testing.md), [Support](docs/support.md) |

## CI pipeline

- **Build, fmt, clippy, tests, doctests, and rustdoc must pass on Linux, macOS, and Windows.**
- **Missing public Rust documentation fails compilation; clippy and rustdoc warnings fail CI.**
- CI checks synthetic browser/process flows, the offline Pester harness, and runtime containers.
- **Markdown style and offline file/anchor checks must pass.**
- Documentation CI builds the site and five themes; PR runs cannot deploy.
- Deploy only checked current default-branch output through the existing Pages workflow.
- Dependency CI checks the full graph with the pinned advisory/license policy and failure tests.
- See [packaging checks and release limits](CONTRIBUTING.md#packaging-and-future-releases).

## Conventions

| Concern | Rule |
|---------|------|
| Workspace metadata | Inherit package version, edition, license, and lints; commit `Cargo.lock` |
| Files | UTF-8, LF, final newline; follow EditorConfig and rustfmt |
| Changelog | Use Keep a Changelog categories under `Unreleased` |

## Permission boundaries

- Local source edits and offline checks are normal development work.
- Get explicit approval before credential access or live account tests, including ignored tests.
- Define hosts, operations, request budgets, stop conditions, and cleanup before each live scope.
- Follow [approved live input](docs/testing.md#shared-input-for-approved-live-suites).
- Prior acceptance does not authorize another live read. Stop and report an access denial.
- Get explicit approval for releases, crate publication, and repository policy changes.
- Do not merge a PR without an explicit request.
- Do not publish the site as part of checks.
- Use [owner review](MAINTAINERS.md) and [private vulnerability reports](SECURITY.md).

Use the PR template and focused commits.
See [.github/copilot-instructions.md](.github/copilot-instructions.md) for authoring rules.
