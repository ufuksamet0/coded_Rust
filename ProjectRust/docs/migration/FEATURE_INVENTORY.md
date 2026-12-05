# Feature inventory

Source-derived starting inventory; refine rows if discovery finds distinct behaviors. Never change granularity to raise parity.

## F001: config layers

Source: `packages/core/src/config.ts`. Defaults then global, workspace, CODED_CONFIG, overrides, CODED_MODEL and CODED_THEME.

Verification: config contracts with isolated directories.

## F002: config validation

Source: `packages/core/src/config.ts`. Validate fields/ranges and retain errors with source path.

Verification: config contracts with isolated directories.

## F003: provider normalization

Source: `packages/core/src/config.ts`. Resolve env:/dollar secrets, aliases and base URL defaults.

Verification: config contracts with isolated directories.

## F004: provider connections

Source: `packages/core/src/config.ts`. Keys or explicit local opt-in; disabled takes precedence.

Verification: config contracts with isolated directories.

## F005: provider settings persistence

Source: `packages/core/src/config.ts`. Atomic restrictive global JSON updates, connect/disconnect and default model.

Verification: config contracts with isolated directories.

## F006: custom modes

Source: `packages/core/src/config.ts`. Merge custom definitions with build/plan defaults.

Verification: config contracts with isolated directories.

## F007: model references

Source: `packages/core/src/models.ts`. Split first slash and infer bare Claude/GPT/Gemini/local names.

Verification: catalog fixtures and HTTP contract server.

## F008: model catalog

Source: `packages/core/src/models.ts`. Preserve all curated provider/model metadata plus custom models.

Verification: catalog fixtures and HTTP contract server.

## F009: OpenRouter discovery

Source: `packages/core/src/models.ts`. 15s timeout, hourly cache, stale fallback, metadata mapping.

Verification: catalog fixtures and HTTP contract server.

## F010: OpenAI streaming

Source: `packages/core/src/providers/openai.ts`. Chat completions, fragmented tool arguments, reasoning parameters, usage fallback.

Verification: local HTTP stream contracts and optional live validation.

## F011: Anthropic streaming

Source: `packages/core/src/providers/anthropic.ts`. Messages blocks, tool-use/result conversion and stream usage.

Verification: local HTTP stream contracts and optional live validation.

## F012: Google streaming

Source: `packages/core/src/providers/google.ts`. Gemini contents, function calls/responses, schema filtering and blocked prompts.

Verification: local HTTP stream contracts and optional live validation.

## F013: HTTP errors and SSE

Source: `packages/core/src/providers/http.ts`. Auth/rate/server errors; CRLF, multi-line data and fragmented UTF-8.

Verification: local HTTP stream contracts and optional live validation.

## F014: turn lifecycle

Source: `packages/core/src/agent/agent.ts`. Single active run; text/tool events, empty response and max-step errors.

Verification: agent integration and cancellation tests.

## F015: tool feedback

Source: `packages/core/src/agent/agent.ts`. Sequential tool execution, call deduplication, malformed/unknown calls.

Verification: agent integration and cancellation tests.

## F016: context budgeting

Source: `packages/core/src/agent/agent.ts`. 80% context budget, old payload compression, no orphan results.

Verification: agent integration and cancellation tests.

## F017: usage and reset

Source: `packages/core/src/agent/agent.ts`. Cumulative max-per-request usage, reset and retain-recent.

Verification: agent integration and cancellation tests.

## F018: system prompt

Source: `packages/core/src/agent/agent.ts`. Environment, git, project entries and instruction files.

Verification: agent integration and cancellation tests.

## F019: cancellation

Source: `packages/core/src/agent/agent.ts`. Abort stream/tools/permissions and restore idle.

Verification: agent integration and cancellation tests.

## F020: permission precedence

Source: `packages/core/src/permissions.ts`. Config deny, mode availability, config/auto allow, category policy, session grant, explicit flags.

Verification: decision table regression tests.

## F021: permission preview

Source: `packages/core/src/permissions.ts`. Summaries/diffs/warnings and preview failure fallback.

Verification: decision table regression tests.

## F022: session approvals

Source: `packages/core/src/permissions.ts`. Allow once, always per tool, deny; clear session approvals.

Verification: decision table regression tests.

## F023: workspace path safety

Source: `packages/core/src/utils/paths.ts`. Reject traversal and symlinks escaping workspace including nonexisting descendants.

Verification: roundtrip fixtures and path attacks.

## F024: session identity

Source: `packages/core/src/agent/session.ts`. Original UTF-16 signed hash and sanitized session identifiers.

Verification: roundtrip fixtures and path attacks.

## F025: session persistence

Source: `packages/core/src/agent/session.ts`. Read/list/save/latest/delete/fork, atomic JSON and sorting.

Verification: roundtrip fixtures and path attacks.

## F026: session metadata

Source: `packages/core/src/agent/session.ts`. Timestamps, title, parent ID and cumulative usage.

Verification: roundtrip fixtures and path attacks.

## F027: read_file

Source: `packages/core/src/tools/fs.ts`. Numbered lines, offsets, limits, binary and 2MB checks.

Verification: isolated filesystem/process tests and differential fixtures.

## F028: list_dir

Source: `packages/core/src/tools/fs.ts`. Sorted depth-limited tree and 300-entry cap.

Verification: isolated filesystem/process tests and differential fixtures.

## F029: glob

Source: `packages/core/src/tools/fs.ts`. Ignore patterns, no symlink following, sorted 200 results.

Verification: isolated filesystem/process tests and differential fixtures.

## F030: grep

Source: `packages/core/src/tools/fs.ts`. ripgrep path, case/glob/max-results and fallback regex scan.

Verification: isolated filesystem/process tests and differential fixtures.

## F031: write_file

Source: `packages/core/src/tools/fs.ts`. Create/overwrite, size limits and diff metadata.

Verification: isolated filesystem/process tests and differential fixtures.

## F032: edit_file

Source: `packages/core/src/tools/fs.ts`. Exact unique replacement or replace_all with previews.

Verification: isolated filesystem/process tests and differential fixtures.

## F033: run_command

Source: `packages/core/src/tools/shell.ts`. Shell flags/environment, bounded output, timeout and process-tree cancellation.

Verification: isolated filesystem/process tests and differential fixtures.

## F034: diff generation

Source: `packages/core/src/utils/diff.ts`. Prefix/suffix/LCS, bounded large rewrites and unified hunks.

Verification: isolated filesystem/process tests and differential fixtures.

## F035: CLI arguments

Source: `packages/cli/src/args.ts`. All flags, aliases, equals syntax, positional prompt and unknown-option errors.

Verification: binary contract tests and original comparison.

## F036: CLI utility commands

Source: `packages/cli/src/index.ts`. help/version/init/models/doctor and exit status.

Verification: binary contract tests and original comparison.

## F037: CLI input routing

Source: `packages/cli/src/index.ts`. TTY detection, piped input joining, explicit print and initial interactive prompt.

Verification: binary contract tests and original comparison.

## F038: headless text

Source: `packages/cli/src/headless.ts`. Streaming stdout and progress stderr.

Verification: binary contract tests and original comparison.

## F039: headless NDJSON

Source: `packages/cli/src/headless.ts`. Event names/payloads, final usage/messages and interrupt exit 130.

Verification: binary contract tests and original comparison.

## F040: CLI resume

Source: `packages/cli/src/index.ts`. Explicit ID, latest/continue and graceful load errors.

Verification: binary contract tests and original comparison.

## F041: TUI dashboard

Source: `packages/cli/src/tui/App.tsx`. Fixed header/transcript/input/status with right rail >=104x26.

Verification: PTY, screenshots and interaction recordings.

## F042: TUI responsive layout

Source: `packages/cli/src/tui/App.tsx`. Height windowing, scroll offsets and resize reset.

Verification: PTY, screenshots and interaction recordings.

## F043: TUI editor

Source: `packages/cli/src/tui/App.tsx`. Multiline, cursor movement, word/line deletion and history.

Verification: PTY, screenshots and interaction recordings.

## F044: TUI completions

Source: `packages/cli/src/tui/App.tsx`. Fuzzy Turkish slash palette, recent ranking and @file preview.

Verification: PTY, screenshots and interaction recordings.

## F045: TUI slash commands

Source: `packages/cli/src/tui/App.tsx`. help/mode/model/providers/keys/theme/verbose/clear/compact/usage/fork/sessions/resume/init/exit.

Verification: PTY, screenshots and interaction recordings.

## F046: TUI permission UI

Source: `packages/cli/src/tui/App.tsx`. y/a/n, expanded diff, scrolling, editor review and typed dangerous confirmation.

Verification: PTY, screenshots and interaction recordings.

## F047: TUI transcript

Source: `packages/cli/src/tui/App.tsx`. Timestamp cards, tool summaries, duration/diff/output expansion.

Verification: PTY, screenshots and interaction recordings.

## F048: TUI Markdown

Source: `packages/cli/src/tui/App.tsx`. Fences/highlight, inline styles, tables/tasks/quotes/rules.

Verification: PTY, screenshots and interaction recordings.

## F049: TUI dashboard data

Source: `packages/cli/src/tui/App.tsx`. Real project/dependencies/git and sampled CPU/RAM/RSS.

Verification: PTY, screenshots and interaction recordings.

## F050: TUI keybindings

Source: `packages/cli/src/tui/App.tsx`. Ctrl+C/L/P/D, Shift+Tab, Alt+D/2/3/4, page and ctrl-arrow scrolling.

Verification: PTY, screenshots and interaction recordings.

## F051: TUI usage

Source: `packages/cli/src/tui/App.tsx`. Token rate, context bar, cost estimates and per-turn sparkline.

Verification: PTY, screenshots and interaction recordings.

## F052: TUI onboarding

Source: `packages/cli/src/tui/App.tsx`. Provider/key/local endpoint/model setup and auth recovery.

Verification: PTY, screenshots and interaction recordings.

## F053: TUI themes

Source: `packages/cli/src/tui/App.tsx`. Persist dark/light; original auto behaves as dark.

Verification: PTY, screenshots and interaction recordings.

## F054: desktop welcome

Source: `packages/desktop/src/renderer/App.tsx`. Open/create workspace, recent five and keyboard shortcuts.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F055: desktop window state

Source: `packages/desktop/src/main/index.ts`. Bounds/maximization persistence, macOS activation/close behavior.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F056: desktop recents

Source: `packages/desktop/src/main/index.ts`. Normalize, deduplicate and retain ten workspaces.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F057: desktop sidebar

Source: `packages/desktop/src/renderer/App.tsx`. Workspace/model/mode, sessions and settings actions.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F058: desktop transcript

Source: `packages/desktop/src/renderer/App.tsx`. Messages, streaming, tool output 8/300, diffs and word highlights.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F059: desktop composer

Source: `packages/desktop/src/renderer/App.tsx`. Multiline history/slash completion, disabled states and 100-history cap.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F060: desktop permission

Source: `packages/desktop/src/renderer/App.tsx`. Deny/once/always, summary/reason/warning and diff.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F061: desktop model picker

Source: `packages/desktop/src/renderer/App.tsx`. Connected providers, tabs/search, counts/loading/empty/error.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F062: desktop mode picker

Source: `packages/desktop/src/renderer/App.tsx`. Built-in and custom modes with active indication.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F063: desktop sessions

Source: `packages/desktop/src/renderer/App.tsx`. Session list/load/resume and errors.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F064: desktop settings

Source: `packages/desktop/src/renderer/App.tsx`. Provider connect/disconnect, key visibility, endpoint, themes and advanced info.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F065: desktop status

Source: `packages/desktop/src/renderer/App.tsx`. Mode/model, state, tok/s, context bar and last tool.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F066: desktop style

Source: `packages/desktop/src/renderer/App.tsx`. 280px sidebar, palette/fonts/spacing, modal sizing/transitions and light theme.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F067: desktop native bridges

Source: `packages/desktop/src/main/index.ts`. File dialogs, external URLs, filesystem/process operations and encryption hooks.

Verification: native runtime + screenshot/keyboard/accessibility tests.

## F068: cross-platform packages

Source: `packages/desktop/package.json`. macOS x64/arm64 DMG, Windows x64/ia32 NSIS, Linux x64/arm64 AppImage.

Verification: target builds/install smoke and baseline hash verification.

## F069: release documentation

Source: `README.md`. Build/run/install/test/migrate/rollback/troubleshoot and final evidence.

Verification: target builds/install smoke and baseline hash verification.

## F070: source preservation

Source: `README.md`. No original file changes including preexisting dirty/untracked changes.

Verification: target builds/install smoke and baseline hash verification.
