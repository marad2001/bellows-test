# bellows-test
Smoke-test target for Bellows v1 manual verification

## Files

- `Cargo.toml` — minimal Rust crate manifest for the slice-5 smoke artefact (`bellows_smoke_5`).
- `src/lib.rs` — slice-5 smoke artefact: `add_one` library function plus one passing and one deliberately-failing unit test that exercises Bellows's `cargo test` gate.
