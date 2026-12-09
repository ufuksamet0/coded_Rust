# Vendored objc2-foundation 0.2.2

- Registry archive: https://static.crates.io/crates/objc2-foundation/objc2-foundation-0.2.2.crate
- Archive SHA-256, verified against the pre-patch Coded Cargo.lock:
  `0ee638a5da3799329310ad4cfa62fbf045d5f56e3ef5ba4149e7452dcf89d5a8`
- Published VCS commit from `.cargo_vcs_info.json`:
  `e282618be4c3a3b9542957e0c8540e9588472ce8` (`framework-crates/objc2-foundation`).
- Exact upstream [MIT notice](https://raw.githubusercontent.com/madsmtm/objc2/e282618be4c3a3b9542957e0c8540e9588472ce8/LICENSE.txt),
  copied to `LICENSE.txt`, SHA-256
  `e353f37b12aefbb9f9b29490e837cfee05d9bda70804b3562839a3285c1df1e5`.

Coded's changes are limited to the build input `Cargo.toml` (enable the
existing public `dispatch` feature via `dispatch2 = 0.3.1`) and
`src/thread.rs` (use the new synchronous main-queue function and collect the
closure value). This avoids distributing the older `dispatch` crate whose
authoritative notice is missing. The included MIT notice applies to the
upstream Foundation snapshot, not to the omitted `dispatch` crate.
`Cargo.toml.orig`, `Cargo.modified.toml` and the crate's nested `Cargo.lock`
are unchanged archival upstream files, not active build inputs for Coded.
