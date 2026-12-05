# Original project analysis

## Baseline

The authoritative original is the current working tree, including its preexisting modified and untracked OpenRouter files. The target is the existing empty `ProjectRust/` directory. Original file hashes and initial Git status are recorded alongside this document. 93 original files were indexed. Generated outputs, dependency installations, Git internals, caches and the target are excluded; the dependency lockfile is retained as dependency evidence.

## Architecture and lifecycle

Three TypeScript packages share neutral message, tool and event contracts. CLI loads layered configuration, selects workspace/model/mode/resume and routes to Ink TUI or headless streaming. Electron creates a hidden-inset window and exposes native services through isolated preload IPC. Agent caches system context, streams provider events, applies permissions and feeds sequential tool results back until completion, cancellation or the step limit. Shutdown aborts pending operations; terminal restoration and native window lifecycle require separate validation.

## Persistence and configuration

JSON only; no database/migration engine was found. CODED_HOME defaults to ~/.coded. Global config, workspace .coded/config.json, CODED_CONFIG and caller overrides merge in order; CODED_MODEL/THEME follow. Presets supply env references and endpoints. Modes replace per ID; provider fields merge per ID; permission arrays replace. Sessions use UTF-16 signed 32-bit project hashes, timestamp/random IDs, atomic rename, descending updatedAt, parent IDs and optional usage. Desktop preferences use Electron's coded-desktop store in the OS app data directory, distinct from CODED_HOME.

## Integrations

OpenAI-compatible chat completions, Anthropic Messages and Gemini SSE; OpenRouter live models/cache. The catalog includes 25 provider presets, arbitrary compatible endpoints and custom models. External dependencies include user shell, Git, optional ripgrep, editor, native dialogs, clipboard/window management and Electron encryption hooks. No MCP server/client, authentication provider, SQL database, websocket service or web-fetch tool exists in inspected source; do not invent one.

## UI

TUI is a fixed adaptive dashboard with Turkish commands and a real resource rail. Desktop is HTML/CSS with a 280px sidebar, default 1200x800 window, native platform UI font, monospace code, violet/mint theme tokens, 120ms transitions and modal workflows. Terminal Markdown is more capable than desktop Markdown. Detailed behaviors are in FEATURE_INVENTORY.md.

## Confirmed original defects and documentation mismatches

- File completion allows eight choices but renders only completions.slice(0,6).
  Selecting the seventh/eighth choice therefore loses the visible highlight.
  Rust scrolls the six-row file list to retain the selection; the eighth choice
  and its preview have actual PTY evidence. Source: PromptInput.tsx.

- Headless CLI selects the resumed session's model/mode in index.ts but omits
  the session from HeadlessContext and Agent initialization in headless.ts.
  Consequently the prior messages and usage are discarded. Actual original
  source CLI runs confirmed this for explicit/latest/continue cases. Rust
  intentionally retains the loaded messages and cumulative usage. See
  cli-resume-cross-process.json for 20 runs/132 checks and precise scope.

- WelcomeScreen advertises Settings, but App.tsx's welcome key listener handles
  only Ctrl/Meta+O and Ctrl/Meta+N, and the welcome early return excludes the
  SettingsModal. The initial Rust candidate reproduced that defect. Its new global-settings
  flow now supports Ctrl/Command+, before workspace selection; native checks
  verified theme save/reload and restart persistence. This is an intentional
  defect repair. Full modal accessibility/visual parity remains a separate gate.

- Desktop App calls listSessions/loadSession but preload does not expose them. The resume handler updates visible items/model without restoring the agent's conversation. Desktop has no session-save call.
- Desktop model selection changes displayed modelRef without replacing the existing agent. Settings reload configuration without refreshing its agent.
- SettingsModal drops enabled from save-provider payload, breaking disconnect/local opt-in.
- Desktop slash completions advertise commands but send forwards all text to the agent.

- Desktop InputArea applyCompletion appends the full insertion to the entire
  input for a nonempty query: /he becomes /he/help, and a middle-of-text /mo
  appends /mode after the suffix. The unchanged handler was executed to confirm
  these outputs (original-desktop-completion.json). Rust replaces only the
  slash token before the caret and retains prefix/suffix; this is an intentional
  repair. The original 11 completion choices/order, ASCII matching and
  case-insensitive prefix filtering are preserved. Extra executable commands
  remain available through Help without being added to this source menu.

- README claims encrypted key storage, but actual config-store writes plain JSON mode 0600; encryption IPC hooks are not used in settings.
- Documentation says permission lists are glob patterns; actual engine matches exact tool/category names.

Rust should provide functional intended workflows and document these fixes, rather than copying confirmed defects. No original files will be repaired in place.

## Build and platform scope

pnpm/tsc, Ink/React, Electron/Vite and electron-builder. Declared distributions: macOS x64/arm64 DMG, Windows x64/ia32 NSIS, Linux x64/arm64 AppImage. These are declarations, not verified executions. No CI workflow exists in the indexed tree. Original tests cover core paths, diffs, permission precedence, scripted agent and provider catalog/OpenRouter contracts; TUI/desktop have no automated source tests.

## Discovery limitations

Source behavior has been inspected; original 44-test suite passes. GUI/runtime/performance baselines are not yet measured. Dependency lockfile will be summarized separately. Live APIs, platform packages and accessibility remain unverified.

## Observed transcript resume metadata loss

Original App.tsx convertMessages reconstructs tool output and call summary but
omits diff/stats/duration present in ToolResult metadata. Live toolItemFromResult
retains those fields. Rust reconstructs both live and resumed tool cards from
actual result metadata, preserving the saved session format while repairing
that presentation loss. Source helper and isolated runtime comparisons are
recorded in checkpoint-tui-transcript.json. Absent saved timestamps continue
the original current-local-clock fallback.


## Context retention edge defects

The unchanged Agent source was executed for 200 preparation and 120 retention
cases (original-context.json). retainRecent(0) uses slice(-0), keeping most
history instead of clearing it; 18 nonempty outputs demonstrate the defect.
Rust already cleared zero-count retention and now has explicit regression
coverage. The original early return for history shorter than count can also
retain leading orphan tool results (six cases). Rust now removes leading tool
results even without reducing the requested suffix. Usage totals remain intact.

Preparation preserves the source 8000-token minimum and 80% context estimate,
old write/edit body omission, 4000-UTF16-unit old tool clipping and last-eight
recent boundary. It retains the source oversized-last-two behavior; pairing
cleanup can produce fewer than two messages. This is a best-effort selection
rule rather than a strict guarantee every request fits the model window.
