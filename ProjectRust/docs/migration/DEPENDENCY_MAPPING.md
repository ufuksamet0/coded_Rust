# Dependency mapping

## Glob compatibility checkpoint

The direct globset edge is replaced by locked picomatch-rs 0.1.0 (MIT) and its
fancy-regex 0.14.0 dependency (MIT). Existing syntax dependencies also use a
separate fancy-regex version. The Rust port compiles picomatch patterns; the
adapter preserves fast-glob negative-task/range rules and JavaScript UTF-16
matching, with explicit compilation limits. It compiles on the workspace
Rust 1.97.1 host; picomatch-rs does not declare an MSRV. No application unsafe
code or Node runtime dependency is introduced. The package archive omits its
license text; the collector cache preserves the full MIT notice from published
VCS revision ceb39c90fc719fbbab79216a139f31c174272ed3 with URL/SHA provenance.

All four dependency notice collections were rerun: Windows x64/ia32 324 each,
Linux x64/arm64 405/404. Artifact/license hashes are in
docs/evidence/glob-platform-notices.json. This is not target compilation proof.
Primary source: https://github.com/Maidang1/picomatch-rs .

## System prompt native OS release checkpoint

Existing Unix nix 0.32.0 enables its `feature` feature for the safe uname API.
Windows-only windows-version 0.101.0 adds windows-link 0.101.0; both Microsoft
packages declare MIT OR Apache-2.0 and Rust 1.85. Cargo metadata and installed
source/license texts were reviewed. OsVersion::current wraps RtlGetVersion;
major.minor.build matches libuv os.release formatting. Application unsafe_code
remains forbidden. Actual Windows compilation/runtime still require a runner.
Primary references: https://github.com/microsoft/windows-rs and
https://github.com/libuv/libuv/blob/v1.x/src/win/util.c .

Current Windows x64/ia32 notices cover 324 packages each, including these two
new Windows-only packages. Roundtrip-verified gzip artifacts and individual
license hashes are in docs/evidence/prompt-platform-notices.json. Earlier 322
package Windows reports below are historical; Linux 405/404 reports retain
their prior source scope. Notice collection is not compilation evidence.

| Original | Rust choice / candidate | Reason | Verification |
|---|---|---|---|
| TypeScript interfaces / Zod | Serde + explicit validation | Preserve wire names and constrain domain data | Pending config/type tests |
| Node async streams/process/files | Tokio | Async network, cancellation, process lifecycle | Current registry metadata checked; integration pending |
| fetch | Reqwest + Rustls | Streaming HTTP/TLS without Electron | Select current stable after metadata check |
| React/Ink | Ratatui 0.30.2 + Crossterm 0.29.0 | Fixed terminal layout and input events | Native macOS arm64 PTY stream/permission/session/resize/restore scenarios pass; full parity gate pending |
| Electron/React | egui/eframe first candidate | Accepted all-Rust UI, native windows/accessibility | Early parity gate pending |
| fast-glob | picomatch-rs 0.1.0 + WalkDir | Source-compatible patterns and UTF-16 matching; checked explicit roots | 112 source cases on full/portable host fixtures; runtime platform gates open |
| JS regex fallback | compatibility-capable regex engine to evaluate | Preserve lookaround/backreference semantics safely | Pending syntax/time limits review |
| custom diff | Rust bounded LCS | Preserve tie-break/hunk output | Differential fixtures pending |
| Fuse.js | Rust command scoring | Preserve Turkish/name/keyword/recent ranking | Source fixture comparison pending |
| electron-store | Compatible native JSON adapter | Preserve desktop preferences | OS path verification pending |
| safeStorage hooks | OS native credential adapter if reachable | Preserve actual contracts without exposing keys | Source usage and format investigation pending |

Official sources checked: https://docs.rs/eframe/latest/ (0.38.0), https://docs.rs/reqwest/latest/ (0.13.5), https://docs.rs/serde_json/latest/ (1.0.154), https://github.com/tokio-rs/tokio/releases . The local registry is the authority for available versions; Cargo.lock will pin selected versions. Check license and MSRV using cargo info, not search snippets. Eframe remains gated; no platform or performance claims follow from a library existing.

## Implemented checkpoint

Cargo.lock pins Serde 1.0.229, serde_json 1.0.154, indexmap 2.14.2, thiserror 2.0.21, chrono 0.4.45, tempfile 3.27.0, getrandom 0.4.3, Tokio 1.54.1, tokio-util 0.7.20, Reqwest 0.13.5 with Rustls, futures-util 0.3.34, async-stream 0.3.6, globset 0.4.22, walkdir 2.5.1, regress 0.12.0 and Unix nix 0.32.0. Registry metadata supplied current versions/licenses; these compile together on macOS ARM64. regress targets ECMAScript syntax and enables prohibit-unsafe; safe nix API manages process groups. Native desktop uses eframe 0.38.0/rfd 0.18.0; terminal uses Ratatui 0.30.2 (MIT, MSRV 1.88) and Crossterm 0.29.0 (MIT, MSRV 1.63). sysinfo 0.40.5 (MIT, MSRV 1.95) with only the system feature supplies actual resource metrics; unicode-segmentation 1.13.3 and unicode-width 0.2.3 provide grapheme editing/cell widths. `cargo info` and downloaded primary source/docs were checked before selection; workspace Rust 1.97 covers these MSRVs. CLI/core build, test and Clippy pass on macOS arm64. Registry versions are pinned by Cargo.lock; other platforms remain unverified.

Terminal official references: https://docs.rs/ratatui/0.30.2/ratatui/ , https://docs.rs/crossterm/0.29.0/crossterm/ , https://docs.rs/sysinfo/0.40.5/sysinfo/ . Ratatui initialization uses the normal screen buffer to match original Ink alternateScreen=false; raw/cursor/bracketed-paste state is restored explicitly.

## Packaging license checkpoint

The collector now records actual source license texts and pinned upstream
revision provenance in `packaging/licenses/`. Windows x64/ia32 each collect 322
dependency notices; Linux x64/arm64 collect 405/404. macOS collection fails on
`dispatch 0.2.0`: its Cargo manifest declares MIT, but the archive and recorded
upstream commit contain no full notice text. See
[upstream issue 18](https://github.com/SSheldon/rust-dispatch/issues/18) and
`docs/PACKAGING.md`. This transitive dependency comes through
objc2-foundation/winit/AccessKit. Accessibility has not been disabled to remove
it. An authoritative notice or verified replacement remains required for the
distribution gate. Linux bundled native-library notices are a separate review.

Current Markdown dependency notices are in
`docs/evidence/markdown-platform-notices-artifacts.json` (versioned gzip hashes;
322 per Windows target, 405 Linux x64, 404 Linux arm64). Earlier
platform-notices-artifacts.json remains historical. Two-face 0.5.3+bat-0.27.0
adds Syntect 5.3.0 with fancy-regex and embedded grammar notices. The collector
verifies the installed acknowledgement asset and exported text hashes against
packaging/licenses/two-face-0.5.3+bat-0.27.0/sources.json. CLI also uses
unicode-normalization 0.1.26 for Ink-compatible NFC wrapping. These collections
do not close native-library, macOS dispatch, installer or runtime gates.

Chronological TUI cards now use chrono 0.4.45 directly for local clocks. It was
already a locked coded-core dependency; transcript-chrono-graph.txt records
both edges. This adds no third-party version or platform/license claim.
