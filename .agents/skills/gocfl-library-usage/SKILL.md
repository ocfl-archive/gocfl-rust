---
name: gocfl-library-usage
description: Comprehensive guide for using the gocfl Rust library for OCFL (Oxford Common File Layout). Use when creating, loading, reading, updating, validating, and extracting OCFL Storage Roots and Objects using gocfl-core, gocfl-extensions, and gocfl-utils.
---

# GOCFL Rust Library Usage Guide

`gocfl-rust` is a high-performance Rust implementation of the [Oxford Common File Layout (OCFL)](https://ocfl.io/) specification (supporting v1.0 and v1.1). It provides robust abstractions for OCFL Storage Roots, OCFL Objects, versioning pipelines, streaming checksum calculations, storage layouts, and automated validation.

---

## 1. Workspace Crates & Installation

The `gocfl-rust` workspace is organized into modular crates:

- **`gocfl-core`**: Core OCFL primitives (`StorageRoot`, `OcflObject`, `Inventory`, `Namaste`, `ValidationReport`, `ExtensionManager`).
- **`gocfl-extensions`**: Standard OCFL community extensions (Layouts 0002, 0003, 0004, 0006, 0007, 0010, 0011, 0012).
- **`gocfl-utils`**: Common utilities (Digest algorithms, OCFL date-time formatting, path normalization).
- **`gocfl-cli`**: Command-line application binary.
- **`gocfl-examples`**: End-to-end repository and object workflows.

### Adding Dependencies (`Cargo.toml`)

```toml
[dependencies]
gocfl-core = { path = "crates/gocfl-core" }
gocfl-extensions = { path = "crates/gocfl-extensions" }
gocfl-utils = { path = "crates/gocfl-utils" }
anyhow = "1.0"
```

Common imports:

```rust
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gocfl_core::extension::ExtensionManager;
use gocfl_core::object::OcflObject;
use gocfl_core::spec::{OcflVersion, User};
use gocfl_core::storageroot::StorageRoot;
use gocfl_extensions::{register_all_extensions, HashAndIdNTupleLayout};
use gocfl_utils::DigestAlgorithm;
```

---

## 2. Storage Root Operations

An `OCFL Storage Root` is the top-level directory containing the Namaste declaration (`0=ocfl_1.1`), optional `ocfl_layout.json`, an `extensions/` directory, and organized OCFL Objects.

### 2.1 Initializing a Storage Root

```rust
use std::sync::Arc;
use gocfl_core::extension::ExtensionManager;
use gocfl_core::spec::OcflVersion;
use gocfl_core::storageroot::StorageRoot;
use gocfl_extensions::{register_all_extensions, HashAndIdNTupleLayout};

// 1. Prepare extension manager with registered layout extensions
let mut extension_manager = ExtensionManager::new();
register_all_extensions(&mut extension_manager);

// 2. Select layout extension (e.g. 0003-hash-and-id-n-tuple-storage-layout)
let layout = Arc::new(HashAndIdNTupleLayout::new("sha256", 3, 3));

// 3. Initialize root
let root_path = PathBuf::from("/var/data/ocfl-repository");
let root = StorageRoot::init(
    root_path,
    OcflVersion::V1_1,
    Some(layout),
    extension_manager,
)?;
```

### 2.2 Loading an Existing Storage Root

`StorageRoot::load` automatically reads the Namaste marker and detects the active layout extension from `ocfl_layout.json` or `extensions/`:

```rust
let mut extension_manager = ExtensionManager::new();
register_all_extensions(&mut extension_manager);

let root = StorageRoot::load(PathBuf::from("/var/data/ocfl-repository"), extension_manager)?;

println!("OCFL Version: {}", root.version());
println!("Storage Path: {}", root.path().display());
```

---

## 3. OCFL Object Operations

### 3.1 Creating Objects via Storage Root

When initialized through a `StorageRoot`, the physical path of the object is automatically computed using the configured `StorageLayoutExtension`:

```rust
// Create object with ID 'ark:/12345/record-01' using SHA-512 digests
let mut object = root.create_object(
    "ark:/12345/record-01",
    DigestAlgorithm::Sha512,
    None, // default content directory ("content")
)?;
```

### 3.2 Standalone Object Initialization / Loading

You can also operate on standalone OCFL Objects without a Storage Root:

```rust
// Standalone initialization
let obj_path = PathBuf::from("/data/standalone-object");
let mut object = OcflObject::init(
    obj_path.clone(),
    "object-001",
    OcflVersion::V1_1,
    DigestAlgorithm::Sha512,
    None,
)?;

// Standalone loading
let loaded_object = OcflObject::load(obj_path)?;
println!("Object ID: {}", loaded_object.id());
println!("Head Version: {}", loaded_object.head());
```

---

## 4. Staging and Committing Versions

`gocfl-rust` uses a fluent version builder (`VersionBuilder`) for atomic version creation.

### 4.1 Committing Version 1 (Initial Deposit)

```rust
let v1_builder = object
    .start_version(
        Some(User::new("Archivist Alice", Some("alice@archive.org".to_string()))),
        Some("Initial deposit of archival collection".to_string()),
    )
    .add_bytes("README.md", b"# Archival Record 001\n".to_vec())
    .add_bytes("metadata/dublin_core.xml", b"<dc:title>Record 001</dc:title>".to_vec());

let head_v1 = object.commit_version(v1_builder)?;
println!("Committed: {}", head_v1); // "v1"
```

### 4.2 Adding Files & Directories from Disk (Version 2)

```rust
let mut v2_builder = object.start_version(
    Some(User::new("Curator Bob", Some("bob@archive.org".to_string()))),
    Some("Add scans and update README".to_string()),
);

// Add single file from local path
v2_builder = v2_builder.add_file(Path::new("scans/page1.tif"), "scans/page1.tif")?;

// Add entire directory recursively
v2_builder = v2_builder.add_directory(Path::new("extra_docs/"), "docs/")?;

// Update existing file (content update)
v2_builder = v2_builder.add_bytes("README.md", b"# Archival Record 001 (Updated)\n".to_vec());

let head_v2 = object.commit_version(v2_builder)?;
println!("Committed: {}", head_v2); // "v2"
```

### 4.3 Staging Directory Commits

If you stage files in an external workspace or staging directory, you can commit directly:

```rust
let staging_dir = Path::new("/tmp/staging-v3");
let head_v3 = object.commit_version_with_staging(
    staging_dir,
    Some(User::new("Automated Ingest", None)),
    Some("Batch ingest from staging directory".to_string()),
)?;
```

---

## 5. Extracting Objects and Files

Extract files from the HEAD version or a specific historical version to an external directory:

```rust
let extract_dir = PathBuf::from("/tmp/extracted-record");

// Extract HEAD version
object.extract(None, &extract_dir)?;

// Extract specific historical version (e.g. "v1")
object.extract(Some("v1"), &extract_dir.join("v1"))?;
```

---

## 6. Digest Algorithms and Fixity

`gocfl-utils` supports standard and extended cryptographic digests:

- `DigestAlgorithm::Sha512` (Default OCFL recommended)
- `DigestAlgorithm::Sha256`
- `DigestAlgorithm::Blake2b512`
- `DigestAlgorithm::Blake2b256`
- `DigestAlgorithm::Sha1`
- `DigestAlgorithm::Md5`

```rust
use gocfl_utils::DigestAlgorithm;

let algo = DigestAlgorithm::Sha512;
let hash = algo.digest_bytes(b"hello world");
println!("SHA-512: {}", hash);

let file_hash = algo.digest_file(Path::new("data/file.bin"))?;
```

---

## 7. Validating Storage Roots & Objects

```rust
// Validate single object
let obj_report = object.validate()?;
if obj_report.is_valid() {
    println!("Object is fully valid!");
} else {
    for err in obj_report.errors() {
        eprintln!("Error: {}", err);
    }
}

// Validate entire repository
let repo_report = root.validate()?;
println!("{}", repo_report.to_string_pretty());
```

---

## 8. Complete Working Example

```rust
use std::fs;
use std::sync::Arc;
use anyhow::Result;
use tempfile::tempdir;

use gocfl_core::extension::ExtensionManager;
use gocfl_core::spec::{OcflVersion, User};
use gocfl_core::storageroot::StorageRoot;
use gocfl_extensions::{register_all_extensions, HashAndIdNTupleLayout};
use gocfl_utils::DigestAlgorithm;

fn main() -> Result<()> {
    let tmp = tempdir()?;
    let repo_path = tmp.path().join("ocfl_repo");

    let mut manager = ExtensionManager::new();
    register_all_extensions(&mut manager);

    let layout = Arc::new(HashAndIdNTupleLayout::new("sha256", 3, 3));
    let root = StorageRoot::init(repo_path, OcflVersion::V1_1, Some(layout), manager)?;

    let mut obj = root.create_object("item-001", DigestAlgorithm::Sha512, None)?;

    let v1 = obj
        .start_version(Some(User::new("Alice", None)), Some("Initial version".into()))
        .add_bytes("data/file.txt", b"Hello OCFL".to_vec());
    obj.commit_version(v1)?;

    let report = root.validate()?;
    assert!(report.is_valid());
    println!("Repository successfully validated!");

    Ok(())
}
```
