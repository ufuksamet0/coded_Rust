# Local distribution artifacts and platform verification

Latest glob dependency collections cover 324 packages per Windows x64/ia32
and 405/404 Linux x64/arm64 packages. See docs/evidence/glob-platform-notices.json
and roundtrip-verified glob-{platform}-notices.txt.gz artifacts. Rust
picomatch-rs 0.1.0/fancy-regex 0.14.0 replace the direct globset edge. The full
picomatch license is cached from its exact published VCS revision with provenance.
Notice collection does not close Windows/Linux execution, installer, native
library review or the macOS dispatch license gate.

Packaging is implemented but distribution readiness is incomplete. Nothing has
been published or uploaded. Run commands from `ProjectRust/`; Python 3.9 or newer
is a development dependency. The application itself does not require Python.

## Stage 01 distribution candidate gate

The repository-root `.github/workflows/distribution-candidate.yml` is a
candidate job, not a publication job. A manual run or an existing `v*` tag
push runs candidate checks. The tag must exactly equal the locked Cargo SemVer
prefixed with `v`; an invalid version stops before compiling packages. All
hashes describe the final files collected in the candidate. Local ad-hoc
macOS signing, Windows unsigned installers, and AppImage integrity checks are
not production signing. The job's token is read-only; it creates no tags or
GitHub Releases, and failed target jobs upload evidence, not distribution
candidates. A successful target is not approval to distribute it.

- Windows: the desktop executable installs as `CodedDesktop.exe` and the
  CLI as `coded.exe`. Their previous names differed only by case and collided
  on normal Windows directories. The verifier runs on a disposable Actions
  runner, checks both installer payload hashes and the actual CLI entry point,
  then verifies uninstall and isolated-data preservation. An old Electron
  installer upgrade remains unverified.
- macOS: the artifact/manifest retain full SemVer while
  `CFBundleVersion` and `CFBundleShortVersionString` use the numeric core in
  the local candidate. For a production signing lane, authorized maintainers
  must allocate a monotonically increasing build version separately when
  needed, verify Developer ID signatures of the app and any separately shipped
  CLI, and verify the notarized/stapled artifact on a clean target. No
  signing identity or notary service is selected here.
- Linux: CI runs `--appimage-extract` on its own just-built AppImage in a
  temporary directory without installing it. This checks the outer runtime
  and extracted executable architecture, notice hashes, and launcher location.
  Bundled native-library notice review, packaged desktop startup, and Linux
  compatibility outside the tested runners are separate gates.

Before public distribution, use a maintainer-authorized signing environment
for Windows Authenticode (installer and relevant executables) or Apple
Developer ID/notarization. Recompute the digest/manifest after final signing or
stapling, verify signatures and final artifact SHA-256 on the target, and keep
credential material out of logs, artifacts and source control. No release
publication or production credentials are involved in this candidate workflow.

## Earlier platform/package checkpoint

The table records the platform/package checkpoint. Current configuration/UI
changes and host checks are separately recorded in
`docs/evidence/checkpoint-welcome-settings.json`.

| Target | Compile | Native execution | Installer/archive |
| --- | --- | --- | --- |
| macOS arm64 | Workspace release PASS | Earlier isolated native dev workflows PASS; current release TUI separately tested | DMG creation BLOCKED by missing upstream dispatch notice |
| macOS x64 | Workspace release PASS; 59 release tests PASS under Rosetta | Actual CLI version, 17 PTY checks, native welcome and folder dialog PASS under Rosetta; native Intel host NOT_RUN | BLOCKED by the same missing dispatch notice |
| Windows x64 | NOT_RUN | NOT_RUN | NSIS definition and isolated installer verifier prepared; NOT_RUN |
| Windows ia32 | Check attempted, BLOCKED: Windows SDK `windows.h` unavailable | NOT_RUN | NOT_RUN |
| Linux x64 | NOT_RUN | NOT_RUN; local Docker daemon unavailable | AppImage definition prepared; NOT_RUN |
| Linux arm64 | NOT_RUN | NOT_RUN | NOT_RUN |

See `docs/evidence/release-build.log`, `windows-ia32-check.log`,
`platform-notices-check.log`, `release-macos-x64-build.log`,
`workspace-macos-x64-release-tests-retry.log` and
`checkpoint-platform-packaging.json`. A cross check
blocked by an SDK is neither a compiler success nor proof of incompatibility.
Adding the i686 Rust standard library alone does not supply the Windows SDK.
The component installed for the failed local check was later removed for space;
CI still installs it explicitly. Reinstall it before another SDK-equipped local check.
The first x64 test compilation failed from transient ENOSPC; after cleaning only
its own failed artifacts and using one Cargo job, the retry passed all 59 tests.
Preserved production binaries are under test-data/releases/<target>/. The x64
native test used a copied/ad-hoc-signed bundle, not an installed DMG. Native
shutdown and the welcome Settings shortcut were separate UI checks. The newer welcome-settings
checkpoint repairs the shortcut and verifies global Light save/restart and Cmd+Q
process exit; full modal accessibility and window geometry persistence remain open.

## Build and package

The packager builds both executables with the locked dependency graph. Use the
target appropriate to the actual host/toolchain:

```sh
python3 scripts/package.py --target aarch64-apple-darwin
python scripts/package.py --target x86_64-pc-windows-msvc
python scripts/package.py --target i686-pc-windows-msvc
python3 scripts/fetch_linuxdeploy.py --arch x64
python3 scripts/package.py --target x86_64-unknown-linux-gnu --linuxdeploy tools/linuxdeploy-x64.AppImage
```

The other original targets are `x86_64-apple-darwin` and
`aarch64-unknown-linux-gnu` (use `--arch arm64` for linuxdeploy). Cross compilation
requires the relevant native SDK/linker, not only `rustup target add`.

For an already built release, add `--skip-build --binary-dir target/release`.
The architecture of both native executables is checked before packaging. Output
stays under `ProjectRust/dist/`, with a standalone CLI, LICENSE, dependency
notices and a SHA-256 manifest. Production defaults retain `dev.coded.app` and
the existing data paths. Windows installs per user and keeps existing settings
and sessions on uninstall; this behavior still requires Windows execution.
The Windows verifier currently covers a fresh isolated Rust installation.
Upgrading over an existing Electron NSIS installation, its uninstall registry
identity and the effect of subsequently running the old uninstaller still need
an explicit migration test and implementation review. Fresh-install success
will not establish upgrade compatibility.

## License gate

`scripts/collect_licenses.py` reads the locked target dependency graph and
collects actual license/notice files, including Rust toolchain notices. When a
published monorepo archive omits its license, the collector retrieves the exact
recorded VCS revision and caches the text and URL/hash provenance in
`packaging/licenses/`. It does not infer a missing copyright notice from package
authors or copy an unrelated project's notice.

The macOS dependency `dispatch 0.2.0` declares MIT but contains no license text
in its archive or recorded repository revision
`82d6c7a5b75dc0c71c3f46f87bb6c16a476f7748`. The upstream issue is
[Missing MIT license text](https://github.com/SSheldon/rust-dispatch/issues/18).
The collector fails before generating a misleadingly complete distribution.
Resolve this through authoritative release-applicable notice text or a verified
dependency replacement. No contact or issue comment was sent by this work.

The current graph includes `coded-desktop → eframe → egui-winit →
winit 0.30.13 → objc2-foundation 0.2.2 (dispatch feature) → dispatch 0.2.0`.
This feature is in the
[winit macOS manifest](https://github.com/rust-windowing/winit/blob/v0.30.13/Cargo.toml);
the lockfile also contains AccessKit's older Foundation dependency. Adding
`dispatch2` directly does not remove the existing legacy edge. A non-exception
migration must update the interdependent window, context, and accessibility
stack together to compatible published versions and then prove, on both
`aarch64-apple-darwin` and `x86_64-apple-darwin`, that the locked resolved
target graphs exclude `dispatch@0.2.0`. Review the new crate notices and run
DMG, keyboard/window, and native-accessibility smoke checks. The current
[winit upstream source](https://github.com/rust-windowing/winit/blob/master/Cargo.toml)
uses `dispatch2`; that alone is not evidence that the currently pinned eframe,
glutin and AccessKit stack can use it. Do not weaken the notice collector.

Windows x64/ia32 notice collections cover 322 packages each; Linux x64 covers
405 and arm64 covers 404. These are dependency notice counts, not feature or
platform test results. Linux native libraries bundled by linuxdeploy still need
their own license review; Cargo notices cover Rust dependencies only.

## macOS signing and isolated archive verification

Default local packages use ad-hoc signing. `codesign --verify --deep --strict`
checks bundle integrity; it does not establish Developer ID trust or
notarization. `--sign-identity` explicitly selects an available identity and adds
hardened runtime/timestamp options. Notarization and publication are not run by
the script. Inspect any additional entitlements required by the final features
before distribution; the current native app does not enable the App Sandbox.

After the license gate is resolved:

```sh
python3 scripts/verify_macos_package.py dist/Coded-0.1.0-macos-arm64.json
```

This mounts the DMG read-only, copies into a unique `test-data/` directory,
detaches it, checks architecture, hashes, bundle identity and signatures, and
reports Gatekeeper assessment separately. It never installs into `/Applications`
or launches the production bundle. Use the manifest for the actual version.

For native runtime inspection, create an explicitly isolated test variant:

```sh
python3 scripts/package.py --target aarch64-apple-darwin --skip-build --binary-dir target/release --bundle-id dev.coded.rust.package-test --test-home "$PWD/test-data/package-home"
python3 scripts/verify_macos_package.py dist/Coded-0.1.0-macos-arm64-test.json
```

Launch only the returned test app path. The distinct identity avoids selecting
an existing Electron Coded instance, and its signed Info.plist sets an isolated
CODED_HOME. The test variant is explicitly labeled and is not the default
distribution artifact.

## Platform CI

`ProjectRust/.github/workflows/rust-platforms.yml` was a starter template
outside GitHub's discovery directory. The root candidate workflow described
above is the path relevant to this change. Distinguish workflow presence from
an executed run and a verified release.

The six original target combinations each run format/check/Clippy/tests/doc
tests/release build, native CLI startup and packaging. Unix jobs run isolated
PTY checks. macOS verifies the mounted DMG. Windows verifies silent install,
installed binary hashes, CLI startup, uninstall and preservation of isolated
data. GUI probes compile an optional capture-enabled binary after packaging
the production binary, then check actual startup and a nonblank viewport.
Startup capture is not visual/interaction/accessibility parity. Hosted Windows
OpenGL support must be established; disabling `gui_probe` leaves GUI verification
unproven. Linux uses Xvfb with software GL and still needs final real desktop
interaction checks.

The workflow pins checkout/upload actions by commit. Linuxdeploy downloads must
match the SHA-256 in `packaging/tooling-lock.json`; a changed continuous artifact
fails verification and requires a reviewed lock update. NSIS product version
3.13 corresponds to Chocolatey package version 3.13.0. The official tool sources
and runner labels were checked on 2026-12-04:

- [GitHub hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
- [NSIS release history](https://nsis.sourceforge.io/Docs/AppendixF.html)
- [Chocolatey NSIS 3.13.0](https://community.chocolatey.org/packages/nsis/3.13.0)
- [AppImage native binaries](https://docs.appimage.org/packaging-guide/from-source/native-binaries.html)

Production signing, notarization, cross-platform runtime verification and final
installer validation remain open. Never infer their completion from this
workflow template or from a successfully generated archive.

Current Markdown dependency notices are in
`docs/evidence/markdown-platform-notices-artifacts.json` (versioned gzip hashes;
322 per Windows target, 405 Linux x64, 404 Linux arm64). Earlier
platform-notices-artifacts.json remains historical. Two-face 0.5.3+bat-0.27.0
adds Syntect 5.3.0 with fancy-regex and embedded grammar notices. The collector
verifies the installed acknowledgement asset and exported text hashes against
packaging/licenses/two-face-0.5.3+bat-0.27.0/sources.json. CLI also uses
unicode-normalization 0.1.26 for Ink-compatible NFC wrapping. These collections
do not close native-library, macOS dispatch, installer or runtime gates.

## Candidate checksum verification

Each packaging invocation also emits a per-target `Coded-<version>-<os>-<arch>.sha256`
file covering the installer, standalone CLI, manifest, and both notice files.
Keep these together in a target-specific directory. Before any distribution,
verify the candidate with the same SemVer tag as its release:

```sh
python3 scripts/check_release.py dist/Coded-0.1.0-linux-x64.json --expected-tag v0.1.0
```

A checksum verifies integrity, not who published the files. Distribute the
expected checksums through a trusted channel. macOS Developer ID/notarization,
Windows signer verification, and Linux bundled native-license review are
independent release gates; an unsigned local artifact is not a public release.
