# gocfl-rust

A high-performance, memory-safe, and modular **Rust** implementation of the **[Oxford Common File Layout (OCFL)](https://ocfl.io/)** specification (v1.0 & v1.1), inspired by [`gocfl`](https://github.com/ocfl-archive/gocfl) and [`gocfl-java`](https://github.com/ocfl-archive/gocfl-java).

Built with **Rust 2021 Edition**, `gocfl-rust` delivers zero-overhead abstractions, single-pass cryptographic stream hashing, strong type-safety, and complete validation compliance.

---

## 🏛 Architecture & Cargo Workspace Structure

```mermaid
flowchart TD
    subgraph AppLayer ["Application Layer"]
        CLI["gocfl-cli<br/><i>(Terminal CLI tool with clap)</i>"]
        Examples["gocfl-examples<br/><i>(End-to-End Lifecycle & Validation)</i>"]
    end

    subgraph CoreEngine ["gocfl-core (Core OCFL Engine)"]
        direction TB
        StorageRoot["StorageRoot<br/><i>(Root lifecycle, layout mapping, discovery)</i>"]
        OcflObject["OcflObject<br/><i>(Object lifecycle, versioning, manifest/state)</i>"]
        Inventory["Inventory & Version<br/><i>(inventory.json, versions, fixities)</i>"]
        Validation["Validation Engine<br/><i>(E001-E111 compliance checks)</i>"]
        ExtTraits["Extension Framework<br/><i>(ExtensionManager, Scopes, Autoconfig)</i>"]

        StorageRoot --> ExtTraits
        StorageRoot --> Validation
        OcflObject --> Inventory
        OcflObject --> Validation
        OcflObject --> ExtTraits
    end

    subgraph ExtModule ["gocfl-extensions"]
        direction TB
        Layouts["Storage Layouts<br/><i>(0002, 0003, 0004, 0006, 0007, 0010, 0011, 0012)</i>"]
        Digests["Fixity Algorithms<br/><i>(0001, 0009)</i>"]
    end

    subgraph UtilsModule ["gocfl-utils (Streaming & Path Utils)"]
        direction TB
        MDW["MultiDigestWriter & MultiDigestReader<br/><i>(Single-pass multi-hash stream processing)</i>"]
        Paths["Path Safety & Normalization<br/><i>(Cross-platform POSIX path validation)</i>"]
        DateTime["ISO 8601 / RFC 3339 UTC Timestamps"]
    end

    CLI --> CoreEngine
    CLI --> ExtModule
    CLI --> UtilsModule
    Examples --> CoreEngine
    Examples --> ExtModule
    Examples --> UtilsModule
    ExtModule --> ExtTraits
    ExtModule --> UtilsModule
    CoreEngine --> UtilsModule

    %% Styling
    classDef core fill:#2b4c7e,stroke:#4a90e2,stroke-width:2px,color:#ffffff;
    classDef utils fill:#2d6a4f,stroke:#52b788,stroke-width:2px,color:#ffffff;
    classDef ext fill:#6c584c,stroke:#a98467,stroke-width:2px,color:#ffffff;
    classDef app fill:#495057,stroke:#6c757d,stroke-width:2px,color:#ffffff;

    class StorageRoot,OcflObject,Inventory,Validation,ExtTraits core;
    class MDW,Paths,DateTime utils;
    class Layouts,Digests ext;
    class CLI,Examples app;
```

---

## 📦 Workspace Crates & Documentation

| Crate | Description | Documentation |
| :--- | :--- | :--- |
| **`gocfl-core`** | Core OCFL data models (`Inventory`, `Version`, `User`, `Namaste`, `OcflVersion`), storage abstraction (`StorageRoot`, `OcflObject`), high-level repository facade (`OcflRepository`), versioning, deduplication, and validation engine. | [**gocfl-core Docs**](crates/gocfl-core/docs/ocfl.md)<br/>- [OcflRepository](crates/gocfl-core/docs/repository.md)<br/>- [StorageRoot](crates/gocfl-core/docs/storageroot.md)<br/>- [OcflObject](crates/gocfl-core/docs/object.md)<br/>- [Inventory](crates/gocfl-core/docs/inventory.md)<br/>- [Validation](crates/gocfl-core/docs/validation.md)<br/>- [Version](crates/gocfl-core/docs/version.md)<br/>- [Extensions](crates/gocfl-core/docs/extension.md) |
| **`gocfl-utils`** | Multi-hash stream calculation (`MultiDigestWriter`, `MultiDigestReader`), path validation & normalization, and ISO-8601 UTC timestamp handling. | [**gocfl-utils Docs**](crates/gocfl-utils/docs/checksum.md)<br/>- [Checksum](crates/gocfl-utils/docs/checksum.md)<br/>- [Paths](crates/gocfl-utils/docs/paths.md)<br/>- [Datetime](crates/gocfl-utils/docs/datetime.md) |
| **`gocfl-extensions`** | Implementations of standard and community numbered extensions (0001, 0002, 0003, 0004, 0006, 0007, 0009, 0010, 0011, 0012). | [**gocfl-extensions Docs**](crates/gocfl-extensions/README.md)<br/>- [Extension catalog](crates/gocfl-extensions/docs/extensions.md)<br/>- [Configuration defaults](crates/gocfl-extensions/docs/configuration.md)<br/>- [Testing](crates/gocfl-extensions/docs/testing.md) |
| **`gocfl-cli`** | Native command-line utility for repository initialization, object management, versioning, extraction, validation, config generation, fixture testing, version reporting, and extension inspection. | [**gocfl-cli Docs**](crates/gocfl-cli/docs/cli.md)<br/>- [init](crates/gocfl-cli/docs/init.md)<br/>- [create](crates/gocfl-cli/docs/create.md)<br/>- [add](crates/gocfl-cli/docs/add.md)<br/>- [extract](crates/gocfl-cli/docs/extract.md)<br/>- [validate](crates/gocfl-cli/docs/validate.md)<br/>- [version](crates/gocfl-cli/docs/version.md)<br/>- [initconfig](crates/gocfl-cli/docs/initconfig.md)<br/>- [test / fixtures](crates/gocfl-cli/docs/test.md)<br/>- [extension](crates/gocfl-cli/docs/extension.md) |
| **`gocfl-examples`** | Complete end-to-end repository lifecycle demonstration. | [**gocfl-examples Docs**](crates/gocfl-examples/docs/examples.md) |
| **Repository Facade** | Detailed architecture, sequence diagrams, and client guide for `OcflRepository` (analog to `ocfl-java` / `gocfl`). | [**Repository Facade Guide**](docs/repository_facade.md) |
| **Workspace Architecture** | Deep architectural walkthrough, lifecycle diagrams, and validation pipelines. | [**Architecture Guide**](docs/architecture.md) |
| **Implementation Comparison** | Detailed feature and performance comparison matrix with Go (`gocfl`) and Java (`gocfl-java`). | [**Comparison Guide**](docs/comparison.md) |

---

## 🧩 Supported Extensions

| Extension Name | Hook / Category | Description |
| :--- | :--- | :--- |
| **`initial`** | Built-in (`storageroot`, `object`) | Pointer extension referencing `NNNN-gocfl-extension-manager` with default configs. |
| **`NNNN-gocfl-extension-manager`** | Built-in (`storageroot`, `object`) | Built-in extension manager providing default `storageroot` and `object` configs. |
| **`0001-digest-algorithms`** | Fixity Digest (`object`) | MD5, SHA-1, SHA-256, SHA-512, BLAKE2b-512. |
| **`0002-flat-direct-storage-layout`** | Storage Root Layout | Direct 1:1 mapping of object identifiers to directory paths. |
| **`0003-hash-and-id-n-tuple-storage-layout`** | Storage Root Layout | Hashed truncated N-tuple trees with percent-encoded object ID folder. |
| **`0004-hashed-n-tuple-storage-layout`** | Storage Root Layout | Pure hashed N-tuple trees with full or short root folder. |
| **`0006-flat-omit-prefix-storage-layout`** | Storage Root Layout | Flat layout omitting ID prefixes before delimiter. |
| **`0007-n-tuple-omit-prefix-storage-layout`** | Storage Root Layout | Pairtree layout with prefix omission, zero-padding, and optional reverse. |
| **`0009-digest-algorithms`** | Fixity Digest | BLAKE2b (160/256/384), BLAKE2s-256, SHA-512/256, SHA-3 (256/384/512). |
| **`0010-differential-n-tuple-omit-prefix-storage-layout`** | Storage Root Layout | Differential tuple segment sizes with optional full ID object root. |
| **`0011-direct-clean-path-layout`** | Storage Root Layout | Path character cleaning and `=uXXXX` UTF-encoding. |
| **`0012-hash-and-no-prefix-id-n-tuple-storage-layout`** | Storage Root Layout | Multi-delimiter prefix omission with hashed N-tuple trees. |

---

## 🚀 Quick Start

### 1. Build and Run Tests
```bash
cargo build --workspace
cargo test --workspace
```

### 2. Run Example Walkthrough
```bash
cargo run -p gocfl-examples
```

### 3. Using the CLI
```bash
# Initialize Storage Root with Layout 0003
cargo run -p gocfl-cli -- init --root ./my_repo --layout 0003-hash-and-id-n-tuple-storage-layout

# Create Object
cargo run -p gocfl-cli -- create --root ./my_repo --id "ark:/12345/item01"

# Add file and commit version v1
cargo run -p gocfl-cli -- add --root ./my_repo --id "ark:/12345/item01" --file document.pdf --message "Initial commit" --user-name "Alice"

# Extract HEAD version
cargo run -p gocfl-cli -- extract --root ./my_repo --id "ark:/12345/item01" --dest ./extracted

# Validate repository compliance
cargo run -p gocfl-cli -- validate --root ./my_repo

# List available extensions
cargo run -p gocfl-cli -- extension list

# Show build metadata and direct dependencies
cargo run -p gocfl-cli -- version

# Generate gocfl.toml and extract default extension configs
cargo run -p gocfl-cli -- initconfig ./my_config --extensions

# Run OCFL test fixtures (local directory)
cargo run -p gocfl-cli -- test ./path/to/ocfl-fixtures
```

---

## 📄 License

Licensed under the [Apache License, Version 2.0](LICENSE).
