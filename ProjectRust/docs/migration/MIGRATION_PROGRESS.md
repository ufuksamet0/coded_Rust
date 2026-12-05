# Migration progress

## Current checkpoint — 2026-12-05

### File glob discovery — latest

The first 48 executed original tool cases exposed 30 Rust output differences.
The expanded corpus now contains 112 patterns with complete content/metadata,
each exercised on the full host filesystem fixture and a portable subset:
explicit hidden files/directories, extglobs, numeric/alphabetic/stepped/padded
ranges, literal braces/brackets, UTF-16 wildcard/class behavior and ordering,
subroots, ignored entries, 205-result truncation, and explicit inside links.
Eight additional executed source normalization cases preserve UNC prefixes
and collapse arbitrarily long interior slash runs.
The portable subset omits Windows-invalid names and symlinks; running it here
does not establish Windows filesystem execution. One repeated-leading-./ source
defect is deliberately repaired, with a separate normalized-source expectation
in each dataset. The other 111 outputs per dataset match the original directly.

The matcher now uses the Rust picomatch compiler instead of globset. Both input
patterns and candidate names encode supplementary scalars as distinct UTF-16
unit markers; actual supplementary private-use characters are encoded too,
preventing marker collisions. This retains JavaScript non-Unicode regex rules
for ? and character classes without introducing application unsafe code.
Static prefixes choose a checked search root, retain source display spelling
and permit explicit inside directory links; escapes into a test-owned sibling
are rejected. Nonrecursive patterns bound traversal depth. Atomic check/open
race resistance remains unproven.

Compilation limits are explicit: 65536 UTF-16 units, 128 nested groups, 1000
values per range, and 4096 expanded patterns/65536 combined units. Range
arithmetic is checked, including signed i128 extremes. Fancy-regex supplies
its default 1,000,000-backtrack limit; failures become tool errors. Tests cover
resource rejection and cancellation, not a complete regex/security audit.

All 112 full-fixture cases also pass through the actual production CLI, NDJSON,
shared Agent and loopback OpenAI tool/feedback pipeline: 224 HTTP requests,
complete output/metadata/error flags and final lifecycle verified. Evidence:
glob-cli-results.json. This is a credential-free local integration.

Current counts are 115 default / 116 all-feature workspace tests. Final
build/check/lint/runtime hashes and exact validation scope are recorded in
checkpoint-glob.json. The initial broad filtered test link exhausted disk;
targeted comparison recovered after completed check-cache cleanup. Successful
current Cargo artifact inventories identified unused generated library variants;
obsolete prior-checkpoint test executables were removed while root binaries,
memory workloads, original dependencies and user data were retained.

Locked picomatch-rs 0.1.0 and fancy-regex 0.14.0 replace the direct globset edge.
The missing crate-archive license is preserved from the exact published VCS
revision, with URL/hash provenance. Current notices remain 324 per Windows
target and 405/404 Linux x64/arm64 packages; all four collections were rerun and
gzip roundtrip verified (glob-platform-notices.json). No platform build/runtime
claim follows from notice collection. Full migration remains incomplete.

### Complete system prompt comparison — preceding checkpoint

Fourteen executed original filesystem cases initially exposed ten complete
prompt mismatches. Rust now matches instruction order, replacement UTF-8
decoding, ECMAScript BOM/NEL whitespace, 8000-unit truncation and raw entry
sorting before the 40-entry limit and directory decoration. An escaping
instruction link remains intentionally blocked by the workspace boundary.
Ten controlled original Git outcomes verify failed/timeout/abort metadata,
CRLF and 20-line behavior; extra unit coverage checks the Node 1MiB buffer
limit. Fixed relative instructions now work without HOME, proved in an isolated
child process. Native Unix OS release matches Node on this host without a
subprocess. Windows uses safe OsVersion::current (major.minor.build), with
formatter tests and source review; actual target execution remains open.

Default/all-feature workspace tests pass 109/110. The same final CLI passes
37+20+31 isolated PTY checks and 132 original/Rust resume assertions across
20 processes. Reports: original-prompt.json, prompt-pty-results.json and
prompt-cli-resume-results.json. Final check/build/lint hashes and exact scopes
are recorded in checkpoint-prompt.json. No full-migration completion is claimed.

Windows-only windows-version/windows-link 0.101.0 add two MIT OR Apache-2.0
dependencies, MSRV 1.85. Both target notice collections now cover 324 packages;
gzip roundtrips/license hashes are in prompt-platform-notices.json. Notice
collection does not prove target compilation. Disk exhaustion during an initial
link and Clippy is retained in failure logs. Cleanup removes only generated
cache absent from successful current artifact inventories or completed
check-only metadata; original source/user data are preserved.

### Agent context ownership and budget — preceding checkpoint

prepare_messages matches 200 executed unchanged-source cases for the 8000-token
minimum / 80% window, last-eight boundary, write/edit body omission, old tool
truncation and pair removal. Saved history is unchanged. 120 retention cases
verify suffix/usage behavior and explicitly document original defects: zero
count keeps history (18 cases; Rust already cleared it) and a short history can
retain leading tool results (six cases; now removed). Oversized last-two source
semantics remain; this is not a strict model-window size guarantee.

Agent initialization now moves messages out of options instead of storing a
second deep copy. Context selection borrows unchanged messages until the retained
suffix is chosen, and replaces old file bodies before cloning. Three fresh
process samples per state, with 60x512KiB user messages and one preparation,
show median raw peak RSS 101531648 -> 39452672 (61.14% reduction) in the same
opt-level=1/debug=0 test profile. This is an isolated before/after Rust workload;
full original/Rust application/release performance remains NOT_MEASURED. Exact
code/binary hashes, raw runs and scope: context-memory-comparison.json and
../PERFORMANCE.md. The ignored workload was explicitly run for both states.

Final validation passes 104 default / 105 all-feature tests (one explicitly run
memory workload remains ignored in the routine suite), full workspace build,
all-target/all-feature check and Clippy with warnings denied, and fmt. The same
final CLI passes 37 general + 20 permission/editor + 31 transcript PTY checks
and 132 original-source/Rust resume checks across 20 runs. Current immutable
reports and hashes are in checkpoint-context-budget.json, context-pty-results.json
and context-cli-resume-results.json. All owned process handles are terminal.

Workspace native linking initially hit ENOSPC; failure logs are retained. Closed
obsolete generated executables/check metadata were removed. Cargo JSON artifact
inventories for current default/all-feature tests and actual desktop production
build identified 203756506 logical bytes of unused host cache variants; only
those generated .rlib/.rmeta files were removed. Active library variants, root
executables, release baselines, original dependencies and user data were retained.
The full build/check/Clippy then passed. A transparent-compression trial yielded
no saving and made no replacement. Recovery evidence is in context-owned-cleanup.json
and context-unused-cache-inventory.json. No dependency versions changed. Original
preservation passes all 93 files. Full native/release/platform/package/security/
data/application-performance requirements remain incomplete. Goal stays active.


### Configuration schema compatibility — current

The unchanged original Zod schema and merge function now generate 184 controlled
cases without loading user files or environment secrets. The corrected baseline
comparison exposed 20 differences: integral float/exponent JSON, an unnecessary
safe-integer cap, and unknown nested nulls. normalize_layer now strips only
unknown runtime fields, converts recognized integer values through JavaScript
binary64 semantics and validates known nulls/types. Stored raw settings retain
unknown fields. validate_layer now uses the complete merge validation, so an
invalid UI boolean cannot be atomically saved through update_global.

All 184 source cases match after repair. Additional tests cover unchanged-file
failure, raw unknown preservation and binary64 rounding of 9007199254740993 to
9007199254740992. Rust runtime counters remain u64: source-valid values at/above
2^64, such as 1e20, are an explicit unsupported range, not hidden parity success.
maxOutputChars is now u64 across target widths; actual string slicing clamps its
conversion to host usize capacity. Other-target runtime remains unverified.

Initial final-link validation exhausted disk. Only an obsolete owned generated
executable was removed and five closed owned native fixture inode groups were
losslessly archived with verified decompression hashes. Current root binaries,
release baselines, libraries, user/original data and dependencies remain. Archive
recovery metadata is saved before removal; restore_fixture_binaries.py restores
exact hashes and modes. See config-schema-owned-cleanup.json. Completed core
Clippy metadata was subsequently reclaimed after its process exited.

Final validation passes 102 default / 103 all-feature workspace tests, default
workspace build, fmt and core all-target warnings-denied Clippy. Four actual CLI
config cases and 37 general + 20 permission/editor + 31 transcript PTY checks
pass on the same final CLI hash. All owned test processes are terminal. Immutable
runtime reports and exact scope are in checkpoint-config-schema.json and
config-schema-pty-results.json. All 93 original files remain unchanged. Full
workspace GUI Clippy, current release/native/platform/package/security/performance
and complete diagnostic/multi-layer checks remain open. Goal remains active.


### Desktop caret-aware command completion — current

New completion.rs matches the original desktop's 11 menu commands/order and
ASCII/case-insensitive slash query at the actual caret. All 86 executed original
query cases pass. Three original applyCompletion observations confirm its
partial-query append defect. Rust intentionally replaces the active slash token,
retaining Unicode prefix/suffix and placing the caret after the insertion.
Extra executable commands remain in Help; the source menu is not expanded.

Escape dismisses until the next edit while retaining edit focus. Tab is retained
by the composer while a menu is open. All 11 choices are rendered and keyboard
reachable in widget tests, replacing the prior eight-row truncation. Four new
tests cover source queries, replacement, actual widget caret and Escape/reopen/
last-choice paths. Workspace tests pass 99 default / 100 all-feature; desktop
13 tests, default desktop build, fmt and harness syntax checks pass.

The actual new native bundle confirms middle-of-text Unicode Tab insertion,
Escape without text loss, reopening on edit, Enter without submission and exact
11-choice AX order. The last-choice native attempt hit a computer-use MRTR limit;
the following AX read timed out. This is not proof the app itself hung. Only the
verified owned fixture process was terminated with SIGTERM and absence checked;
no native Quit-persistence or last-choice runtime success is claimed. Last-choice
widget coverage passes; real native repetition remains open after tool recovery.

Evidence: checkpoint-desktop-completion.json, original-desktop-completion.json
and native-completion-fixture.json. Prior native fixture manifests are retained;
the preparation script now rejects manifest overwrite and accepts a new evidence
basename. Current Clippy/all-target gate remains open under the preceding disk
blocker; no identical retry was launched. All 93 original files remain unchanged.
Full migration and native/frame/platform/package/security/performance gates remain
incomplete. Goal remains active.


### Desktop composer keyboard routing — current

Plain Enter was processed by TextEdit before submission, inserting an unwanted
newline when the caret was inside a prompt. Ctrl/Cmd+Enter did not append the
source-required newline. Both failures were reproduced in corrected real egui
widget tests before the fix. Shift+Enter already passed and remains unchanged.

Submission routing now runs before TextEdit. Ctrl/Cmd+Enter appends a newline
and moves the caret to the end, completion keyboard events require composer
focus, and overlays disable composer editing. Five new tests cover Unicode
caret/submission, Shift, primary modifiers, six executed original-handler cases
and focus/completion. Workspace tests pass 95 default / 96 all-feature; desktop tests pass 9;
default desktop build and fmt pass. The actual new native bundle separately
passes interior-caret /usage, Unicode Shift+Enter, Cmd/Ctrl append and completion
without submission. It was closed and process absence verified.

Clippy initially exhausted disk during dependency metadata generation; failed
logs are retained. Completed owned check-only metadata was reclaimed without
removing linked libraries, binaries, user files or original dependencies. All three Clippy attempts (including serial) stopped in dependency metadata
with ENOSPC; no current Clippy success is claimed. Details are recorded in
checkpoint-desktop-composer.json. Original preservation passes 93 files. Full
native parity, release/platform/package/security/performance gates remain open.


### Current default native desktop — isolated runtime evidence

The actual default arm64 debug executable now starts in a fresh local bundle
with an existing preference file under /private/tmp, without capture-enabled
instrumentation or OS permission changes. First-open Settings exposes provider
fields. Light theme and outer window bounds survive native Quit/relaunch; the
1470x858 outer bounds remain stable without chrome growth. Unknown preferences
and 0600 permissions survive. The maximized flag remains false after AX zoom;
this does not establish maximized/fullscreen parity. The earlier Desktop-path
open stall remains unexplained, rather than being silently treated as fixed.

Native folder selection, Unicode HTTP SSE, Allow Once with real printf/exit 0,
Deny, Ctrl+C during slow SSE, and Ready recovery passed. After complete process
exit/relaunch, Sessions restores all 12 messages, approved and denied cards,
duration, 60/45 usage and the cancelled partial response. The saved-data verifier
checks 11 isolated persistence properties against the exact tested bundle hash.

Assistant text selection is visually observed. Exact Unicode copy/paste passes
when composer focus is explicitly established before paste. An AX click alone
did not establish effective composer edit focus; failed early paste attempts
are not claimed as product clipboard defects. The copied prompt was cleared
without submission. Full original frames, physical keyboard/focus/scroll/resize,
all modal/accessibility states and other OS gates remain incomplete.

Evidence: checkpoint-native-fresh.json, native-fresh-fixture.json,
native-fresh-window-roundtrip.json and native-fresh-saved.json. No production
Rust code/dependency changed in this checkpoint; preceding 90/91 tests and
37+20+31 PTY results retain their prior scope. The exact owned native process
is absent and loopback server exited 0; isolated test data is retained. Original
preservation passes all 93 files. Goal remains active.


### TUI main geometry and composer — current

geometry.rs ports original App sizing intent: 36-column sidebar plus one gap,
104x26 threshold, modal sidebar/composer hiding, logical newline count capped
at six, mention/slash 18-row reserve, four-row chrome and source pane/inner
width/minimum main-height formulas. Renderer uses these rectangles and correct
inner width. Physical fit clamps to terminal bounds, keeping the composer
accessible when original requested sizes exceed a short terminal.

Input height depends on all logical lines, not cursor row. A source hint footer
is visible; the content viewport follows the caret on long input. Full original
eight-line buildDisplay, soft-wrap/grapheme cursor and exact frame comparison
remain open. Sidebar content/priority/project data remain separate F049 work.
Short-screen physical adaptation is not claimed identical to source overflow.

Two new tests pass: 2,160 executed original sizing cases plus physical bounds,
short completion and multiline regressions. Current validation passes **90
default / 91 all-feature workspace tests**, build, host all-target/all-feature
check and warnings-denied Clippy, fmt and Python syntax. The same final CLI
passes **37 general + 20 permission/editor + 31 transcript/geometry PTY checks**.
New runtime checks verify cursor-independent multiline height, footer, long-
input caret viewport, exact rail width, modal hiding and short completion.
Final hashes/logs/scope: checkpoint-tui-geometry.json; screens rust-transcript-
{multiline,long-input,composer-completion}.txt. All owned processes are terminal.

Initial runtime failures were test assumptions, not ignored product failures:
HTTP/stat strings wrap at the corrected narrower pane. The duration assertion
now reads the actual pane across physical lines. Permission review waits for
fresh payload/private-temp cleanup/raw restoration rather than a stale prompt.
The minimal PTY screen parser now clears a wide character's occupied second
cell; a targeted overwrite sanity check passes. Failed geometry-*-pty.log
files are preserved; final passing runtime logs end in -final.log. Unused
layout imports from the first check were removed before final verification.

All 93 indexed original files remain unchanged. Completed owned metadata cleanup
is recorded in geometry-owned-cleanup.json; root binaries and original/user data
remain. No dependency versions changed. Full Ink frames, sidebar content and
all input/focus/Unicode/platform states plus native/data/security/performance/
release/platform/package/license gates remain incomplete. Goal remains active.

### TUI item-based transcript window — preceding checkpoint

window.rs ports original layout.ts height estimates, UTF-16/ANSI wrap counting,
item range selection and tail estimates. The virtual first banner retains its
source six-row estimate. The render loop formats only selected items. PgUp and
Ctrl+Up skip three messages rather than three rendered lines; overscroll matches
the original empty range. Slash commands retain the scroll offset; new prompts,
clear/resume and resize reset it. Previous-message and return-to-tail hints are
visible. Oversized selected content is still tail-clipped after reserving hints;
full original Ink overflow/composer/pane geometry remains unverified.

Two new tests pass against executed unchanged original helpers: 80 height
cases, 1,008 window ranges and 168 tail cases across narrow/Unicode/ANSI/tool/
diff/oversized histories. A million-item selector test visits only five needed
estimates. This proves a structural bound, not measured application speed.

Current validation passes **88 default / 89 all-feature tests**, workspace build,
host all-target/all-feature check and warnings-denied Clippy, fmt and Python
syntax. The actual final CLI passes **37 general + 20 permission/editor + 25
transcript/window PTY checks**. New runtime scenarios cover latest pair, three-
item page/control keys, banner/empty overscroll, resize reset, slash notices
preserving scroll and new prompts returning to the newest messages. Source
and runtime hashes/logs are in checkpoint-tui-window.json. General Markdown
checks now navigate one three-item page instead of old line-scroll repetitions.

Cargo test rebuilt the CLI after the first build, changing its artifact hash.
All three PTY drivers were therefore rerun after workspace tests; every final
report matches target/debug/coded c76d1523... . Early window-*-pty.log results
are separately scoped; current runtime logs end in -final.log. All owned build/
test/HTTP handles are terminal. Original preservation passes all 93 indexed
files. Completed owned check metadata cleanup is recorded in window-owned-
cleanup.json; root binaries and original/user data are retained.

F042/F047 remain IN_PROGRESS for complete original Ink frames, pane/composer/
sidebar geometry, oversized item overflow, tones/hints/running/focus/Unicode/
platform states. Native/data/security/performance/current release/platform/
package/license requirements remain. The full migration goal is not complete.

### TUI chronological transcript and tool cards — preceding checkpoint

New transcript.rs separates chronological presentation from model context.
Notices/errors/users/assistant/tools retain event order. Local clocks, rounded
user cards, assistant headers, source tool summaries/statistics/duration,
command-header stripping, hidden-row hints and compact/verbose 4/200 output
and 10/200 diff detail are connected. Tool diff views cache numbered/paired
word emphasis. Running cards have full rounded borders and source absolute-tick
spinner/progress plus source running elapsed formatting.

Ready/configure/compact events preserve UI history. Initial/resume/clear waits
for the expected message snapshot; prompt submission is held during that sync.
Clear removes visible cards; context compaction retains them. Resume reconstructs
call summaries and keeps saved diff/stats/duration metadata. The observed
original convertMessages drops those fields; Rust deliberately repairs that
presentation defect. Missing saved timestamps use the original current-local
clock fallback without changing the storage schema.

Four new tests execute 40 call summaries, 462 live tool items/details, 35 clip
cases, seven header cases, 16 duration values, 16 running elapsed values and ten
spinner/progress ticks from original source. They also cover chronological
notices, resume metadata, card borders/styles/error/diff emphasis and tiny
widths. Fixture setup supplied the actual source theme and corrected a Rust
Unicode escape; unrepresentable lone-surrogate cases remain explicitly open.

Current frozen-code validation passes **86 default / 87 all-feature tests**,
workspace build, host all-target/all-feature check and warnings-denied Clippy,
fmt and Python syntax. The same actual binary passes **37 general + 20
permission/editor + 16 transcript PTY checks**. New runtime evidence covers
notice order/clocks, compact/verbose/error/diff/running cards, real tool metadata,
compaction retaining visible history, clear, resume details, theme reload
retaining notices and terminal restoration. Checkpoint: checkpoint-tui-transcript.json.

The first source test linker hit ENOSPC. After all affected processes stopped,
309,298,694 bytes of completed owned metadata/executables were removed; another
238,455,377 bytes of completed check metadata were reclaimed before the final
sequence. transcript-artifact-cleanup.json records scope. Root binaries,
original/user files and fixture baselines remain. Successful current logs are
transcript-{build,default,all-feature,clippy,check}-complete.log; the earlier
failed source-link log is preserved. Its diagnostics also exposed preexisting
aws-lc object deployment warnings (host macOS 27 versus linker minimum 11);
minimum-OS compatibility remains unverified rather than being suppressed.

A first transcript PTY assertion assumed the long tool header and duration fit
one physical line. It now reads the actual transcript pane and checks wrapped
output. Two Clippy collapsible conditions were fixed. Source then froze for the
complete build/test/check sequence and three final runtime suites. All owned
processes/servers are terminal. Original preservation passes all 93 indexed
files. Chrono 0.4.45 is now directly used by CLI, already locked/transitive via
coded-core; transcript-chrono-graph.txt records the edge without a new version.

F047 remains IN_PROGRESS for complete original Ink frames, item-based scroll
windowing, notice tones/error recovery hints/all running/focus states, Unicode
and other OS checks. Full migration/native/security/performance/current release/
platform/package/license gates remain incomplete. No completion claim is made.

### TUI permission and diff — preceding checkpoint

PermissionUi now implements source-derived normal Enter/y/always/deny, Ctrl+C,
Ctrl+E/plain e review, bounded diff navigation, dangerous typed confirmation,
12-UTF-16-unit input cap and per-request reset. Warning truthiness matches the
source, including empty strings. Diff parsing skips file headers/newline markers,
tracks hunk line numbers, pairs changed runs in source order and emphasizes
changed words. Parsed/paired rows are cached once per permission request.
Summary/reason/warning localization now matches the source Turkish labels.

An executed unchanged source input callback produces 120 cases / 653 traced
states; nine diff/parser/pairing examples and 23 localization inputs are also
compared. Three new Rust tests pass. Fixture preparation fixed callback closure
rebinding to model React rerenders; the first test compilation corrected its
category name and a shadowed helper. No original source was edited.

Actual isolated permission PTY passes 20 checks: diff navigation/expansion,
failed-editor return, VISUAL precedence and actual diff/JSON payload, canonical
editor IO, private 0600 temporary cleanup, review edits not applied, normal
Enter, dangerous y/a rejection, Ctrl+C deny, typed allow, session reuse, small
70x18 approval visibility, Escape deny and full terminal restoration. rm -rf
was exercised only on the driver's own review-victim under its temporary
workspace. The general actual TUI regression still passes all 37 checks.

The first real editor test found Terminal::clear waiting for a cursor-position
reply after editor exit; the minimal PTY does not emit that reply. Fullscreen
redraw now resizes/repaints using actual terminal dimensions, without needing
a cursor query. Both failed and successful editor returns then passed. The
failure logs are retained as permission-pty.log / permission-pty-diagnostic.log;
current success is permission-pty-final.log. Terminal IO errors now retain their
OS diagnostic in the displayed message. Review remains a temporary copy and
cannot change pending tool arguments or grant permission by itself.

Current workspace tests pass **82 default / 83 all-feature**. Build, fmt,
Python syntax and original-file preservation (93 indexed files) pass. Host all-target/all-feature Clippy (warnings denied) and check also pass.
checkpoint-tui-permission.json records final hashes/logs/scope. All owned
processes are terminal. Windows editor command handling and process behavior,
full original Ink frames/colors/long expanded diff behavior, lone UTF-16 edge
cases and complete keyboard/scroll behavior remain unverified. F046 remains
IN_PROGRESS. The entire Rust migration remains incomplete.

### TUI usage and throughput — preceding checkpoint

Implemented source-derived token abbreviation/rounding, ordered model cost
estimates, per-turn output sparklines and usage summaries. A shared UsageTracker
records saturating cumulative deltas at TurnEnd, counts streamed UTF-16 code
units and updates the rounded throughput only on text events with the original
0.2-second floor. Start resets the live rate; cancelled zero-output turns remain
in history. As in the source, history is process-local and remains after clear
or session resume; it is not fabricated from saved cumulative usage.

The status and dashboard now use config.limits.contextTokens, matching the
original TUI instead of substituting model catalog capacity. Six/twelve-cell
context bars clamp to the configured budget. Narrow idle status hides context
and secondary hints; live status omits an empty rate. Costs retain the original
rough table and are labelled estimates; no live billing/rate claim is made.

An executed original-source oracle covers 431 token labels, 95 exact double-bit
cost results, 285 usage summaries, 128 bar/percentage cases, eight sparklines
and 35 streamed Unicode/rate cases. Three new tests pass. The first cost test
exposed default serde_json float parsing changing an expected decimal by one
ULP; the oracle now records original binary64 bits, preserving exact comparison
without changing production arithmetic. A first PTY run was corrected because
an added early /usage changed recency expected by the existing palette test;
its empty-usage assertion now runs after that independent scenario.

Current host validation passes **79 default / 80 all-feature tests**, check and
warnings-denied Clippy for all Cargo targets/features, fmt, Python syntax and
default workspace build. The current binary passes **37 actual PTY checks**,
including live positive token rate, compact status, empty usage, configured 64k
budget, cumulative 60/45/105 totals and the four-turn ██▁█ sparkline. Evidence:
checkpoint-tui-usage.json and rust-tui-usage.txt. All 93 original indexed files
remain preserved; all owned processes are terminal.

Disk cleanup removed only completed owned target artifacts after their processes
stopped; usage-owned-artifact-cleanup.json records scope and byte counts. Root
debug binaries and fixture/release baselines remain. No dependencies changed.
F051 remains IN_PROGRESS for full original status/sidebar frames/colors and
other OS verification. Full TUI cards/permission/editor/keys, Markdown language
gaps, native gate, security/data/performance and release/platform/package work
remain; the goal is active and incomplete.

### TUI Markdown and syntax rendering — preceding checkpoint

Completed and streaming assistant messages now use the source-derived Markdown
parser and cell-aware styled renderer. Actual original oracles cover 51 block
cases, 24 normalized inline/style cases and 77 Ink wraps. Four Rust regressions
cover parsing, styling, Unicode/NFC/tab wrapping, tables/tasks/quotes/code,
plain-code fallbacks and a 32-entry/8 MiB estimated render cache. Adjacent React
child nodes with identical styles are normalized on both sides; production
rendering is not changed to match incidental React segmentation.

Current host checks pass: **76 default / 77 all-feature workspace tests**,
all-target/all-feature check, warnings-denied Clippy, fmt, Python syntax and
default workspace build. The actual current binary passes **31 isolated PTY
checks**, adding Markdown blocks, ANSI syntax color and transcript scrolling.
See checkpoint-tui-markdown.json for exact source/binary/log hashes and scope.
Original-file preservation passes for all 93 indexed files.

Two-face 0.5.3+bat-0.27.0 / Syntect 5.3.0 uses its pure Rust fancy-regex feature;
the CLI graph contains no onig. Current name coverage is **79/191**, leaving
112 languages unsupported; supported names do not prove token/color equality.
Unknown/disabled/error/large-code fallbacks preserve code text. Highlight work
is bounded above 256 KiB per block or 16 KiB per line. Tables use terminal cells
for Unicode alignment instead of the original JavaScript UTF-16 lengths.
Full original Ink frame/color comparison and the language gap remain open.

Embedded syntax notices were exported from the actual acknowledgement asset;
the collector verifies asset/notice hashes. Updated collections pass for 322
Cargo packages per Windows target, 405 Linux x64 and 404 Linux arm64. Verified
gzip artifacts and hashes are in markdown-platform-notices-artifacts.json.
These are notice results, not platform build/run/install results. The macOS
missing dispatch notice gate remains unresolved.

Disk exhaustion caused the first all-feature run to fail writing its large-file
fixture and three notice outputs to fail. After all affected processes stopped,
238,322,571 bytes of owned check-only metadata/partial notice output were
removed. The full test suite and all four collections were then rerun and
passed. The failed test log remains as markdown-all-features-final.log; the
successful replacement is markdown-all-features-recovered.log. A Python 3.9
f-string diagnostic syntax error in the PTY driver was fixed before its passing
run. All owned build/test/HTTP handles are terminal.

Earlier disk recovery also losslessly archived seven groups of closed obsolete
fixture binaries, recovering 82,667,708 bytes. Current AX bundle and release
baselines remain available. archived-fixture-binaries.json records hashes and
paths; scripts/restore_fixture_binaries.py restores a chosen original path.
No user files, original dependencies or production data were removed.

F048 remains IN_PROGRESS. Full TUI cards/usage/keys/permission behavior, native
startup and complete desktop gate, security/data/performance, current release
and platform/package checks remain required. The goal is not complete.

### Adaptive command palette and file preview — preceding checkpoint

Implemented the original palette thresholds (args 74 columns, category 104,
compact hints below 86), height-derived 4–10 rows, centered/clamped selection,
header/count, argument/description/category columns, dark/light category colors,
footer and zero-result content. Tests execute 800 original layout-statement
cases and 13 original slash-routing cases, and inspect actual Ratatui buffers
including tiny areas. Existing 2,025 ordered command-search comparisons pass.

File catalog now matches original explicit fast-glob ignores/dot/symlink rules,
JavaScript UTF-16 order, first 4,000 sorted paths and eight matches. The source
oracle caught a .lock-directory mismatch: original traverses those directories
while ignoring .lock files; Rust was corrected. File mention boundaries match
the actual original regex. Cached selected-file previews display ten lines,
use Node-compatible UTF-8 replacement and refresh by workspace/query/candidate.
Reads are intentionally capped at 64 KiB; known symlinks/escapes/non-files are
rejected. This does not resolve check/open races or slow filesystem blocking.

The actual current default binary passes **28 PTY checks**. New checks cover
adaptive/empty palettes, ten-line preview, candidate selection, eighth-file
visibility, Tab without submission and the 74-column threshold. Source allowed
eight file choices but rendered only six; Rust intentionally scrolls to keep
the highlight visible. Snapshots are rust-tui-palette-* and rust-tui-file-*.txt.

Current validation: **72 default / 73 all-feature workspace tests**, host
all-target/all-feature check, warnings-denied Clippy, fmt, Python syntax and
default workspace build pass. Exact hashes/logs: checkpoint-palette-files.json.
Original preservation passes all 93 files. All test/PTY/HTTP/build handles are
terminal; no production data or original sources changed.

F044 remains IN_PROGRESS for full original Ink frame comparison, filesystem
permission/error edges and other OS checks. Full TUI Markdown/cards/layout/
metrics/key/permission behavior, native startup and complete desktop gate,
data/security/performance and package/platform/license requirements remain.
Next complete the original rich TUI transcript/Markdown and usage panels while
retaining the unresolved native and cross-platform gates.

### TUI command search — preceding checkpoint

Implemented source-derived command registry order, descriptions/arguments and
Turkish/English keywords. CommandSearch ranks exact/prefix/name/keyword/args/
description matches, then short-name fuzzy matches, with five-entry recency.
The matcher uses UTF-16 dynamic programming at the original 0.4 threshold;
production has no Fuse/JavaScript runtime dependency. Actual command execution
updates recency; the command parser now trims leading whitespace after slash.
The completion viewport retains selected rows beyond the first six results.

An executed unchanged original Fuse oracle captured 675 queries in three
incremental recency phases. All **2,025 ordered results** and search metadata
match. It includes Turkish synonyms/case, argument and description text,
misspellings, insertions/deletions/transpositions, trim/slash and recency
updates. Full arbitrary Fuse equivalence is not claimed for other registries.

The current default binary passes **21 actual PTY checks**, including Turkish
keyword help, fuzzy session execution, recency and selection visibility;
streaming/permission/cancel/autosave/resume/resize/restoration still pass.
Snapshot: rust-tui-command-search.txt. Current workspace tests pass **67 default
/ 68 all-feature**; all-target/all-feature check, warnings-denied Clippy, fmt,
Python syntax and default workspace build pass. Exact hashes/logs/scope:
checkpoint-command-search.json. Original preservation passes for all 93 files.
All owned test/build/process handles and the loopback fixture have stopped.

F044 remains IN_PROGRESS: adaptive palette geometry, argument/category and
zero-result rendering, @file preview/ignore behavior remain. Native startup,
complete TUI/native visuals/workflows, data/security/performance and packages/
platforms are still required. Next complete palette rendering and file preview
while retaining the full accepted project objective.

### Headless resume source comparison — preceding checkpoint

Twenty actual original-source/Rust CLI runs passed 132 checks. The driver uses
unchanged original SessionStore fixture writes, isolated home/workspaces and
loopback SSE requests. Explicit ID, latest/continue/empty ID, precedence,
model/mode overrides and missing/corrupt/invalid/empty fallback are covered.
Request history/tool payloads, Unicode, usage, NDJSON, stderr and unchanged
saved files were verified. Evidence: cli-resume-cross-process.json.

A source defect was confirmed at runtime: original headless selects saved
model/mode but discards messages/usage. Rust intentionally preserves both.
No Rust source or production binary changed in this checkpoint; prior 66/67
workspace tests and check/Clippy remain current for that code. Interactive
startup/resume and native/platform gates remain open. The local HTTP fixture
and all CLI processes stopped normally. Next close remaining TUI behavior and
native/data/security/platform work without narrowing the accepted scope.

### Session cross-process compatibility — preceding checkpoint

The previous turn changed authoritative planning documents; the following
implementation turn added modal/window-state code. This checkpoint completes
additional required verification rather than changing production behavior.
Twenty sequential subprocess checks pass against unchanged TypeScript and the
real Rust SessionStore. They cover Unicode workspace keys/messages, tool
payloads, timestamps/title/parent/usage inheritance (including zero), Rust
forks, list/latest order, corrupt/temp files, missing/invalid loads, both-side
and repeated deletion, absent optional fields and workspace isolation.

The bridges are development-only and require explicit isolated roots. The
Python driver uses temporary data and runs one writer at a time. Exact store
source and bridge binary hashes are recorded in session-cross-process.json.
No production sessions, keys or provider endpoints are used.

Two new recovery tests inject failure after partially serializing a map and
when replacing a nonempty directory. They verify the previous target survives,
no temporary file remains and the next save succeeds. This does not prove
power-loss or actual disk-full durability. Frontend resume, schema edge cases,
ancestor symlink races and other OS filesystem behavior remain open.

Current validation: **66 default / 67 all-feature workspace tests**, all-target/
all-feature check and warnings-denied Clippy, fmt, Python syntax and development
bridge build pass. All process/test handles are terminal; ps showed no owned
bridge/build/native process. Original preservation still passes for all 93
files. checkpoint-session-interop.json records current logs/source hashes and
unchanged production binary hashes.

The native startup obstruction remains unresolved. Continue with frontend
resume and data/security edge behavior while retaining the complete TUI/native,
performance and package/platform requirements. No final migration completion
is claimed.

### Modal semantics and window state — preceding desktop checkpoint

Default workspace tests pass **64/64**; all features pass **65/65**. Host
all-target/all-feature check, Clippy with warnings denied, fmt and the default
arm64 workspace build pass. Exact logs, source and binary hashes are in
docs/evidence/checkpoint-desktop-window-state.json. The first Clippy attempt
failed ENOSPC; owned completed build artifacts were cleaned. A subsequent
collapsible-if warning was fixed before the successful final check.

The modal defect was traced to missing native dialog label/bounds. `show_modal`
sets the accessible name, measured bounds and modal marker for settings and
permission dialogs. Earlier isolated capture-enabled native testing exposed
provider controls on the first keyboard open, switched tabs by keyboard and
kept Tab focus within the dialog. Before/after semantic traces omit input values.
Current headless egui/AccessKit tests cover settings and permission descendants,
labels, bounds, modal state and tree integrity. Optional tracing is restricted
to CODED_HOME, writes atomically with 0600 permissions and excludes input values;
its privacy regression passes. Full accessibility/visual parity remains open.

Window geometry is now observed each frame and saved by `App::on_exit`, covering
Quit even when no Close UI event arrives. Persisted dimensions use the original
Electron outer bounds; startup subtracts measured native chrome before resizing
the egui content area. Tests cover shutdown without Close, preserved unknown
fields/0600, four stable synthetic geometry roundtrips and minimized/unknown
geometry. These tests do not establish native resize/restart parity.

The current default-feature binary was signed into the isolated Coded AX Trace
test bundle. Its native verification stopped before a window appeared: process
23984 remained in PreferenceStore::load → fs::read → open. The process sample
and legacy-format fixture are preserved. The cause is unconfirmed; inspection
of UserNotificationCenter was denied by computer-use safety controls, and no
permission/security changes were attempted. The exact owned process was then
terminated; default native modal and resize/restart checks remain unverified.
The unrelated Electron app and production data were untouched.

Next resolve the isolated native startup obstruction, verify current default
modal/geometry behavior, then complete transcript selection/copy and the wider
early UI gate. Cross-process data, TUI, security, performance and package/platform
requirements remain incomplete. Older checkpoint results below are historical.

### Welcome settings checkpoint — historical

`config::load_global` excludes the launch directory's project file and preserves
global/explicit/environment precedence. Native welcome loads it without an
agent/model worker, opens settings through Ctrl/Command+, and reloads edits.
Light palette values now match the original shared theme tokens. Source-derived
compatibility tests cover malformed project isolation, save/reload, preservation
of unknown global fields and explicit/environment precedence.

Current host validation PASSED: **60 tests** (49 core/11 CLI), full workspace
all-target/all-feature check, matching Clippy with -D warnings, fmt and arm64 dev
workspace build. Logs end in -debug-tests-final, -check-final, -clippy-verified
and -arm64-current-build under docs/evidence/welcome-settings-*. Current summary
and source hashes: docs/evidence/checkpoint-welcome-settings.json. The x64 release
feature build and eleven compatibility tests also passed before a test-module
placement-only lint fix. The older 59-test platform checkpoint is historical.

Real x64 native checks PASSED in isolated Coded Welcome Settings.app: Ctrl+, and
Cmd+, open global settings, Escape closes, Light updates welcome, cold restart
restores it, unknown fields and 0600 permissions survive, and Cmd+Q exits (process
verified without taking a target snapshot that can relaunch it). Native arm64
also passed rendered welcome/settings, Escape and Cmd+Q. Foreground activation
through Finder recovers CUA background AX timeouts; sample showed the ordinary
idle AppKit loop. The unrelated Electron Coded remained untouched.

**Accessibility remains a real failed gate:** first provider-settings modal has
visible widgets but only the dialog node is exposed to AX. Pointer selection of
Appearance makes its children visible. An extra repaint did NOT resolve this on
arm64; it was removed. The current arm64 binary was rebuilt after removal.
Do not reapply that unsuccessful patch or call the UI gate passed. Runtime scope
and hashes are in welcome-settings-binary.json and
welcome-settings-arm64-binary.json. Window geometry persistence through Cmd+Q
still needs a resize/restart test; no claim follows from process exit alone.
The final current arm64 CLI also passed all 17 isolated PTY checks after the
config refactor; its resolved binary hash is in rust-tui-pty.json and the current
checkpoint. Native app processes and the PTY fixture server are stopped.

Release test linking failed ENOSPC, not a product test failure or pass. Normal
host dev/test workspace builds succeed with one Cargo job; prefer these for UI
work and avoid duplicating feature graphs with alternating package selections.
Only owned target/check-only metadata/completed test executables were cleaned.
The i686 Rust std installed by this work was removed after its SDK-blocked check,
recovering space; preexisting macOS targets remain. Reinstall it if a Windows SDK
becomes available. Notice evidence was losslessly gzipped with hashes/roundtrip
verification. Current dev binaries: target/debug/coded and coded-desktop. New
x64 feature binaries: test-data/latest-dev/*-welcome-settings-x64; older release
baselines remain in test-data/releases/. All work handles and owned test apps
are stopped. No original files or production data changed.

Next address modal accessibility/focus with a reproducible egui/AccessKit
regression, then text selection/copy and native window-state persistence before
expanding other UI work. Configuration/theme access is fixed; full UI parity is
not. Remaining TUI, data/security/performance and platform/package gates remain.

User accepted the shared Rust core and early desktop validation architecture and requested complete implementation. Active goal: **planı eksiksiz uygula**. This goal is incomplete. All new files remain in `/Users/ufuksamet/Desktop/coded_main/ProjectRust/`; no commit, push, publication or original-source edits were made. Development uses isolated data, not production sessions.

## Plan and verified work

- IMPLEMENTATION_PLAN.md now details ten phases in Turkish: dependencies, work, deliverables, evidence and transition/completion criteria. It preserves all accepted scope decisions, including Rust UI, existing data locations, one writer, early GUI gate, and original platform/installer scope.
- 93 original source/config/document/asset files are indexed with initial dirty Git state and SHA-256 baseline. Latest `python3 scripts/verify_original.py` passes: changed=[], missing=[], added=[].
- Nine migration documents and the 70-feature inventory/matrix exist. Status is conservative; implemented code is not automatically VERIFIED.
- Original Vitest reference: 44/44 passed; docs/evidence/original-tests.json. Original-derived fixtures cover Unicode project hashes, titles, refs, diffs and 25-provider/81-model catalog.
- Cargo workspace contains coded-core, coded-cli and coded-desktop. Stable Rust 1.97.1; dev/test debug=0, incremental=false, opt-level=1, strip=none to constrain disk and avoid the earlier objcopy corruption.
- Current default tests pass **72** on macOS arm64: 51 core, 17 CLI and 4 desktop; all features add the capture privacy test for **73**. Earlier x64 release platform checkpoint passed 59 tests. Final platform/UI gates remain open.

## Actual code state

### Shared core

Types/errors; config merging/persistence; catalog/modes; compatible path/session formats; permissions; bounded diff; OpenAI/Anthropic/Gemini HTTP/SSE; seven real filesystem/shell tools; prompt; real agent loop. Controlled test providers are only test fixtures.

The new client.rs runs Agent on a dedicated thread/current-thread Tokio runtime with bounded command/event/permission channels, real streaming, cancel, autosave, resume, clear, compact and fork. The integration test uses a real loopback HTTP SSE server, checks saved messages/fork/resume/clear, and catches the startup Ready race. Ready no longer clears active-turn state; explicit TurnFinished does. Disabled providers are rejected by HttpProvider::new. Session titles now use the compatible session_title helper.

OpenRouter discovery/cache is now wired into all three frontends and verified with eight controlled tests plus an executed original mapping oracle (four inputs). A new model_client.rs owns one discovery thread per frontend with one active request, one replaceable pending request and one latest response. Refresh cancels old work; generation checks discard obsolete results. Its ModelDiscovery instance keeps the bounded endpoint/auth-scoped cache across refreshes. Tests cover cache hit/force/clear/expiry-stale/error/cancel/scope/16-entry eviction/16 MiB rejection and a 100-refresh burst. Security/compatibility gaps remain in KNOWN_LIMITATIONS.md.

### CLI

The actual `coded` binary now builds (`cargo build -p coded-cli --bin coded`). main.rs routes init/models/doctor/help/version, compatible args, existing session load/latest fallback, model/mode, piped stdin, text/NDJSON and real interactive TUI. commands.rs creates project config atomically without clobbering it, lists connected/dynamic models, masks keys and diagnoses actual native/runtime/config/model/session readiness. routing.rs preserves original stdin joining. Unix SIGINT/SIGTERM cancellation has actual subprocess evidence (130 exit and NDJSON done/interrupted). Input cap is 32 MiB, documented security difference. `doctor` checks Rust native runtime instead of Node, an intentional dependency change.

TUI modules use Ratatui 0.30.2/Crossterm 0.29.0 and the shared Client. Actual implementation connects streaming, tools/permissions/diffs, cancel/pause, session save/resume/fork/clear/compact, mode/model/provider/key/theme/help overlays, a grapheme-aware multi-line editor/history, slash/file completion, source commands, real project/git/dependencies and sampled sysinfo metrics. None of this is a mock provider or canned production response.

**TUI parity remains IN_PROGRESS.** Full original Markdown/highlighting, exact layout/cards/sidebar/item-scroll, Fuse/keyword/recent scoring, @file preview, resource edge states, cost/sparkline/context visualizations, complete onboarding/auth recovery and remaining key/editor-review/dangerous-approval scenarios still need work. Do not silently treat the current rendering as full equivalence.

Native isolated PTY evidence (`scripts/verify_tui_pty.py`, docs/evidence/rust-tui-pty.json) now passes real HTTP SSE, permission/allow shell, cancel, autosave/clear/resume, help/mode/theme, Ctrl+W, 120×36 → 78×24 kernel resize, Ctrl+C exit, SIGTERM exit130 and exact terminal attributes restoration. Original Ink defaults to alternateScreen=false; Rust was corrected to use normal buffer too, and the PTY verifies no alternate-screen enter. Human-readable native screen captures: rust-tui-wide.txt, rust-tui-narrow.txt. The script contains a small test-only ANSI screen decoder, not application rendering logic.

The earlier model-discovery checkpoint passed full-workspace check and Clippy (all targets, capture enabled); current fmt and release core/CLI tests pass. Renew full check/Clippy before final delivery. A repeated CLI test build hit transient disk exhaustion; its retry passed. The earlier signal-test failure was a test-server TCP half-close mistake (server returned an empty response before the signal), corrected by keeping the response pending; real cancellation then passed.

### Desktop candidate

main.rs/app.rs/markdown.rs/prefs.rs compile using eframe 0.38 Glow and rfd. Actual code connects welcome/open/create/recents, config/worker, chat/tools/permissions/cancel/autosave, model/mode/settings/session/help/slash/theme workflows. Many parity details remain unfinished, including typography, rich selection/layout, modal focus/capture, native menu/state/platform semantics and remaining model/settings interaction details.

Earlier `cargo build -p coded-desktop` succeeded and file inspection confirmed Mach-O 64-bit arm64. target/ was once cleaned for CLI work; the native binary has now been rebuilt after ModelClient integration and actually exercised again. The debug executables were preserved under test-data/latest-dev before cleaning target for disk space; isolated debug .apps retain their respective hardlinked build inodes. Verified default release binaries are preserved at test-data/releases/aarch64-apple-darwin/ and test-data/releases/x86_64-apple-darwin/. target/ was cleaned after the arm64 release tests and currently contains x64 release build/test artifacts. The earlier broken 2.3KB artifact was rejected, cleaned and replaced; do not count that first build as a runtime success.

**Early UI gate has NOT passed**, but native runtime now has concrete evidence. Correct pre-swap capture under optional feature `capture` produced actual screenshots; the original EFRAME_SCREENSHOT_TO helper read after swap and was black. Welcome action layout was fixed, installed platform fonts replace built-in Ubuntu on macOS, bold uses native variable weight, true Modal backdrops replace free-floating windows, and saved dimensions now use inner size.

Native CUA inspection works after replacing the .app's executable symlink with a hardlink to the debug executable. Actual UI checks passed: native folder dialog, settings/Escape/input focus, local HTTP/SSE Unicode response, write_file result, Ctrl+C partial-stream cancel, shell permission/Allow Once/exit 0, autosave and clear → session reopen. Session JSON contains 14 messages and 80 input/60 output tokens. Evidence: docs/evidence/native-runtime-smoke.json. Transcript AX text selection was rejected and dragging did not establish selection; selection/copy remains unverified. Original comparison/theme/resize/accessibility checks remain.

Development helper scripts/native_smoke_server.py prepares test-data/native-e2e only and serves loopback port 18766. It provides controlled protocol responses solely for tests; all production provider/tool behavior remains real Rust. Provider config was explicitly placed in test-data/native-e2e/workspace/.coded/config.json. Actual CODED_HOME was test-data/desktop-home because LaunchServices cached old LSEnvironment; no production data was read/written. The smoke .app remains test-data/Coded Rust.app, bundle dev.coded.rust.smoke; refresh its hardlink after rebuilding, as Cargo replaces the executable inode.

Original unchanged renderer build remains under test-data/original-renderer. No original out/dist was changed. Optional-capture native build, cargo fmt check and workspace Clippy (all targets, capture enabled) pass. No new test count was claimed for UI changes; the last desktop-related workspace test run contained 40 tests; latest core/CLI run now contains 58. Test server was stopped after this checkpoint.

## Model discovery runtime checkpoint

- TUI PTY script now opens the real picker, filters and observes a model returned by HTTP GET /v1/models; existing stream/permission/cancel/resume/restore tests still pass.
- Fresh native CUA bundle test (`test-data/Coded Models.app`, dev.coded.rust.models) opened isolated models-desktop-home/workspace, showed Discovered fixture model, filtered it, selected openrouter/fixture/live-model and completed a local HTTP SSE turn. Saved session metadata has that model and two messages. Evidence native-model-discovery.json. No complete UI-gate claim follows from this narrow scenario.
- Actual public HTTPS catalog via `coded models`, env cleared and isolated home, returned 473 rows vs 9 curated OpenRouter models. Evidence openrouter-public-check.json and openrouter-public-models.txt. No credentials/user workspace data were sent and no completion request was made.
- Checkpoint evidence: checkpoint-model-discovery.json. Server/native test processes are closed. Original 93 files remain unchanged.

## Next actions

1. Finish remaining early native gate: selection/copy, original visual comparison, theme, scrolling/focus/resize/accessibility. Core streaming/approval/cancel/resume have actual native evidence. Reassess egui if substantial parity constraints cannot be met.
2. Continue core differential/security gaps: config numeric/null cases, path/session symlink races, regex resource bounds, data roundtrips and platform semantics. ModelDiscovery focused contracts/wiring are now implemented and tested.
3. Finish remaining full TUI/source interaction parity and broader CLI resume/error/color contracts, then all remaining desktop workflows.
4. Integrated data compatibility/security/performance and original regression; package/CI per macOS arm64/x64, Windows x64/ia32, Linux x64/arm64. macOS arm64 and x64 workspace releases now pass; x64 runtime evidence is from Rosetta, not native Intel hardware. No cross-platform runtime, live authenticated chat or installer verification is claimed. The public OpenRouter discovery endpoint has separate live evidence.
5. Complete README and final report only from actual evidence; significant work remains.

## Engineering and resources

- ConfigEnvironment snapshots env or takes explicit isolated values; tests must not mutate live process HOME/CODED_HOME.
- SessionStore takes explicit directory. Existing hash uses JS UTF-16 wrapping behavior. Atomic writes are restrictive and replace via unique sibling temp files.
- Shell cancellation uses Unix process groups; Windows taskkill path remains unexecuted.
- Disk is severely constrained (approximately 333MiB after x64 tests; inspect actual free space before any new build and preserve verified binaries before cleaning only own target). Only our generated target artifacts and the duplicate toolchain installed by this run have ever been cleaned. Never remove user files/preexisting dependencies/toolchains. Monitor disk and avoid concurrent large builds.
- No API key or live service is needed for existing tests. Credentials and private configs must stay out of output.
- Earlier model-discovery `cargo check --workspace --all-targets --features coded-desktop/capture` and matching Clippy with -D warnings passed. Current fmt, macOS arm64 workspace release and 59 core/CLI release tests pass; final check/Clippy still need renewal. A transient ENOSPC interrupted oracle generation, then retry succeeded; a flaky fixture accepted nonblocking sockets on macOS, corrected explicitly in CLI/client test servers. All build/test/server/PTY and owned native-test processes are stopped at this checkpoint.

## Platform/package checkpoint — verified progress, incomplete migration

- Full `cargo test --workspace --locked --release` passed 59 tests (48 core/11 CLI; desktop unit target and doc targets contain zero tests). Log: docs/evidence/workspace-release-tests.log. The default-feature arm64 workspace release also passed; actual CLI/native binaries are preserved under test-data/releases/aarch64-apple-darwin/.
- Current release PTY smoke passed all 17 checks, including actual catalog/SSE, permission, cancel, save/resume, resize, normal screen buffer and SIGTERM/terminal restoration. Harness now accepts --binary and records actual host, resolved binary and SHA-256; it no longer labels Linux runs as macOS.
- New packaging scripts, source-derived icon assets, LICENSE copy, per-user NSIS/AppImage definitions, isolated archive/install/GUI verifiers and six-target manual workflow template are prepared. Python syntax and YAML syntax/six-entry matrix checks pass; Windows PowerShell/NSIS runtime is NOT_RUN. The template is inside ProjectRust and is not an activated root workflow.
- macOS packaging failed before producing any DMG because dispatch 0.2.0's declared MIT notice text is missing from archive and pinned upstream source. Other target Cargo notice collections succeeded; native Linux dependency license review remains open. See docs/PACKAGING.md and exact package/platform logs. No external message or issue comment was sent.
- Windows ia32 check was attempted and failed due to missing Windows SDK windows.h in aws-lc-sys. The i686 std installed by this work was subsequently removed for space; existing macOS std targets were preexisting. Static CRT configuration and release GUI subsystem are implemented but not Windows-verified. Local Docker daemon is unavailable.
- The 14-case project-key oracle now executes unchanged original projectKey with both captured Node platform basename functions (save both references before changing the shared path export). Rust basename no longer normalizes away literal dot components. The extra test verifies both rules on macOS, without claiming Windows filesystem execution.
- x86_64-apple-darwin workspace release build PASSED, docs/evidence/release-macos-x64-build.log. Actual preserved CLI --version returned 0.1.0 under Rosetta. Its 17-check PTY smoke PASSED. First full x64 test compilation failed ENOSPC (workspace-macos-x64-release-tests.log); after own coded-core artifact cleanup and CARGO_BUILD_JOBS=1, the retry PASSED 59/59 tests (workspace-macos-x64-release-tests-retry.log). This is the same 59 tests on two architectures, not 118 distinct tests.
- Actual x64 production native binary was copied into test-data/Coded Rust x64.app with unique dev.coded.rust.x64-runtime ID, local ad-hoc signing and CODED_HOME=test-data/x64-native-home. CUA observed real rendered welcome and native folder dialog/cancel. Initial AX timeout recovered with a bundle-ID lookup. Welcome Settings did not open; source confirms both versions gate it away before a workspace. Full GUI and graceful shutdown remain unverified; the remaining owned PID was cleaned via SIGTERM after checking its exact executable path. The user's unrelated Electron Coded was untouched.
- x64 packaging was attempted and failed on the same dispatch notice gate before archive creation. No DMG was generated for either architecture. Windows/Linux execution and all real installer/upgrade validations remain open. Full fmt and Python syntax checks pass; current-source final full check/Clippy still need renewal.
- Current authoritative summary: docs/evidence/checkpoint-platform-packaging.json. Both verified default release binary sets are preserved under test-data/releases/<target>/. No live work handles remain; do not restart any completed/failed session. The newer welcome-settings checkpoint above supersedes the earlier missing-settings observation; continue its accessibility/selection/window-state gate, then complete TUI parity and data/security/performance checks. The packaging license blocker does not prevent these independent tasks.

## Resume

Read this file, KNOWN_LIMITATIONS.md and PARITY_MATRIX.md. Inspect actual running processes and disk; run source hash verifier. Continue implementation; do not restart discovery or claim completion from the scaffold/docs/tests alone.
