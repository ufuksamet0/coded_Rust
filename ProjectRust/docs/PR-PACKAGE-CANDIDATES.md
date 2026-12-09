# Unsigned installer validation on the Stage 01 PR

The distribution-candidate workflow runs on opened, reopened, or updated PRs
into `main` only when the source is this repository's
`work/rust-release-validation` branch. Forks and other branches do not run
packaging jobs. New commits cancel the previous run for the same PR. The
workflow uses a read-only token, does not retain checkout credentials, and
does not create releases or tags or use signing secrets.

PR candidates use the workspace's package version, not a tag inferred from
the PR branch. They build native release binaries and retain the license
gate, checksum and version checks, and the mounted DMG, isolated Windows
installer, or isolated Linux AppImage verifier. Format, Clippy, workspace
tests, terminal integration and desktop GUI should be checked in the
separate native CI run; the PR packaging run does not repeat them.

Open the exact PR commit's Actions run and inspect every matrix job and each
`coded-<target>-pr-unsigned-candidate` artifact. A packaging, checksum, license
or native installer verification failure cannot be counted as a verified
candidate. This run does not prove production signing or notarization.
The tag and manual entry points retain their own checks; a real version tag
is checked for an exact version match.
