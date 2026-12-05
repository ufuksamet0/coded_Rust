# Testing strategy

## File glob discovery — latest checkpoint

From ProjectRust, execute TSX_DISABLE_CACHE=1
../packages/cli/node_modules/.bin/tsx scripts/original-glob-fixtures.ts, then
cargo test --workspace --test glob. The unchanged source tool produces 112
complete outputs for full and portable fixtures. Both datasets run on this
host (224 comparisons); portable means Windows-safe names/no links, not Windows
execution. Absolute workspace text is the only output normalization. One
repeated-leading-./ defect uses an explicit normalized-source counterfactual;
all other cases compare original outputs directly. Source hashes are embedded.

Four integration tests cover full/portable comparisons, actual registry resource
errors/cancellation, and parent/absolute/explicit-link escape refusal while a
test-owned sibling stays unchanged. Two unit tests check source slash normalization (eight cases), compile limits and
checked extreme integer ranges. The corpus includes UTF-16 ?/classes, real
supplementary PUA names, numeric steps/padding, nested extglobs, hidden paths,
ignore rules, explicit inside links, subroots, and 205 matches against the
200-result display cap. No production user data or provider requests are used.

python3 scripts/verify_glob_cli.py additionally executes all 112 full-fixture
patterns through the actual production CLI, NDJSON, shared Agent, loopback
OpenAI tool calls and feedback (224 HTTP requests). Complete content, metadata,
error flags and final lifecycle are asserted; no authenticated remote provider
is involved. Evidence: glob-cli-results.json.

115 default / 116 all-feature tests pass at this checkpoint; final command
logs, binary hashes and scope are in checkpoint-glob.json. Initial failures
are retained in glob-before.log, glob-expanded.log and glob-candidate.log.
Full platform, native visual, filesystem races and application performance
gates remain open. Earlier checkpoint sections retain historical scope.

## Complete system prompt comparison — preceding checkpoint

From ProjectRust, run TSX_DISABLE_CACHE=1
../packages/cli/node_modules/.bin/tsx scripts/original-prompt-fixtures.ts.
The unchanged source generates 14 complete filesystem prompt cases and 10
controlled Git result cases without production data or provider requests.
Rust integration compares entire prompt bodies, normalizing only dynamic
workspace/platform/shell/date/Git environment fields. Native Node release is
also asserted separately when the fixture host OS/architecture matches.
Coverage includes BOM/NEL whitespace, invalid UTF-8, instruction order/limits,
raw-name sorting before directory decoration, 40 entries and Unicode/symlinks.
Rust intentionally rejects an escaping instruction link; its safe expectation
is explicit. Unix link cases are skipped on non-Unix hosts.

Three unit tests cover source Git success/failure/CRLF/20-line rules, exact
1MiB/overflow bounds and Windows version formatting. A second integration
test launches its own child with HOME/USERPROFILE/HOMEDRIVE/HOMEPATH removed;
fixed relative instructions still load. No process-global environment mutation
or application unsafe code was introduced. Windows API source review and host
formatter tests do not establish actual Windows compilation/runtime parity.

Latest suites pass 109 default / 110 all-feature tests; the one ignored memory
workload belongs to the preceding measured checkpoint. Same-binary runtime
reports: prompt-pty-results.json (37+20+31 checks) and
prompt-cli-resume-results.json (132 assertions / 20 original/Rust runs).
See checkpoint-prompt.json for final build/check/Clippy results and failures.


## Agent context budgeting and memory — preceding checkpoint

TSX_DISABLE_CACHE=1 ../packages/cli/node_modules/.bin/tsx scripts/original-context-fixtures.ts
runs from ProjectRust and produces 200 preparation / 120 retention source cases.
Two routine tests compare complete decoded messages, original-history immutability
and usage. Intentional zero-count/leading-orphan repairs are explicit. The memory
workload is ignored in routine CI and was explicitly passed in three fresh host
processes per implementation state via measure_context_memory.py. Raw metrics,
hashes and scope are in ../PERFORMANCE.md and context-memory-comparison.json.

Current workspace passes 104 default / 105 all-feature tests, build, full
all-target/all-feature check and warnings-denied Clippy, fmt, 37+20+31 PTY checks
and 132 headless resume assertions across 20 original/Rust runs. Immutable reports
are context-pty-results.json and context-cli-resume-results.json. All reports share
the final CLI hash; checkpoint-context-budget.json records their source scope.
Old counts below are historical. Current release/native/platform/security/data/
complete-application performance gates remain open.


## Configuration schema — latest checkpoint

node scripts/original-config-validation.mjs executes only the unchanged source
Zod schema and merge function, without user file/environment loading. The
corrected baseline exposed 20 real mismatches; all 184 cases now match. Three
new tests cover schema/default merge, atomic settings preservation/failure and
binary64/representability boundaries. Counters are u64 across target widths;
source-valid values at/above 2^64 remain an explicit unsupported range.

Current validation passes 102 default / 103 all-feature workspace tests, default
workspace build, fmt and core all-target Clippy with warnings denied. The actual
CLI passes four isolated config/doctor cases and 37+20+31 PTY checks on one final
binary. See checkpoint-config-schema.json, config-cli.json and immutable
config-schema-pty-results.json. Full workspace GUI Clippy and diagnostic text/
aggregation, multi-layer/platform edge coverage remain open.

Closed native fixture binaries were losslessly archived to recover validation
space. Run python3 scripts/restore_fixture_binaries.py to list paths; pass one
exact listed path to restore its original bytes/mode/mtime before rerunning an
old native fixture or verify_native_fresh_saved.py. Current root binaries and
native release baselines were retained. Archive SHA/size roundtrips were checked
before removal. config-schema-owned-cleanup.json records exact recovery scope.


## Desktop slash completion — latest checkpoint

Execute node scripts/original-desktop-completion-fixtures.mjs from ProjectRust
to regenerate 86 query/caret cases from unchanged InputArea.tsx and three
observations of its insertion defect. completion.rs matches query choices/order;
its deliberate partial-token repair is separately tested against stated outputs.
Actual egui tests verify preserved Unicode suffix/caret, Escape/edit reopening and
11-choice keyboard navigation. Current workspace passes 99 default / 100
all-feature tests, desktop 13 and default desktop build. Native partial flow
passes Unicode Tab, Escape/reopen, Enter insertion and 11 source AX choices.
The native last-choice attempt remains unconfirmed after computer-use failure;
see checkpoint-desktop-completion.json for exact hashes, cleanup and scope.
Current Clippy/all-target check still requires sufficient disk; historical
counts/checks below retain their own source/binary scope.


## Desktop composer Enter routing — latest checkpoint

Five real egui widget regressions pass. Initial corrected harness reproduced
plain Enter inserting a newline at an interior Unicode caret and missing
Ctrl/Cmd+Enter append. Shift+Enter already worked. Six cases execute the unchanged
original InputArea handler (original-desktop-enter.json); browser default
behavior is explicitly outside that source oracle's scope.

The routing now precedes TextEdit editing. Submission keeps the exact prompt,
Shift+Enter edits at the caret, Ctrl/Cmd+Enter appends one newline, and completion
keyboard actions require input focus. Composer editing is disabled under overlays.
Current workspace tests pass 95 default / 96 all-feature tests; desktop tests pass 9. Real native
new-binary keyboard checks pass /usage from an interior caret, Unicode Shift,
Cmd/Ctrl newline and completion without command submission. Native tests used a
fresh isolated home with no provider key or external chat. Checkpoint hashes,
Clippy is blocked by ENOSPC in dependency metadata; logs and exact scope are in
checkpoint-desktop-composer.json. Historical test counts below apply to their own
source/binary checkpoint and do not establish complete native parity.

## TUI geometry/composer checkpoint

Current host validation passes 90 default / 91 all-feature tests, workspace
build, all-target/all-feature check and warnings-denied Clippy, fmt and Python
syntax. The same actual CLI passes 37 general, 20 permission/editor and 31
transcript/geometry PTY checks. checkpoint-tui-geometry.json has final hashes.

original-geometry-fixtures.ts executes unchanged App sizing statements for
2,160 combinations of dimensions, multiline input, slash/file tokens and modal
state. geometry.rs compares every sizing field. Physical-fit checks verify
bounded rectangles, source 36+1 rail, 4-row base input, logical-line height,
short completion allocation and modal composer/sidebar removal. These checks
separate source requested sizes from bounded physical fitting when insufficient
rows make the original intent overflow.

Actual PTY covers cursor movement without multiline height collapse, visible
hint footer, long input keeping its caret visible, exact rail border positions,
modal hiding and 80x24 completion retaining input. Screens are
rust-transcript-{multiline,long-input,composer-completion}.txt. HTTP/stat
assertions account for the new pane wrapping. Editor review assertions wait
for a fresh output file, temp cleanup and restored raw flags. Wide-character
occupied-cell clearing in pty_screen.py has a targeted sanity check. Failed
first runtime logs remain; passing final logs end in -final.log.

Exact original frame/overflow, full eight-line buildDisplay, soft-wrap/Unicode
cursor behavior, sidebar content and platform comparisons remain open. Formula
matching or selected native PTY workflows do not imply the full UI gate passed.

## TUI transcript window checkpoint — preceding

Current workspace validation passes 88 default / 89 all-feature tests, build,
all-target/all-feature check and warnings-denied Clippy, fmt and Python syntax.
The same actual final CLI passes 37 general, 20 permission/editor and 25
transcript/window PTY checks. checkpoint-tui-window.json records exact hashes.

`original-window-fixtures.ts` calls unchanged source layout.ts functions.
window.rs compares 80 estimated heights, 1,008 selected ranges and 168 tail
estimates. Cases cover the virtual banner, Unicode UTF-16 lengths, ANSI removal,
minimum widths, empty/oversized views, raw output/diff estimates and overscroll.
A million-item selector test checks that only five necessary tail estimates
are visited; this is not a benchmark or whole-application performance result.

The extended real transcript PTY exercises 80x24 history, three-item PageUp and
Ctrl-arrow scrolling, banner/empty overscroll, resize reset, slash notices
retaining the offset, and new prompts returning to the end. Its general
Markdown regression now pages by three items rather than assuming line offsets.
The CLI artifact changed during Cargo test, so all three runtime drivers were
rerun and checked against the final binary hash. Earlier first-build runtime
logs are not substituted for those final reports.

Source helper parity does not establish complete original Ink frames or exact
pane/sidebar/composer sizes. Overflow currently tail-clips selected large items
while reserving navigation hints. Large-item and full source frame comparison
remain open, as do Windows/Linux runtime and actual performance measurements.

## TUI transcript checkpoint — preceding

Current validation passes 86 default / 87 all-feature workspace tests, build,
all-target/all-feature check and warnings-denied Clippy, fmt and Python syntax.
The same current CLI passes 37 general PTY, 20 permission/editor PTY and 16
transcript PTY checks. checkpoint-tui-transcript.json records hashes and logs.

From the parent workspace, regenerate original source cases with
`TSX_DISABLE_CACHE=1 packages/cli/node_modules/.bin/tsx ProjectRust/scripts/original-transcript-fixtures.ts`.
Four tests compare 40 call summaries, 462 live tool item/detail combinations,
35 clipping cases, seven command headers, 16 finished-tool durations, 16 running
elapsed labels and ten spinner/progress ticks. They check timeline order,
reconstructed summaries/metadata and actual spans, colors, rounded frames,
word emphasis, clipping hints, verbose limits and small-width safety.

`python3 scripts/verify_transcript_pty.py` exercises real local HTTP/tool/shell/
file/session operations in isolated data. The 16 runtime checks cover notices
before messages, local clock shape, user cards, tool stats/duration, clipped
output, Alt+D and /verbose, error headers, a real one-second running card,
numbered diff, saved metadata, compaction retaining UI history, clear/resume,
theme reload retaining notices and terminal restoration. Screens are in
rust-transcript-*.txt; transcript-pty.json records its actual binary hash.
The duration assertion accounts for actual physical wrapping inside the pane.

Resumed diff/stats/duration are intentionally retained; the original
convertMessages drops them despite their presence in saved ToolResult metadata.
No timestamp schema was added; absent resume timestamps keep source local-now
fallback. Full original Ink frames/item-windowing, timezone/Unicode edges,
notice tones/error hints and other OS verification remain separate gates.
The failed linker resource log and cleanup manifest are retained; only completed
owned target artifacts were removed after their processes stopped.

## TUI permission and diff checkpoint — preceding

Current host validation passes 82 default / 83 all-feature tests, check and
warnings-denied Clippy for all Cargo targets/features, fmt, Python syntax and
default build. checkpoint-tui-permission.json records source/binary/log hashes.

`original-permission-fixtures.ts` executes the unchanged original input callback
with rerendered closures and source diff/localization functions. permission.rs
compares 120 scenarios and 653 intermediate states, nine parsed/paired diff
examples and 23 localization inputs. Render checks assert line numbering,
changed-word inverse styles and overflow hints; review tests check the exact
JSON/diff payload and per-request state reset.

`python3 scripts/verify_permission_pty.py` starts the real CLI, loopback provider,
real core tools and a test-only editor in isolated home/workspace/TMPDIR. Its
20 checks include failed/successful editor return, terminal canonical/raw state,
0600 cleanup, unchanged pending action despite review edits, dangerous typed
allow/deny, normal Enter/always, session reuse, diff navigation, 70x18 visible
approval controls, Escape and terminal restoration. Its only removal command
acts on its own temporary review-victim. permission-pty.json and
rust-permission-{diff,dangerous,short}.txt retain results. The general PTY suite
still passes 37 checks after moving its unchanged Screen reader to pty_screen.py.

The first editor test found a fullscreen redraw waiting for a cursor-position
reply unsupported by the PTY. Redraw now uses actual dimensions to invalidate
and repaint buffers; it needs no cursor query. Failed logs are preserved.
This is host interaction/calculation evidence, not a complete original Ink
frame/color, Windows editor or platform verification claim.

## TUI usage checkpoint — preceding

Current validation passes 79 default / 80 all-feature workspace tests, host
all-target/all-feature check and warnings-denied Clippy, fmt, Python syntax
and default build. The current CLI passes 37 isolated PTY checks, adding actual
positive streaming rate, compact status, no-usage notice, config-derived 64k
context, 60 input/45 output/105 total and a four-turn ██▁█ sparkline. Current
hashes/logs are in checkpoint-tui-usage.json; screen is rust-tui-usage.txt.

Regenerate source data from the parent workspace with
`TSX_DISABLE_CACHE=1 packages/cli/node_modules/.bin/tsx ProjectRust/scripts/original-usage-fixtures.ts`.
It calls unchanged format.ts functions and executes extracted usage/rate/bar
statements. usage.rs compares 431 token labels, 95 exact floating-point bit
cost results, 285 summaries, 128 context bars/percentages, eight sparklines and
35 Unicode/rate cases. Decimal JSON parsing initially introduced a one-ULP
expected-value mismatch; recording original binary64 bits removes that fixture
artifact without relaxing the check. Per-turn reset/cancel/saturating deltas and
large-counter safety are covered. Prices are original source estimates.

This establishes calculation and selected actual interaction behavior, not
complete original Ink status/sidebar frames, live billing or other OS support.
Earlier Markdown/palette/session reports retain their own code/binary scope.

## TUI Markdown checkpoint — preceding

Current host validation passes 76 default / 77 all-feature workspace tests,
all-target/all-feature check, warnings-denied Clippy, fmt, Python syntax and
default build. The actual default CLI passes 31 isolated PTY checks, including
Markdown block content, ANSI syntax color and transcript PageUp scrolling.
checkpoint-tui-markdown.json records source/binary/log hashes. The initial full
all-feature run failed from ENOSPC; after owned metadata cleanup, the complete
rerun passed (markdown-all-features-recovered.log).

original-markdown-fixtures.ts executes unchanged extracted source parser and
inline helpers plus the installed Ink wrap utility. markdown.rs compares 51
block cases, 24 normalized inline/style cases and 77 wraps. It also tests real
highlight scopes, NO_COLOR/unknown language/oversized-code fallback, Unicode
cell tables, the 20-row table cap and bounded cache keys/eviction/accounting.
These checks are not a complete original Ink frame or lexer token comparison.
markdown-syntax-coverage.json records 79/191 name availability and 112 gaps.

## Adaptive palette and file preview

The command oracle now also executes the original layout statements for 800
dimension/selection cases and original slash routing statements for 13 inputs.
command_palette.rs checks these results, actual Ratatui buffers for centered
selection, argument/category thresholds, colors/empty state and tiny areas.
These are source-formula/widget checks, not a full original Ink frame comparison.

original-file-fixtures.ts executes original fast-glob ignores and mention regex,
then captures Node UTF-8/line-splitting preview results in isolated files.
file_completion.rs compares 12 catalog entries, 13 mention cases, eight match
queries and five previews. It covers selected/query/workspace cache changes,
invalid UTF-8, stable symlink/escape/missing/directory rejection, the 64 KiB
bound and choosing 4,000 sorted entries from a larger catalog. A .lock-directory
traversal mismatch was detected and corrected; the failed first log remains.

The actual PTY adds adaptive/zero-result palette, ten-line file preview,
selection changes, the eighth file remaining visible, Tab without submission
and the 74-column argument boundary. Screens are recorded in rust-tui-palette-*
and rust-tui-file-*.txt. The original file list's hidden seventh/eighth choices
are intentionally repaired by scrolling. Preview byte limits and safe control
display are intentional bounds; path races/slow filesystems and other OS
behavior remain separate security/performance/platform work.

The preceding palette/file checkpoint passed 72 default / 73 all-feature workspace tests,
all-target/all-feature check, warnings-denied Clippy, fmt and default build.
The actual CLI passes 28 PTY checks; checkpoint-palette-files.json records
that checkpoint’s source/binary hashes, logs and scope.

## TUI command search

Regenerate the executed original oracle with
`TSX_DISABLE_CACHE=1 packages/cli/node_modules/.bin/tsx ProjectRust/scripts/original-command-fixtures.ts`
from the parent workspace. command_search.rs compares search metadata and all
2,025 ordered result lists (675 queries × three recent-command phases).
This covers the fixed command registry, not an arbitrary Fuse implementation.

The current actual CLI PTY also passes Turkish keyword → help, misspelled
session command execution, recent-command ordering and visible selection after
the sixth completion. The screen snapshot is rust-tui-command-search.txt;
rust-tui-pty.json now records 31 checks with the current binary hash. Existing
stream/permission/cancel/session/resize/terminal-restoration checks still pass.
The earlier search checkpoint preceded adaptive palette/file preview work.
The newer section above separates source/widget/PTY evidence from remaining
full-screen original comparison and platform verification.

The earlier search checkpoint passed 67 default / 68 all-feature tests and
its checks/build; checkpoint-command-search.json preserves that historical
code/binary scope. The newer Markdown checkpoint above is current.

## CLI resume source comparison

`python3 scripts/verify_cli_resume.py` executes unchanged original CLI TypeScript
source through tsx (source aliases are in original-cli.tsconfig.json) and the
actual Rust CLI binary. Original SessionStore writes the isolated fixtures;
a loopback SSE server records each real provider request. Twenty CLI runs
passed 132 assertions across explicit ID, latest, continue, empty ID, explicit
precedence, model/mode overrides, missing/corrupt/invalid IDs and empty project.
Checks include tool history, Unicode content, selected model/mode tool set,
usage accumulation, NDJSON, stderr isolation and unchanged saved files.

The original headless route drops history/usage despite choosing saved model/
mode. This observed defect is repaired by Rust and reported as an intentional
difference. This evidence covers headless resume; interactive startup/resume
and native desktop coverage remain separate. That comparison records its
preceding binary/source scope; subsequent TUI work has its own checkpoint.

## Session interoperability and failure recovery

`cargo build --workspace --examples --locked` builds the development-only
session_bridge example. `python3 scripts/verify_session_interop.py` then runs
the unchanged original TypeScript SessionStore and actual Rust SessionStore in
separate sequential subprocesses. Both bridges require explicit isolated roots;
temporary home/workspace directories are removed after verification.

Twenty passing checks cover bidirectional writes/reads, Unicode/tool payloads,
creation/title/parent/usage inheritance, forks, list/latest ordering, corrupt and
interrupted temporary files, invalid loads, deletion and workspace isolation.
The report records source/binary hashes in session-cross-process.json. This
does not establish frontend resume or cross-platform filesystem behavior.

At the preceding session checkpoint, the host workspace passed 66 default tests and 67 with all features.
All-target/all-feature check, warnings-denied Clippy, fmt and bridge build pass;
checkpoint-session-interop.json records the exact logs and source hashes.

session_recovery.rs injects a serializer failure after writing a partial map,
then a replacement failure against a nonempty directory. Each checks that the
existing target survives, temporary files are removed and a subsequent save
recovers. Power-loss and actual disk-full durability remain separate gates.

## Earlier modal/window-state checkpoint

Default workspace tests pass 64/64; all features pass 65/65. Host all-target/
all-feature check, warnings-denied Clippy, fmt and default workspace build pass.
Settings and permission semantic trees have explicit dialog labels/bounds/modal
markers and passing headless regressions. Capture tracing privacy is tested.
Earlier capture-enabled native testing passed first-modal controls and keyboard
focus wrap. Current default native launch stalled reading isolated preferences
before creating a window; its cause is unconfirmed and the owned process was
terminated. Window Quit-save and outer-bound roundtrips pass synthetic tests;
native resize/restart remains unverified. See checkpoint-desktop-window-state.json.

## Earlier welcome-settings checkpoint

Default host workspace tests pass 60/60; fmt, all-target/all-feature check and
Clippy with warnings denied pass, and current arm64 dev CLI passes 17 PTY checks.
Global settings access/theme save/restart and Cmd+Q exit have scoped native
evidence. Modal AX children remain a failed gate; an attempted extra repaint
was verified ineffective and removed. See checkpoint-welcome-settings.json and
its exact source/binary hashes. These results supersede the older test count;
they do not establish complete native UI parity or other-OS support.

## Earlier platform and release checkpoint

`cargo build --workspace --locked --release` and
`cargo test --workspace --locked --release` pass on macOS arm64 at the
platform/package checkpoint (59 tests; desktop unit/doc targets have no tests).
The exact logs remain in docs/evidence. Original test reference remains 44 tests.
The path oracle now executes the original function against captured Node POSIX
and Windows basename functions, 14 examples each; Rust tests both algorithms on
the host. This separates string compatibility from actual Windows filesystem
validation.

`python3 scripts/verify_tui_pty.py --binary <actual-project-binary>` exercises
the supplied executable and records its resolved path/hash and actual host.
Do not infer target architecture from the Python host label; cross-target runtime
reports also inspect the native executable header.

Packaging/archive/install/native-startup checks and the six-target manual
workflow are documented in ../PACKAGING.md. Python and YAML syntax checks passed,
but a prepared CI job is not an executed verification. The macOS license-text
gate and Windows SDK failure remain failed/blocked checks. Full native GUI
interaction/visual/accessibility, installer upgrade, data cross-process,
security and comparable performance gates still need evidence.

Use isolated copies and temporary directories; never point development binaries at live user configuration. Preserve an immutable original file-hash manifest. Compare original and Rust against identical inputs where deterministic: project keys, model refs/catalog, config merges, diff output, argument parsing, event payloads and session round trips.

Tests must cover path traversal/symlink ancestors, invalid sessions/config, interrupted atomic writes, permission precedence and changing modes, malformed/fragmented SSE including UTF-8, all provider wire formats and HTTP failures, repeated tools, empty response/context truncation, output bounds, timeout/process-tree cancellation and pending-permission cancellation.

Local HTTP fixtures are controlled test doubles only. Production integrations always use actual HTTP implementations. Live provider tests need authorized credentials/endpoint and are reported separately from fixture tests.

CLI: executable contracts for utility commands, piping/text/NDJSON and exit 130; PTY for multiline/history/completion/permissions/editor/resize/scroll/restoration. Desktop: actual native windows, screenshot comparisons and keyboard/copy/focus/screen-reader workflows. Platform: build, run and install are distinct gates. No GUI/platform feature is VERIFIED by unit tests alone.

Performance: same machine, isolated home/workspace, comparable model/output and repeated runs; record startup, RSS/CPU, stream latency, long-history rendering and package size. Mark unavailable values NOT_MEASURED. Cargo fmt/check/test/clippy/release and dependency audit are required as relevant.
