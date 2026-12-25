# gocfl-core: Repository Facade (`OcflRepository`)

The `repository` module provides the high-level `OcflRepository` facade and `Repository` trait in `gocfl-core`.

---

## Overview

```rust
use gocfl_core::repository::{OcflRepository, Repository, VersionInfo, ObjectUpdater, ObjectDetails};
```

`OcflRepository` simplifies working with OCFL storage roots by wrapping `StorageRoot` and managing:
- Object creation and resolution (`update_object`, `put_object`)
- Atomic version building with closure-based callbacks (`ObjectUpdater`)
- Fast direct reads from HEAD and historical versions (`read_file`, `read_file_version`)
- Object discovery (`list_object_ids`, `describe_object`, `contains_object`)
- Full repository validation (`validate_repository`, `validate_object`)
- Object lifecycle management (`purge_object`)

---

## API Summary

### `OcflRepository`

| Method | Description |
|---|---|
| `init(path, version, layout, extension_manager)` | Initializes a new storage root and returns an `OcflRepository`. |
| `load(path, extension_manager)` | Loads an existing storage root from disk. |
| `new(storage_root)` | Wraps an existing `StorageRoot` instance. |
| `with_default_digest_algorithm(algo)` | Sets the default digest algorithm for new objects (default: SHA-512). |
| `with_default_version(version)` | Sets the default OCFL specification version. |
| `update_object(id, info, update_fn)` | Executes a transactional modification callback on the object. |
| `put_object(id, source_dir, info)` | Recursively ingests a directory tree from disk as an object. |
| `get_object(id, dest_dir, version)` | Extracts logical files of a version (or HEAD) into `dest_dir`. |
| `read_file(id, logical_path)` | Reads raw bytes of a logical file from HEAD. |
| `read_file_version(id, logical_path, version)` | Reads raw bytes of a logical file from a specific version. |
| `describe_object(id)` | Returns structured summary info (`ObjectDetails`) for an object. |
| `contains_object(id)` | Checks if an object with the given ID exists. |
| `list_object_ids()` | Discovers all object IDs in the storage root. |
| `validate_object(id)` | Validates a single object and returns a `ValidationReport`. |
| `validate_repository()` | Validates the storage root and all contained objects. |
| `purge_object(id)` | Permanently removes an object directory from disk. |
| `storage_root()` | Returns a reference to the inner `StorageRoot`. |

### `ObjectUpdater`

| Method | Description |
|---|---|
| `add_bytes(logical_path, bytes)` | Stages raw in-memory bytes at `logical_path`. |
| `add_file(logical_path, source_path)` | Stages a file from the local filesystem at `logical_path`. |
| `add_directory(dir_path, prefix)` | Recursively stages an entire directory tree. |
| `delete_file(logical_path)` | Deletes a file from the version's logical state. |
| `rename_file(source_path, dest_path)` | Renames/moves a file within the version's logical state. |

---

## Example

```rust
use std::sync::Arc;
use tempfile::tempdir;
use gocfl_core::extension::ExtensionManager;
use gocfl_core::repository::{OcflRepository, Repository, VersionInfo};
use gocfl_core::spec::OcflVersion;
use gocfl_extensions::{register_all_extensions, HashAndIdNTupleLayout};

let tmp = tempdir().unwrap();
let mut manager = ExtensionManager::new();
register_all_extensions(&mut manager);

let layout = Arc::new(HashAndIdNTupleLayout::new("sha256", 3, 3));
let repo = OcflRepository::init(tmp.path().join("repo"), OcflVersion::V1_1, Some(layout), manager).unwrap();

// Ingest object
let info = VersionInfo::new().with_message("Initial deposit").with_user("Archivist", None);
let head = repo.update_object("item-001", Some(info), |updater| {
    updater.add_bytes("docs/readme.txt", b"Hello OCFL".to_vec());
    Ok(())
}).unwrap();

assert_eq!(head, "v1");

// Read file directly
let content = repo.read_file("item-001", "docs/readme.txt").unwrap();
assert_eq!(content, b"Hello OCFL");
```
