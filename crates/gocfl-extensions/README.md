# gocfl-extensions

This crate provides Rust implementations of numbered OCFL extensions used by `gocfl-rust`. It currently includes eight storage-root layouts (extensions 0002, 0003, 0004, 0006, 0007, 0010, 0011, and 0012) and the digest extension descriptors 0001 and 0009. It does not include the additional unregistered workflow and metadata extensions available in the Go repository.

## Contents

- `src/layout_NNNN.rs`: storage-root layout implementations.
- `src/digest_NNNN.rs`: numbered digest extension descriptors.
- `src/lib.rs`: public exports and `register_all_extensions`.
- [`docs/extensions.md`](docs/extensions.md): extension catalog, behavior, and usage.
- [`docs/configuration.md`](docs/configuration.md): Rust defaults and serialized configuration fields.
- [`docs/testing.md`](docs/testing.md): unit-test coverage and commands.

## Usage

Add the crate to a workspace application's `Cargo.toml` (adjust the local path for your project):

```toml
[dependencies]
gocfl-core = { path = "crates/gocfl-core" }
gocfl-extensions = { path = "crates/gocfl-extensions" }
```

Register the standard numbered extensions with an `ExtensionManager`:

```rust
use gocfl_core::extension::{ExtensionManager, StorageLayoutExtension};
use gocfl_extensions::{register_all_extensions, HashAndIdNTupleLayout};

let mut manager = ExtensionManager::new();
register_all_extensions(&mut manager);

let layout = HashAndIdNTupleLayout::default();
let object_path = layout.build_storage_path("ark:/12345/item01").unwrap();
println!("Storage path: {object_path}");
```

`register_all_extensions` also registers the built-in `initial` and `NNNN-gocfl-extension-manager` extensions. Digest descriptors are registered in the `object` scope; storage layouts are registered for the `storageroot` scope. Applications can instead register individual extensions through the `ExtensionManager` API in `gocfl-core`.

## Tests

Run the crate's unit tests with:

```bash
cargo test -p gocfl-extensions
```

See the [testing notes](docs/testing.md) for what is covered.

## License

Licensed under the [Apache License, Version 2.0](../../LICENSE).