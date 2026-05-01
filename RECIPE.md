# Mort Rust Build Recipe Applied

This project is implemented as a Rust CLI.

## Structure

- Core actuarial logic lives in `src/lib.rs`.
- The CLI layer in `src/main.rs` uses Clap and remains thin.
- Rust unit tests are embedded in `src/lib.rs`.
- Integration tests live in `tests/cli.rs`.

## Verification commands

```bash
cargo fmt
cargo test
cargo build --release
./target/release/mort --help
```

## Notes

Mort is a self-contained Rust implementation with no external service dependencies. It provides educational actuarial estimates and includes a clear non-advice disclaimer in user-facing output.
