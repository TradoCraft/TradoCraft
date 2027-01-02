# TradoCraft

Format source code before handing off changes. For Rust, run `cargo fmt --all` and verify with `cargo fmt --all -- --check`. CI rejects formatting differences.

## Assertions (Rust, outside tests)
- Never panic on user input, files, network or database data: return an error.
- If a broken invariant could corrupt data, return an error before the commit, so the transaction rolls back.
- Use `debug_assert!` only for programmer mistakes that cannot corrupt data: release builds skip it.
- Give `assert!`, `debug_assert!` and `unreachable!` a message that says what went wrong.
