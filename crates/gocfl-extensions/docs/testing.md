# Testing

The crate's tests are colocated with the implementation modules in `src/` as Rust unit-test modules. They cover layout path examples, configurable parameters, edge cases, and registration of the complete extension set. There is no separate integration-test helper directory in this crate.

Run all tests for this crate from the workspace root:

```bash
cargo test -p gocfl-extensions
```

Run the full workspace test suite when validating changes that affect interactions with other crates:

```bash
cargo test --workspace
```

The registration test in `src/lib.rs` checks that all eight layouts, both digest descriptors, and the built-in manager extensions are present after `register_all_extensions` runs.