# Known limitations and remaining work

The migration is incomplete. The workspace contains coded-core, a CLI/headless executable, Ratatui/Crossterm TUI and native desktop candidate. Historical macOS arm64 release builds and release-binary PTY workflows passed at their recorded checkpoints; current release validation remains open. Detailed TUI and desktop functional/visual parity remains incomplete. No complete native visual/accessibility gate, installer, cross-platform runtime, live authenticated completion test or original-versus-Rust application performance comparison has passed.

## Packaging and platform gates

- Distribution scripts and six-target manual CI template are prepared under ProjectRust; no repository-root CI activation, dispatch, commit, push or publication occurred. See ../PACKAGING.md for commands and separate compile/run/install statuses.
- macOS DMG generation stops before archive creation because dispatch 0.2.0 has no full license notice in its published archive or recorded upstream revision. Upstream issue https://github.com/SSheldon/rust-dispatch/issues/18 confirms the missing-text report; no authoritative replacement notice was found. Do not fabricate one or mark packaging successful.
- Windows ia32 check was actually attempted and failed in aws-lc-sys because the host lacks the Windows SDK windows.h header. The i686 Rust std was installed for that check and later removed to recover space; reinstall it when an SDK is available. The std component alone does not resolve the SDK/linker requirement. Windows x64/ia32 compilation, static CRT behavior, NSIS compilation/install/uninstall and process cancellation still require the Windows runner.
- Current Windows/Linux Cargo notice collections cover 324 packages per Windows target and 405 Linux x64 / 404 Linux arm64 packages (glob-platform-notices.json). This is not platform compilation proof. Linux native dependency licenses still require review after bundling. The local Docker daemon is unavailable. macOS x64 release compilation, 59 tests, 17 PTY checks and native welcome/folder dialog now pass under Rosetta; a native Intel machine remains untested.
- New icons reuse the original SVG. Windows release GUI sets windows_subsystem=windows and the native viewport loads the PNG icon; actual Windows behavior remains unverified.
- Project key basename rules now match 14 original Node examples for each platform, including drive paths, UNC, Unicode and literal dot components. Both algorithms are tested on macOS; this does not establish actual Windows filesystem compatibility.

## Core gaps requiring follow-up

- Context preparation now passes 200 executed original-source comparisons and
  120 retention cases. Ownership changes reduce measured median peak RSS by
  61.14% in the isolated 60x512KiB test workload (three fresh processes per state;
  test profile). This is a before/after Rust core result. Full application and
  original/Rust release performance remain NOT_MEASURED. Oversized last-pair
  source semantics remain; leading orphan retention and zero-count behavior are
  explicit defect repairs/regressions. See ../PERFORMANCE.md and
  context-memory-comparison.json. Other-target execution remains open.


- OpenRouter discovery/cache and all frontend wiring now have eight passing HTTP/cache/worker tests, four mappings executed from the original source, native/TUI picker evidence and a credential-free public catalog lookup returning 473 models. Authenticated live completion/chat remains unverified. Static catalog retains 25 providers and 81 models.
- Configuration schema/merge now matches 184 executed original cases, including integral floats/exponents, unknown nested nulls, custom mode defaults and numeric bounds. Raw unknown fields survive settings writes and invalid known fields cannot replace the prior document. JSON integer values use original binary64 rounding. Rust counters support positive integral binary64 values below 2^64; the original accepts larger values such as 1e20, which remain an explicit unsupported range. Full original diagnostic formatting, further multi-layer edge cases and other-platform execution remain open (checkpoint-config-schema.json).
- Path checks reject known traversal/symlink escapes and dangling links, but concurrent symlink substitution between check/open is not proven safe. Review a capability-based or handle-based strategy before security completion.
- Rust String cannot represent lone UTF-16 surrogates. Original JS truncation can split a surrogate; current title/text helpers replace such an edge with U+FFFD. Record/test this difference rather than claim exact parity.
- Twenty sequential cross-process checks now pass against unchanged TypeScript and real Rust stores: Unicode paths/messages, tool payloads, timestamps/title/parent/usage inheritance, Rust-created forks, list/latest order, corrupt/temp files and deletion. Two atomic-write recovery tests preserve the previous target and remove temporary files after partial serialization or failed replacement. This is host store-layer evidence; frontend resume, abrupt power loss/disk failure, ancestor symlink races, future/unknown schema fields and other OS filesystems still need coverage. See session-cross-process.json and session_recovery.rs.
- Complete prompt comparisons now cover 14 executed original filesystem cases and 10 controlled source Git outcomes. Native Unix release matches Node on this host; Windows uses the safe Microsoft windows-version API, but Windows compilation/runtime remain unverified. Escaping instruction symlinks are intentionally rejected. Check/open races, lone UTF-16 surrogate boundaries, pathological invalid-byte Git output at the capture limit and broader environment/platform coverage remain open. The shared ECMAScript whitespace helper is applied to prompt/TUI paths; other trim call sites still require audit.
- Glob now has 112 complete source cases on full/portable host fixtures, including UTF-16 ordering/wildcards, extglobs, ranges, hidden paths, ignore rules, explicit inside links and the result cap. One repeated-leading-./ defect is repaired explicitly. Compile/expansion/backtracking limits are documented in checkpoint-glob.json and MIGRATION_PROGRESS.md. This does not prove every fast-glob dialect edge or other-platform runtime. Directory list locale collation still differs in implementation (Node localeCompare versus raw Rust filename comparison); grep fallback ordering, UTF-16 regex behavior and global resource/time limits need further source comparison. ECMAScript grep regex uses regress; timeout during one pathological regex match still needs review.
- Provider contract tests use local HTTP servers. Real keys/endpoints, TLS failures and live-provider behavior remain unverified. SSE frames/tool arguments have new explicit safety caps, which must be documented as security differences.
- Shell tests cover Unix process groups, bounded output, cancellation and timeout. Windows taskkill path has not been executed.

## Host resources

Current glob checkpoint passes full-workspace all-target/all-feature check
and warnings-denied Clippy after reclaiming unused generated Cargo variants
identified from current default/all-feature/desktop artifact inventories. Build,
115/116 tests, 88 PTY checks and 132 resume assertions pass. Earlier disk-blocked
checkpoints retain their historical scope; their failure is not the current
Clippy result (checkpoint-glob.json). Current release/platform/package/
native/security/data/application-performance requirements remain open.


The historical config checkpoint passed 102 default / 103 all-feature tests, default
workspace build and core all-target warnings-denied Clippy. Current CLI and
37+20+31 PTY checks pass on one final binary. Full workspace GUI Clippy/check
and minimum-OS/current release/native/platform/package/security/performance
gates remain open. Closed owned native fixtures were losslessly archived; use
restore_fixture_binaries.py before rerunning their old paths. See
checkpoint-config-schema.json and config-schema-owned-cleanup.json.


The earlier composer checkpoint passed 95 default / 96 all-feature workspace tests,
default desktop build, five new widget regressions and real native Enter/Shift/
Cmd/Ctrl/completion checks. The current Clippy attempts all stopped with ENOSPC
in dependency metadata, including one serial retry. Completed owned metadata
was removed; linked libraries, current binaries, original dependencies and user
files were retained. Current Clippy/all-target check remains an open validation
gate, not a successful check (checkpoint-desktop-composer.json).


A full-debug dependency test build filled the disk. Only newly generated target artifacts were cleaned, and the newly downloaded duplicate Rust toolchain was uninstalled. The project now uses the preexisting stable toolchain (currently 1.97.1) and debug=0/incremental=false for dev/test. Builds recovered successfully. Available disk space remains limited; monitor before adding native GUI/release artifacts. Do not delete user files or original dependencies.

## Compatibility decisions

Production uses existing data locations with one version writing at a time. Existing source defects and README discrepancies remain documented in ORIGINAL_PROJECT_ANALYSIS.md; implement intended functional workflows and document differences. No original files were modified.

## Native desktop candidate checkpoint

- Desktop slash completion now matches 86 executed original query cases and all
  11 source choices/order. Unicode token replacement repairs the source append
  defect. Escape/reopen and last-choice paths pass widget tests; native Unicode
  Tab, Escape/reopen, Enter and AX order pass. Native last-choice navigation is
  unconfirmed after computer-use tool failure and an AX timeout; the app was not
  established to be hung. Only the exact owned test process was stopped. Full
  dropdown geometry, history/focus and other-platform behavior remain open
  (checkpoint-desktop-completion.json).


- The x64 release native welcome window and native folder dialog were actually
  exercised under Rosetta using a distinct signed local test bundle and isolated
  CODED_HOME. This is startup/dialog evidence only. Welcome Settings was subsequently repaired: a new x64 native test passed
  Ctrl/Command+, access, Escape, theme save/reload and restart persistence with no
  workspace. Cmd+Q process exit was verified without a follow-up app snapshot,
  which can relaunch an app. Geometry now uses cached outer bounds and an
  on_exit save; native resize/restart remains unverified. This is not a complete GUI gate.

- Optimized dev builds produce a valid Mach-O arm64 executable. Earlier corrupt artifact was rejected and replaced.
- The black EFRAME_SCREENSHOT_TO image was a capture-order problem. Optional `capture` feature now uses egui's pre-swap screenshot callback and saves real viewport pixels; evidence: rust-welcome-preswap.png and rust-welcome-layout.png. It is development instrumentation, not a production feature.
- Native CUA AX inspection works when the test .app contains an actual executable path (hardlink). The previous symlink-target harness timed out. The existing unrelated Electron Coded app remains unchanged.
- Actual isolated runtime passed folder selection, HTTP SSE Unicode chat, write_file, Ctrl+C mid-stream cancellation, run_command permission/allow-once, autosave, clear and session reopen. See docs/evidence/native-runtime-smoke.json for precise scope.
- The missing first-modal children were repaired by explicit dialog name, measured bounds and modal metadata. Earlier capture-enabled native testing exposed provider fields on first open and passed keyboard tab switching/focus wrap; current settings/permission semantic regressions pass. Full screen-reader and other modal-state coverage remain open.
- An earlier isolated Desktop-path test stalled in PreferenceStore::load → fs::read → open; its cause remains unconfirmed. A fresh /private/tmp fixture now passes default native startup, first Settings, Light theme and stable outer-bound Quit/relaunch without permission changes. See checkpoint-native-fresh.json and native-fresh-window-roundtrip.json. This does not prove every data path or maximize/fullscreen state.
- The early UI gate remains incomplete: full original screenshot comparison, scrolling/focus/resize, all theme states and full accessibility remain. Triple-click assistant selection is visibly observed; exact Unicode copy/paste now passes after explicitly focusing the composer. AX selectText and AX composer click alone were insufficient in this harness. Current default native Allow Once/Deny, mid-SSE Ctrl+C and post-process-restart session/tool/usage restoration pass; native-fresh-saved.json verifies the isolated saved payload.
- Welcome action-row height was fixed so Quick Start remains visible. Installed native UI/mono fonts are loaded without redistribution, and variable font weight supports bold on macOS. Windows/Linux font loading paths have not been executed.
- Settings and permission dialogs now use true egui Modal backdrops. Complete modal/accessibility/focus parity is still under test.
- Window dimensions now preserve original Electron outer-bound semantics. Startup subtracts measured chrome to size the egui content area, and each frame caches geometry for on_exit (including Quit without Close). Synthetic roundtrip/shutdown tests and default native stable-bounds Quit/restart pass; arbitrary resize, maximized/fullscreen/multi-monitor and Windows/Linux checks remain open. Minimized/unknown geometry preserves prior bounds.
- Test .app is a development harness, not a distribution package. LaunchServices caches LSEnvironment, so changing its Info.plist environment does not reliably redirect an already registered app; test-data/desktop-home remained the actual isolated data directory for this smoke run.

## CLI/TUI checkpoint

- `coded` implements actual help/version/init/models/doctor, headless text/NDJSON, stdin routing, signal cancellation and interactive TUI. Twenty original-source/Rust headless runs pass 132 checks for explicit/latest/continue, override/precedence and missing/corrupt/invalid/empty fallback. Rust preserves history and cumulative usage that the original headless route discards; this is an intentional defect repair. Interactive startup/resume and other OS checks remain separate.
- Native PTY evidence covers streaming, permission/allow, cancellation, autosave/clear/resume, help/mode/theme, editing, 120×36 → 78×24 resize and normal/SIGTERM restoration. It does not prove complete TUI visual/interaction parity.
- TUI work remains: complete original card/sidebar/layout comparison and item-scrolling rules, full Markdown language/token/color equivalence, full original Ink screen comparison and completion error/platform edge coverage, onboarding/auth recovery polish, complete original status/sidebar frame and color equivalence, exhaustive keybindings/focus and complete original editor/dangerous-confirmation frame and platform testing. Existing connected UI code is not a substitute for these remaining requirements.
- Model discovery now uses one shared-core owned worker per frontend: one running request, one replaceable pending request and one retained response. Refresh cancels old work and generation checks reject obsolete results. Cache is retained across refreshes, capped at 16 endpoint/auth scopes and 16 MiB response bodies. Cancellation takes precedence over stale fallback. Controlled burst/cache/cancel tests pass; broader platform shutdown remains unverified.
- System metrics are read from sysinfo and sampled every two seconds. Unsupported/error metric states and Windows/Linux semantics need review; never infer platform verification from the macOS values.
- `doctor` reports Rust native runtime instead of Node.js because Node is no longer required. Piped stdin is capped at 32 MiB for resource safety. These intentional runtime/security differences are documented.
- Source Ink alternateScreen=false was verified from its actual installed renderer defaults. Rust now uses the normal buffer and restores raw/cursor/paste state. Earlier alternate-buffer smoke evidence was superseded by rust-tui-pty.json normal-buffer checks.

## Command search checkpoint

The TUI retains source-derived metadata/ranking and five-entry recency, with
2,025 ordered Fuse-oracle results. Adaptive palette columns, centered window,
category/theme colors, result count, hints and zero-result view now have 800
source-formula cases, 13 routing cases and rendered-buffer tests. File catalog,
mentions and ten-line previews match executed fast-glob/Node fixtures. The
actual CLI passes 28 PTY checks, including preview selection, eighth-file
visibility, completion without submission and the 74-column argument boundary.

F044 remains IN_PROGRESS for full original Ink frame comparison, filesystem
permission/error edge behavior and Windows/Linux verification. Preview reads
are intentionally capped at 64 KiB; safe display removes control characters
and expands tabs. Cache keys include workspace/query/candidate. Stable
symlink/escape checks do not establish check/open race safety, and synchronous
preview reads can still wait on slow filesystems. These remain security and
performance gates, not completion claims.

## Model discovery compatibility decisions

Original metadata precedence/order/duplicate behavior is preserved, including zero/null/fallback cases from an executed original oracle. Cache scoping was deliberately tightened from the original process-global catalog to endpoint plus process-local authentication fingerprint, preventing one configured server/key's catalog being reused for another. Invalid entries and oversized bodies are rejected instead of trusting unchecked JSON; list operations retain the original static fallback on errors. The public catalog check sends no key or user workspace data, and exercises no paid completion endpoint.

## TUI Markdown checkpoint

The connected parser/render cache now supports original fences, inline styles,
headings, rules, quotes, tasks and bounded tables. Source parser/inline/wrap
oracles and actual 31-check PTY pass at the current checkpoint. This does not
prove full original Ink frame/color parity. Embedded pure Rust grammars resolve
79 of 191 original language names, leaving 112 unsupported. Those languages
retain plain code; exact lexer/color equivalence remains open even for known
names. Highlight styling is skipped above 256 KiB per block or 16 KiB per line.
Tables intentionally use terminal cell widths rather than JS UTF-16 lengths.

Current workspace evidence is 76 default/77 all-feature tests. Earlier release,
Rosetta and native checks remain tied to their historical hashes; no current
release/platform/native success follows from the current debug PTY result.

## TUI usage checkpoint

Source-derived cost/token/sparkline/context calculations and UTF-16 throughput
are now connected, with 79 default/80 all-feature tests and 37 real PTY checks.
F051 still requires full original status/sidebar frame/color and other OS
comparison. Cost rates intentionally mirror the original estimate table; they
are not refreshed provider quotes or billing records. Stream throughput is an
approximation from UTF-16 output growth. Per-turn history is process-local;
only cumulative provider totals are restored from session data, as in source.
Counters above JavaScript's exact integer range retain Rust u64 safety with
saturating additions; arbitrary cross-language large-integer parity is not
claimed. Existing current-release/native/package/security gates remain open.

## TUI permission checkpoint

Normal Enter/e/Ctrl+E and dangerous Ctrl+C routing, 12-unit typed confirmation,
per-request reset, source diff navigation/numbering/pairing/emphasis and Turkish
localization are implemented. 120 source scenarios / 653 intermediate states
and 20 actual permission/editor PTY checks pass; the general 37 checks remain
green. Source PageDown's bounded extra-window offset is retained. The prompt
reserves controls on short screens and limits expanded content to available
space; full original long expanded diff interaction/frame parity is open.

Source arbitrary Unicode/lone-surrogate handling, huge malformed hunk numbers,
all modifier/paste combinations and other OS behavior remain separate checks.
Windows original editor invocation uses a shell; the current Rust invocation
still needs platform-specific review/verification. Current tests use an actual
isolated Unix editor and cannot establish Windows behavior. F046 stays open.

## TUI transcript checkpoint

Chronological cards, clocks, actual tool summary/stats/duration, compact/verbose
output and numbered/emphasized diffs are implemented. Four source/card tests and
16 real transcript PTY checks pass at the 86-default/87-all-feature checkpoint;
general 37 and permission 20 checks remain green on the same binary. Full Ink
frame/item-windowing, notice tones, auth/config recovery hints, all running/
focus states and other OS behavior remain open. Resumed metadata is preserved
as an intentional repair; missing message times still show source local-now.
Unicode lone-surrogate truncation and arbitrary Number.toString edges are not
claimed equivalent from the selected fixtures. At that preceding checkpoint rendering walked the full history; the newer
window checkpoint below supersedes that implementation gap.

An ENOSPC linker log exposed preexisting aws-lc assembly object deployment
warnings: objects tagged macOS 27 were linked with minimum macOS 11. Host success
does not establish older macOS compatibility. Inspect native build/deployment
configuration and verify the actual supported minimum; warnings were not
suppressed. Current release/minimum-OS/platform/package evidence remains open.

## TUI item-window checkpoint

Source height/window/tail calculations now match 80/1,008/168 original cases;
only selected cards are formatted. Real transcript/window PTY passes 25 checks,
including page/control three-item steps, source empty overscroll, resize reset,
slash retention and prompt reset. Current totals are 88 default/89 all-feature
workspace tests; general 37 and permission 20 checks remain green on the same
final CLI. F042/F047 still require complete source frames, pane/composer/sidebar
geometry and large-item overflow comparison. The current renderer tail-clips
selected content while keeping navigation hints visible; this has not been
proved identical to original Ink overflow. Other OS and measured performance
requirements remain open. The whole migration is incomplete.

## TUI geometry/composer checkpoint

Source sizing intent matches 2,160 executed cases. Actual 31-check transcript/
geometry PTY plus general 37/permission 20 checks pass at the 90-default /
91-all-feature checkpoint. Sidebar 36+1 sizing, cursor-independent multiline
height, footer/caret viewport, modal hiding and short completion are connected.
Physical fitting deliberately keeps terminal bounds/input access when source
requested dimensions cannot fit. Exact source overflow/full frame behavior,
eight-line buildDisplay versus bounded input viewport, complex soft-wrap/
grapheme cursor, sidebar content/priority and all other OS states remain open.
This checkpoint does not close the native or full UI/performance/release gates.
