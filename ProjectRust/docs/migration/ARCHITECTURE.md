# Rust architecture

Glob discovery uses a Rust picomatch compiler plus WalkDir. A checked static
prefix narrows traversal, while non-globstar patterns bound directory depth.
Explicit inside directory links are allowed as roots; discovered links remain
unfollowed. UTF-16 code units map injectively into regex input scalars for
JavaScript wildcard/class behavior, while results retain original names and
UTF-16 sort order. Numeric/alphabetic ranges expand before compilation, with
bounded total size/nesting and checked arithmetic. The default fancy-regex
backtracking limit converts excessive matching work into a tool error. Existing
check/open symlink races and complete grep resource limits remain open.

Project context loading runs blocking filesystem work concurrently with cancellable
Git queries. Instructions retain source order, decode malformed UTF-8 with
replacement, use ECMAScript whitespace and the existing 8000 UTF-16-unit
truncation helper. Directory entries sort raw names before the 40-entry limit
and directory suffix decoration. Fixed relative instruction names do not require
HOME; existing workspace boundary checks still apply. Unix release uses safe
nix uname; Windows uses safe windows-version OsVersion::current and formats
major.minor.build. No application unsafe code was added. Windows execution and
atomic filesystem race resistance remain separate gates.

## Native dialog semantics and shutdown state

Settings and permission dialogs share `show_modal`. It provides an accessible
name and explicitly attaches the measured frame and modal marker to the egui
AccessKit dialog node. Hover-only areas otherwise lacked the native bounds
needed to expose their children on this host. Headless tests traverse actual
egui output for both dialogs; native observations are tracked separately.

The optional capture feature can emit semantic traces when CODED_AX_TRACE_TO
and CODED_HOME are explicitly supplied. The canonical destination parent must
be inside CODED_HOME. Atomic writes use 0600 on Unix; only IDs, roles, labels,
bounds, child IDs and visibility flags are written, never input values. A test
checks password-value omission and refusal of external paths. Default builds
contain neither this trace hook nor screenshot instrumentation.

Desktop preferences retain Electron's outer window dimensions and position.
On initial native geometry availability, measured chrome is subtracted before
requesting egui's inner size. Later frames cache outer bounds; on_exit saves
them even when native Quit skips the Close UI event. Unknown/minimized geometry
does not replace the saved bounds. Runtime and platform verification remain
separate from the synthetic persistence tests.

## Settings before workspace selection

The native welcome screen uses `config::load_global`: defaults, global config,
explicit CODED_CONFIG and environment overrides. It deliberately omits the
launch directory's project config. The existing workspace loader shares the
same validation/normalization path and retains the global → project → explicit
→ caller → environment order.

The desktop can show/save/reload settings with no workspace, agent or model
discovery worker. Opening a workspace then loads its project layers and creates
the ordinary shared-core client. Provider/theme edits retain unknown global
fields and surface load/save errors. Global settings access repairs the original
welcome screen's advertised but inaccessible Settings shortcut; native runtime
verification is tracked separately from the configuration tests.

A Cargo workspace shares a coded-core library between coded-cli and coded-desktop. Start with modules for types, configuration/catalog, paths/sessions, permissions, providers/SSE, tools/diff and agent/prompt. Split into additional crates only if real dependencies justify it.

UI commands initiate operations on an owned agent worker. Typed events travel over bounded channels; permission requests use one-shot answers. Cancellation must wake HTTP, process and permission waits. CPU/blocking filesystem work is kept off UI/runtime workers. Do not hold locks over await or spawn unbounded tasks.

Serialization preserves original camelCase fields and message roles. Existing data is read/written directly in production with one application version writing at a time; tests pass explicit isolated roots. Session writes are atomic and restrict permissions. Invalid identifiers and symlink escapes are rejected. Any security-driven incompatibility is documented with a recovery path.

The development-only session_bridge example exposes actual store operations to
the interoperability script; it is not an application entry point or runtime
protocol. The matching TypeScript bridge imports unchanged original source.
The driver starts one process at a time against a shared temporary data copy,
matching the accepted single-writer usage. Evidence distinguishes store-layer
compatibility from frontend resume and native platform behavior.

CLI and desktop retain their observable contracts. Desktop native rendering reproduces original CSS measurements/tokens; it does not embed JavaScript. egui/eframe is provisional until the representative streaming/permission/session/selection/focus gate passes.

## Frontend implementation checkpoint

The command palette is a separate Ratatui widget. It uses the original 74-column
argument threshold, 104-column category threshold, compact hint threshold of
86 columns and 4–10 visible rows derived from terminal height. The selected
window is centered/clamped with the original formula. Header/result count,
argument/name/description/category columns, theme-specific category colors,
footer navigation and zero-result content are rendered directly in Rust.
Small buffers are clipped safely; display controls are removed and tabs retain
indentation as four spaces.

File mentions use the original whitespace/@ token boundary, eight matches and
the explicit original ignore patterns, with hidden entries and symlinks omitted.
The catalog retains the first 4,000 paths in JavaScript UTF-16 sort order;
a bounded ordered map avoids retaining every path. A directory ending in .lock
is traversed while .lock files are omitted, matching executed fast-glob evidence.
Rust target directories remain eligible, as in the original.

PreviewCache keys include workspace, query and selected candidate. It reads
regular files through shared path checks, decodes UTF-8 with replacement and
displays the first ten lines. Reads are capped at 64 KiB plus one detection byte
rather than loading an entire file as the original does. This is an intentional
resource bound; truncation remains visible. Known symlinks/escapes are refused,
but the shared check/open race is not solved by these checks. Slow filesystem
IO and other OS semantics remain separate verification work.

The six-row file list scrolls to retain the selected seventh/eighth result.
The original renders only its first six matches despite allowing eight choices;
retaining selected-row visibility is an intentional usability repair.

Slash-command search lives in coded-cli::tui::commands. The fixed registry
retains original names/order, argument hints, descriptions and search keywords.
Ranking prioritizes exact/prefix/name/keyword/argument/description matches,
then fuzzy name matches; ties use the five-entry recent-command list. The
fuzzy matcher uses bounded UTF-16 dynamic programming for these short names,
with the original 0.4 error threshold and location-independent ranking. No
JavaScript or Fuse runtime is embedded in Rust.

The original Fuse-based function is executed only by a development oracle.
Its 675 queries across three incremental recent-command phases produce 2,025
comparison cases, covering keyword/description/argument searches, case/trim,
single edits/transpositions and recency updates. The live TUI uses this search
and marks executed commands. Source-formula, widget-buffer, Node file-oracle
and actual PTY checks validate the newer palette and file preview separately.
Full-screen original Ink visual comparison and platform behavior remain open.

The `coded` binary routes utility commands, headless streams and the interactive Ratatui/Crossterm TUI. The TUI shares Client with the native GUI, keeps its editor cursor at UTF-8 grapheme boundaries and uses cell widths for display. Native terminal events remain on the UI loop; Agent and real HTTP/tools remain in the shared worker. sysinfo samples actual memory/self-RSS/load every two seconds. CLI signals cancel the active operation and allow the terminal guard to restore raw/cursor/paste state.

Original Ink uses alternateScreen=false; Rust initializes a fullscreen viewport in the normal buffer rather than changing that interaction. Development-only Python scripts create isolated PTYs and local HTTP contract servers; they are not runtime logic or provider replacements.

## Terminal Markdown rendering

coded-cli::tui::markdown separates source-derived block parsing, styled inline
and cell-aware layout, and syntax highlighting. Assistant history and streaming
content share MarkdownCache, keyed by text/width/theme/NO_COLOR. It retains at
most 32 entries and an estimated 8 MiB including owned Line/Span/text/key data;
oversized renders are returned without retention. NFC, grapheme widths and
eight-column tab stops match the executed Ink wrapping fixtures.

Two-face supplies embedded Sublime grammars to Syntect with fancy-regex only;
no Oniguruma native runtime is included. HighlightLines preserves multiline
lexer state. Original highlight.js categories guide the ANSI theme, but exact
lexer/color parity remains unverified and 112 original language names are still
unsupported. Unknown/disabled/error inputs and code above 256 KiB or with lines
above 16 KiB retain plain text. Unicode tables use terminal cells rather than
source JavaScript UTF-16 lengths. Display controls are filtered before drawing.

The development syntax_assets example exports the actual embedded syntax
acknowledgements and reports name coverage. The notice collector requires
version/asset/text hashes before including those notices in package material.
The example is not an application command or production JavaScript dependency.

## Terminal usage accounting

UsageTracker receives TurnStart/Text/TurnEnd from the shared agent worker.
It stores cumulative start counters and per-turn nonnegative deltas; resume
snapshots replace the visible counters while process-local turn history is
retained as in the original TUI. UTF-16 output units and elapsed time produce a
rounded estimate with a 0.2-second floor, updated only on new text rather than
decaying at each frame. It is an output-growth estimate, not provider token
instrumentation. Real provider usage remains the cumulative counter authority.

Token abbreviations and cost strings use ECMAScript-compatible binary-float
fixed rounding. Ordered cost patterns retain the source's rough table; unknown
models and local models have separate notices. Costs are not current quotes.
Context status/sidebar bars use the configured contextTokens budget, not model
catalog capacity; total counters saturate rather than overflow. Full original
status/sidebar layout and platform checks remain separate gates.

## Terminal permissions and review

PermissionUi owns append-only typed confirmation, diff offset/expansion and a
cached parsed/paired Diff View. New Permission events replace this state before
rendering. Key actions yield an answer, review request or no action; only an
explicit answer consumes the pending one-shot sender. Paste follows the same
single-key routes or the bounded dangerous-input path. Empty warning strings
remain ordinary prompts, matching JavaScript truthiness.

Diff rows retain source hunk numbering and removal/addition pairing order;
paired changed middles use inverse spans. Safe terminal display filters control
characters and expands tabs. The prompt reserves approval controls before diff
space, keeping them visible at 70x18. Expanded rendering remains bounded by the
available screen; full source long-diff interaction and exact frames remain a
gate. Lone UTF-16 surrogates cannot be retained by Rust String.

Review writes a private tempfile containing the actual diff or summary plus
pretty JSON, suspends raw IO, invokes VISUAL then EDITOR then the platform
default, restores raw IO and drops the file. The edited temporary content is
never loaded into pending action arguments. A forced fullscreen repaint uses
terminal dimensions and buffer invalidation; it avoids Terminal::clear's
cursor-position query, so a terminal without that response can return safely.
Windows editor shell semantics still require implementation/runtime review.

## Chronological terminal presentation

Timeline owns UI items independently of the shared model's message context.
Live timestamps are assigned on user/assistant/tool events. Tool summaries map
actual calls to results; stats/duration/diff are read from real ToolResult
metadata, and parsed/paired diffs are cached per card. Notices/errors remain
between the events that produced them rather than being appended after all
messages. Markdown history and streaming still share the bounded render cache.

Initial/resume/clear use an expected-message snapshot to synchronize the UI;
submission is held until it arrives. Ordinary Ready/configure/compact updates
change model/usage state without replacing visible items. Model context can
therefore compact while the visible history remains. Resume reconstructs calls
and retains saved metadata, repairing the original presentation loss without
changing the session format. Missing timestamps use the source local-now clock.

Rounded user/error frames and assistant/tool headers use styled terminal cells.
Finished tools use source duration formatting; running elapsed/spinner/progress
use their separate source rules. Output strips successful shell headers, keeps
error headers, reports hidden lines and expands globally through Alt+D or
/verbose. Diff takes precedence over ordinary successful output; errors can
retain both. Generic values in call/stat summaries follow source string rules.
Chrono is a direct CLI dependency already present through core; no new locked
third-party version was selected. Exact frame/item-window/edge/platform parity
remains an explicit gate rather than an inference from these module checks.

## Item-based transcript window

window.rs estimates source heights from raw UTF-16 text with the original ANSI
strip pattern and minimum-width clamps. Tools use original raw output/diff
line caps. Index zero represents the source banner at six estimated rows.
Selection walks backward from the end minus an item offset and always retains
one oversized item; an offset beyond all entries returns the source empty view.
The renderer formats only selected items, avoiding full-history Markdown work.

Page/control-arrow and existing wheel paths change the offset by three items.
Resize, actual prompts and clear/resume reset it; slash commands preserve it.
Navigation hints are reserved before cropping overflowing selected content.
Exact original overflow frames and full pane/composer/sidebar geometry remain
separate work. No speed or memory improvement is claimed without measurement.

## Main TUI sizing intent and physical fit

Geometry separates source sizing calculations from bounded terminal rectangles.
Logical input lines determine the 4–9 row base composer independently of cursor
position. Slash/file activity requests 18 extra rows; header/status use four
rows. A 36-column rail plus one gap appears at 104x26 unless a modal is active.
Source pane/inner width and minimum-height estimates are retained for comparison.

Physical fitting keeps all areas inside the terminal. On short screens it
reduces completion reserve before sacrificing the source minimum main area,
while retaining the base input. The popup can use available rows above input.
Modal state removes rail and composer rectangles. Input content reserves a hint
footer and scrolls with the caret when it exceeds its bounded viewport. This
is not a claim that original oversized eight-line/soft-wrap rendering or
original overflow behavior is fully reproduced; those remain comparison gates.


## Configuration schema normalization

Core configuration separates the raw persistence document from validated runtime
layers. Runtime layers select the original schema's known fields, normalize
recognized positive integers through JavaScript binary64 semantics and reject
known nulls/types. Raw settings updates preserve unknown fields and validate the
complete resulting configuration before atomic replacement. Counters use u64;
maxOutputChars converts to usize only when slicing actual text, saturating at
host address capacity. Source-valid values at or above 2^64 remain unsupported
and are reported as explicit configuration errors. No dependency was added.


## Agent history ownership

Agent initialization moves its initial messages into the active history instead
of storing a second deep copy in options. Context preparation uses borrowed
unchanged messages and owns only compressed variants while choosing a suffix;
retained provider messages become owned at the request boundary. Old write/edit
payloads are replaced before cloning, and old tool text is clipped before its
result is reconstructed. Saved history is unchanged by request preparation.
retain_recent removes leading tool results even when the requested count exceeds
history length, and leaves usage totals unchanged. The source-compatible 8000-token
minimum budget and oversized last-pair behavior are documented in the analysis.
