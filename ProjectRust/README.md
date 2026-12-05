# Coded Rust

Latest host checkpoint: 115 default / 116 all-feature tests pass. Glob discovery
now covers 112 original-source patterns on full and portable host fixtures,
including UTF-16 wildcards/sorting, hidden paths, extglobs, ranges and the
200-result cap. Resource and workspace-escape tests pass; repeated-leading-./
normalization is an explicit source defect repair. Final validation and runtime
scope: docs/evidence/checkpoint-glob.json. The portable fixture does not establish
Windows execution. Older checkpoint counts below retain historical scope.

All-Rust reimplementation of the original Coded core, command line, terminal UI and native desktop. **Migration is incomplete.** The CLI and TUI now run against the shared core; a native desktop candidate also builds and has isolated runtime evidence. Complete visual/interaction parity, release packages and cross-platform verification remain open. See [progress](docs/migration/MIGRATION_PROGRESS.md), [phase gates](docs/migration/IMPLEMENTATION_PLAN.md) and [limitations](docs/migration/KNOWN_LIMITATIONS.md).

## Architecture and implemented scope

- `coded-core`: configuration/catalog, compatible JSON sessions, permissions, OpenAI-compatible/Anthropic/Gemini HTTP streams, seven filesystem/shell tools, agent loop, cancellation and bounded frontend worker.
- `coded-cli`: `coded` binary; help/version/init/models/doctor, piped input, text/NDJSON headless output, resume routing and Ratatui/Crossterm TUI using the same worker. Unicode editor, command/provider/model/mode/session overlays, permissions, actual project/resource data and theme persistence are connected. Detailed TUI parity remains in progress.
- `coded-desktop`: egui/eframe native candidate with actual chat/tool/permission/cancel/session workflows and global settings before workspace selection. Ctrl/Command+, access and saved Light theme restart were exercised; its early UI gate remains incomplete. No JavaScript frontend is retained in the Rust application.

## Prerequisites

Stable Rust (currently validated with 1.97.1), Cargo and a native C compiler for TLS dependencies. A Unicode-capable interactive terminal is needed for TUI mode. GUI builds also require the platform's normal window/OpenGL libraries. The current validated host is macOS arm64; other targets require their own CI/runtime/installer evidence.

Node/pnpm are used only for comparison against the unchanged original source. Python is used only for development evidence scripts. Neither is a Rust application runtime dependency.

## Build and run

Run these commands in `ProjectRust/`:

```sh
cargo build -p coded-cli --bin coded
./target/debug/coded --help
./target/debug/coded doctor
./target/debug/coded models
./target/debug/coded
./target/debug/coded -p "explain this repository"
cat file.txt | ./target/debug/coded --json -p "review this"
```

For isolated development, select a separate data directory and workspace:

```sh
CODED_HOME="$PWD/test-data/development-home" ./target/debug/coded --cwd /path/to/test-workspace
CODED_HOME="$PWD/test-data/development-home" cargo run -p coded-desktop
```

Optional native screenshot instrumentation uses egui's pre-swap callback and closes the test window after capture:

```sh
CODED_HOME="$PWD/test-data/capture-home" CODED_CAPTURE_TO="$PWD/docs/evidence/capture.png" cargo run -p coded-desktop --features capture
```

The desktop candidate is not a distribution package. The default EFRAME_SCREENSHOT_TO helper produced black captures on this host; use the optional capture feature for evidence. With the capture feature, CODED_AX_TRACE_TO can optionally write dialog semantic metadata inside an explicitly supplied CODED_HOME. Input values are excluded and Unix output permissions are 0600; default builds ignore these instrumentation flags.

## Configuration and existing data

Production defaults to the original `~/.coded` directory, including JSON session files. `CODED_HOME` selects another directory. Configuration retains original precedence: defaults, global `config.json`, workspace `.coded/config.json`, `CODED_CONFIG`, caller overrides, and supported model/theme/provider environment variables. `coded init` creates a project configuration without overwriting an existing file.

Configure a provider through the TUI `/providers` overlay or an original-compatible configuration/environment variable such as `ANTHROPIC_API_KEY`. Local providers require explicit connection/enablement. `--model provider/model`, `--mode`, `--resume [id]` and `--continue` retain their command syntax. Global updates preserve unrelated JSON fields and restrict credential-file permissions on Unix.

Only one original/Rust version should write the shared production data at a time. No automatic concurrent-writer coordination with the unmodified old application is claimed. Development tests use temporary or explicit isolated directories; no production data is migrated or modified. Existing confirmed defects/security weaknesses are documented instead of copied. Keep an independent backup before switching production versions. Twenty original/Rust subprocess checks now pass for the session store, and two atomic-write recovery failures are covered. Frontend resume, power-loss/disk failure, schema edges and other OS filesystem checks remain open.

## Verification

Agent context preparation matches 200 original-source cases and 120 retention
cases. Initial history is moved into its active owner; discarded unchanged
messages are borrowed during context selection. The isolated 60x512KiB workload
showed a 61.14% median peak RSS reduction in three fresh process samples per state
under the same test profile. See [performance evidence](docs/PERFORMANCE.md) for
raw runs and scope. Full original/Rust application performance remains NOT_MEASURED.


```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
python3 scripts/verify_tui_pty.py
python3 scripts/verify_permission_pty.py
python3 scripts/verify_transcript_pty.py
cargo build --workspace --examples --locked
python3 scripts/verify_session_interop.py
python3 scripts/verify_original.py
```

The preceding context checkpoint passed 104 default / 105 all-feature workspace tests and the rebuilt desktop executable. Caret-aware desktop completion matches 86 executed source cases, retains the 11 original choices and repairs partial-token insertion. Unicode Tab, Escape/reopen and Enter insertion pass in the native bundle; last-choice native navigation remains unconfirmed after computer-use failure (docs/evidence/checkpoint-desktop-completion.json). Five desktop widget regressions cover Enter at an interior Unicode caret, Shift+Enter, Ctrl/Cmd+Enter, executed original handler actions and completion focus. The actual new default native bundle also passed interior-caret /usage submission, Shift+Enter insertion, Cmd/Ctrl+Enter append and completion without submission. Current full-workspace all-target/all-feature check and Clippy pass with warnings denied after Cargo cache recovery. Configuration now matches 184 executed source schema cases and four actual CLI cases, with atomic raw-settings preservation and documented u64 counter bounds (docs/evidence/checkpoint-config-schema.json); earlier 90/91 validation belongs to the preceding TUI checkpoint.

The current CLI passes 37 general, 20 permission/editor and 31 transcript/geometry PTY checks; immutable current reports are in docs/evidence/config-schema-pty-results.json. It covers source-derived command search, bounded file previews, Markdown parsing/wrapping, usage, chronological tool cards and three-item transcript scrolling. Syntax name coverage remains 79/191; full language/color/Ink-frame parity is incomplete. See docs/evidence/checkpoint-tui-geometry.json for exact hashes and scope.

Current default native testing passes first Settings fields, Light theme/restart, stable outer bounds across Quit/relaunch, Unicode SSE and clipboard, Allow Once/Deny, mid-stream cancellation and persisted tool/session/usage restoration. See docs/evidence/checkpoint-native-fresh.json. The earlier isolated Desktop-path preference-open stall remains unexplained; it did not reproduce with the fresh /private/tmp fixture. Full native visual/focus/accessibility/resize and other-platform parity remain incomplete.

The earlier platform checkpoint passed release builds and the same 59 tests for macOS arm64 and x64 (x64 under Rosetta), plus 17-check release PTY smoke on both targets. Those reports precede the welcome-settings change. The newer x64 release feature build passed; full release tests after the change hit ENOSPC and are not counted as successful. Default workspace tests pass with less temporary space. Native Intel hardware, installers and Windows/Linux runtime checks remain open.

To regenerate original comparison fixtures from the parent workspace:

```sh
TSX_DISABLE_CACHE=1 packages/cli/node_modules/.bin/tsx ProjectRust/scripts/original-fixtures.ts
```

## Packaging and platform CI

The local packager, per-user NSIS definition, AppImage definition, native icon assets, archive/install verifiers and six-target manual CI template are prepared. See [packaging instructions and exact platform evidence](docs/PACKAGING.md). CI activation requires a later repository-root change; the template inside ProjectRust is not an executed workflow. macOS packaging currently stops at the missing upstream `dispatch 0.2.0` license notice. No installer, signing/notarization trust or cross-platform runtime success is claimed.

## Troubleshooting and remaining delivery work

- Auth errors: use `/providers`, check provider environment variables and run `coded doctor`; secrets must not be pasted into logs.
- Noninteractive output: use `-p`, `--json` or piped stdin; a plain `coded` invocation without a terminal exits with a usage error.
- Piped input has a documented 32 MiB safety cap. Tool/SSE/output limits are also bounded; see migration limitations for source differences.
- Limited disk: dev/test profiles disable debug symbols and incremental builds. Clean only this project's generated `target/` when necessary; preserve user files and original dependencies.
- Distribution/deployment remains unfinished: macOS arm64/x64 DMG, Windows x64/ia32 NSIS and Linux x64/arm64 AppImage remain in scope. Build/run/install results must be distinguished. No support, signing or performance-improvement claim is made without corresponding evidence.

All new implementation and tracking files stay under `ProjectRust/`. Original source files, including their preexisting uncommitted changes, remain unchanged. No commit, push or publication has been performed.
