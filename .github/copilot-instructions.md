# GitHub Copilot Repository Instructions for gocfl-rust

`gocfl-rust` is a Rust implementation of the [Oxford Common File Layout (OCFL)](https://ocfl.io/) specification (v1.0 & v1.1).

## Architecture & Crates
- `crates/gocfl-core`: Core OCFL domain logic (`StorageRoot`, `OcflObject`, `Inventory`, `Namaste`, `ValidationReport`, `ExtensionManager`, built-in `initial` & `NNNN-gocfl-extension-manager` extensions, `DefaultConfigProvider`/`InitializableConfig`/`Autoconfigurable` traits).
- `crates/gocfl-extensions`: Standard numbered community digest and layout extensions (`0001` through `0012`).
- `crates/gocfl-utils`: Digest algorithms, OCFL RFC3339 datetime handling, path normalization.
- `crates/gocfl-cli`: CLI executable using `clap` (`init`, `create`, `add`, `extract`, `validate`, `version`, `initconfig`, `test`/`fixtures`, `extension`).
- `crates/gocfl-examples`: Standalone examples demonstrating end-to-end workflows.

## Code Style & Conventions
- **Rust Edition**: 2021 edition.
- **License**: All Rust source files must include the Apache 2.0 license and copyright header (`Copyright 2026 University Library Basel`).
- **Error Handling**: Use `thiserror` inside core libraries (`gocfl_core::error::OcflError`) and `anyhow` for CLI/binaries/examples.
- **Testing**: Write unit tests using standard `#[test]` and temporary filesystem directories with `tempfile::tempdir()`.
- **OCFL Invariants**:
  - Always generate valid Namaste declaration files (`0=ocfl_1.1` for roots, `0=ocfl_object_1.1` for objects).
  - Always generate sidecar files matching the inventory digest algorithm (`inventory.json.<digestAlgorithm>`).
  - Maintain strict inventory version lineage and immutable historical versions (`v1`, `v2`, ...).
