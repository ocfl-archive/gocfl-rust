---
name: gocfl-library-usage
description: Comprehensive guide for using the gocfl Rust library for OCFL (Oxford Common File Layout). Use when creating, loading, reading, updating, validating, and extracting OCFL Storage Roots and Objects using gocfl-core, gocfl-extensions, and gocfl-utils.
---

# GOCFL Rust Library Usage Guide

`gocfl-rust` is a high-performance Rust implementation of the [Oxford Common File Layout (OCFL)](https://ocfl.io/) specification (supporting v1.0 and v1.1). It provides both a high-level developer facade (`OcflRepository`) and direct low-level primitives (`StorageRoot`, `OcflObject`, `VersionBuilder`, `ExtensionManager`).

---

## 1. Workspace Crates & Installation

The `gocfl-rust` workspace is organized into modular crates:

- **`gocfl-core`**: High-level facade (`OcflRepository`, `Repository`, `ObjectUpdater`, `VersionInfo`, `ObjectDetails`) and core OCFL primitives (`StorageRoot`, `OcflObject`, `Inventory`, `Namaste`, `ValidationReport`, `ExtensionManager`).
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
use gocfl_core::repository::{OcflRepository, Repository, VersionInfo};
use gocfl_core::spec::{OcflVersion, User};
use gocfl_core::storageroot::StorageRoot;
use gocfl_extensions::{register_all_extensions, HashAndIdNTupleLayout};
use gocfl_utils::DigestAlgorithm;
```

---

## 2. High-Level Facade (`OcflRepository`)

The `OcflRepository` facade (modeled after `ocfl-java` and Go `gocfl`) provides a unified, developer-friendly client for everyday archival workflows.

### 2.1 Initializing & Loading a Repository

```rust
let mut manager = ExtensionManager::new();
register_all_extensions(&mut manager);

let layout = Arc::new(HashAndIdNTupleLayout::new("sha256", 3, 3));
let repo_path = PathBuf::from("/var/data/ocfl-repo");

// Initialize new repository
let repo = OcflRepository::init(
    repo_path.clone(),
    OcflVersion::V1_1,
    Some(layout),
    manager.clone(),
)?;

// Or load an existing repository
let loaded_repo = OcflRepository::load(repo_path, manager)?;
```

### 2.2 Transactional Object Updates (`update_object`)

`update_object` manages directory resolution, object creation/loading, and committing versions within a closure:

```rust
// Initial Ingestion (Version 1)
let info_v1 = VersionInfo::new()
    .with_message("Initial deposit of archival collection")
    .with_user("Archivist Alice", Some("alice@archive.org".to_string()));

let head_v1 = repo.update_object("ark:/12345/record-01", Some(info_v1), |updater| {
    updater.add_bytes("docs/README.md", b"# Archival Record 001\n".to_vec());
    updater.add_bytes("metadata/dc.xml", b"<dc:title>Record 001</dc:title>".to_vec());
    Ok(())
})?;

// Modifying Object (Version 2)
let info_v2 = VersionInfo::new()
    .with_message("Rename readme and add scan")
    .with_user("Curator Bob", None);

let head_v2 = repo.update_object("ark:/12345/record-01", Some(info_v2), |updater| {
    updater.rename_file("docs/README.md", "README.md")?;
    updater.add_file("scans/page1.tif", Path::new("/local/scans/p1.tif"))?;
    Ok(())
})?;
```

### 2.3 Direct File Reads & Metadata Inspection

```rust
// Direct read from HEAD
let readme = repo.read_file("ark:/12345/record-01", "README.md")?;

// Historical read from specific version
let old_readme = repo.read_file_version("ark:/12345/record-01", "docs/README.md", Some("v1"))?;

// Describe object summary
let details = repo.describe_object("ark:/12345/record-01")?;
println!("ID: {}, Head: {}, Files: {:?}", details.id, details.head, details.files);

// Check existence & list all objects
if repo.contains_object("ark:/12345/record-01")? {
    let all_ids = repo.list_object_ids()?;
    println!("Repository contains {} objects: {:?}", all_ids.len(), all_ids);
}
```

### 2.4 Bulk Ingest & Extraction

```rust
// Bulk ingest folder
repo.put_object("ark:/12345/bulk-01", Path::new("/tmp/source_files"), None)?;

// Extract version
repo.get_object("ark:/12345/bulk-01", Path::new("/tmp/extracted_files"), Some("v1"))?;

// Validate entire repository
let report = repo.validate_repository()?;
assert!(report.is_valid());
```

---

## 3. Low-Level API (`StorageRoot` & `OcflObject`)

Developers requiring fine-grained control over internal extension hooks, manual version builder parameters, or raw inventory mutations can use the lower-level API.

### 3.1 Initializing & Loading a Storage Root

```rust
let mut manager = ExtensionManager::new();
register_all_extensions(&mut manager);

let layout = Arc::new(HashAndIdNTupleLayout::new("sha256", 3, 3));
let root = StorageRoot::init(
    PathBuf::from("/var/data/ocfl-repo"),
    OcflVersion::V1_1,
    Some(layout),
    manager,
)?;
```

### 3.2 Creating & Updating Objects with `VersionBuilder`

```rust
let mut object = root.create_object("item-001", DigestAlgorithm::Sha512, None)?;

// Version 1
let v1_builder = object
    .start_version(
        Some(User::new("Alice", Some("alice@test.org".to_string()))),
        Some("Initial commit".to_string()),
    )
    .add_bytes("file.txt", b"Hello V1".to_vec());

let head_v1 = object.commit_version(v1_builder)?;

// Version 2
let v2_builder = object
    .start_version(Some(User::new("Bob", None)), Some("Update file".to_string()))
    .add_bytes("file.txt", b"Hello V2 updated".to_vec())
    .add_bytes("file2.txt", b"New file".to_vec());

let head_v2 = object.commit_version(v2_builder)?;
```

### 3.3 Validating Storage Roots & Objects

```rust
// Validate single object
let obj_report = object.validate()?;
assert!(obj_report.is_valid());

// Validate entire storage root
let root_report = root.validate()?;
println!("{}", root_report.to_string_pretty());
```

---

## 4. Digest Algorithms and Fixity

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

## 5. Complete Working Example

```rust
use std::sync::Arc;
use anyhow::Result;
use tempfile::tempdir;

use gocfl_core::extension::ExtensionManager;
use gocfl_core::repository::{OcflRepository, Repository, VersionInfo};
use gocfl_core::spec::OcflVersion;
use gocfl_extensions::{register_all_extensions, HashAndIdNTupleLayout};

fn main() -> Result<()> {
    let tmp = tempdir()?;
    let repo_path = tmp.path().join("ocfl_repo");

    let mut manager = ExtensionManager::new();
    register_all_extensions(&mut manager);

    let layout = Arc::new(HashAndIdNTupleLayout::new("sha256", 3, 3));
    let repo = OcflRepository::init(repo_path, OcflVersion::V1_1, Some(layout), manager)?;

    let info = VersionInfo::new().with_message("Initial deposit").with_user("Archivist", None);
    let head = repo.update_object("item-001", Some(info), |updater| {
        updater.add_bytes("data/file.txt", b"Hello OCFL".to_vec());
        Ok(())
    })?;

    assert_eq!(head, "v1");

    let content = repo.read_file("item-001", "data/file.txt")?;
    assert_eq!(content, b"Hello OCFL");

    let report = repo.validate_repository()?;
    assert!(report.is_valid());
    println!("Repository successfully created and validated!");

    Ok(())
}
```
