# Coded Rust merge checks
The root workflow `.github/workflows/ci.yml` runs from the repository root
and executes Cargo commands in `ProjectRust`. GitHub does not load a
workflow in `ProjectRust/.github/workflows` for this repository. Its
historical manual workflow is separate from the PR merge checks.

| Runner | Verified Rust host |
|---|---|
| `ubuntu-24.04` | `x86_64-unknown-linux-gnu` |
| `windows-2025` | `x86_64-pc-windows-msvc` |
| `macos-15-intel` | `x86_64-apple-darwin` |

The [GitHub runner reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
distinguishes the Intel runner from `macos-15` (arm64). The host assertion
prevents a cross-build from counting as native verification.

Every platform checks formatting; Clippy in default and all-feature
configurations; locked workspace tests (including doctests); a release build;
release CLI subprocess interactions; and actual desktop startup with a nonblank
capture. Linux uses Xvfb with software rendering. GUI failures fail the job;
a runner without suitable graphics must not be treated as passing.
The existing interactive Unix PTY harness runs on Linux and Intel macOS.
Windows runs terminal component tests and real release CLI subprocess fixtures,
not an interactive Windows ConPTY session. GUI capture proves startup, not UI
parity. No desktop installers are built or signed by this workflow.

PRs receive a read-only token, checkout does not retain credentials, and the
workflow uses no signing keys or provider credentials. Artifacts contain runner
and binary details, test summaries, and synthetic smoke evidence. To enforce
the gate rather than only reporting it, after the first successful run an
administrator should select **Coded Rust required checks** in the branch
ruleset's required status checks for `main`. Do not enable a requirement
until its first green run is confirmed. This workflow does not alter repository
settings. The aggregate job fails when native prerequisites fail, cancel, or
skip; it is not a substitute for a separately enforced dependency/security
scanning policy.
