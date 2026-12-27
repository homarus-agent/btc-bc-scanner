# AGENTS.md - btc-bc-scanner

## Project Overview

`btc-bc-scanner` is a single Rust crate (edition 2021) providing a library and
CLI binary. It scans early Bitcoin coinbase outputs through a blocking Esplora
HTTP client and writes unspent rewards to CSV.

- `src/main.rs`: CLI argument parsing, environment variables, and wiring.
- `src/lib.rs`: public API re-exports.
- `src/address.rs`: P2PK public key to P2PKH address derivation and date formatting.
- `src/client.rs`: blocking `reqwest` client with retries and exponential backoff.
- `src/scan.rs`: scan loop, `RewardRow`, and CSV writing.
- `src/error.rs`: `ScanError` and the crate `Result` alias.

The crate uses blocking I/O; do not introduce an async runtime without a clear
need.

## Commands

```bash
cargo build --release -p btc-bc-scanner
cargo check
cargo test
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

Run `cargo test -- --nocapture` when debugging tests. If `cargo audit` is
available, run it after dependency updates.

## Code Style

- Group imports into standard library, external crates, and local crate groups.
- Prefer explicit imports over glob imports, except `use super::*;` in tests.
- Use `snake_case` for functions, variables, and modules; `PascalCase` for types;
  `SCREAMING_SNAKE_CASE` for constants.
- Keep functions small and focused. Separate pure logic from I/O and
  orchestration.
- Prefer early returns and `?` over deep nesting.

## Error Handling

- Return `Result<T, ScanError>` for fallible operations and use `?` to propagate.
- Add new error variants to `ScanError` with `thiserror` and actionable messages.
- Avoid `panic!`, `unwrap()`, and `expect()` outside tests or truly unreachable
  states.
- Avoid `unsafe`; if it is ever required, keep it minimal and document it with a
  `// SAFETY:` comment.

## Serialization and Data

- Use `serde` derives for API and output data structures.
- Use `#[serde(default)]` and `Option<T>` for fields the API may omit.
- Keep CSV column names stable: `block_height`, `date_utc`, `address`,
  `coinbase_txid`, `value_sats`, `script_type`.
- Never commit real Bitcoin keys, addresses, seed phrases, or wallet data. Use
  placeholders or runtime-generated fixtures in tests. `.csv`, `seeds.txt`, and
  local environment files are gitignored.

## Documentation and Tests

- Add `///` doc comments for public modules, types, and functions, including
  `# Errors` when a function can fail.
- Keep tests in `#[cfg(test)]` modules next to the code they test.
- Use descriptive test names that state the scenario and expected result.
- Cover success paths, invalid input, and edge cases.
- Update `README.md` when CLI options, environment variables, or behavior change.

## Before Committing

1. `cargo fmt --all -- --check`
2. `cargo clippy --all-targets -- -D warnings`
3. `cargo test`
4. `cargo build --release -p btc-bc-scanner`
5. Confirm no secrets, keys, addresses, `.csv`, or `seeds.txt` files are staged.
