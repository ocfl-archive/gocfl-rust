# OCFL Repository Facade in Rust

The `OcflRepository` facade in `gocfl-core::repository` provides a unified, high-level developer experience for interacting with OCFL (Oxford Common File Layout) Storage Roots and contained Objects in Rust.

---

## Background & Inspiration

The `OcflRepository` facade in `gocfl-rust` is inspired by the architecture of **[ocfl-java](https://github.com/OCFL/ocfl-java)** (`OcflRepository`) and the Go reference implementation **`gocfl`** (`pkg/ocfl/repository`).

In `ocfl-java` and `gocfl`, developers interact with a centralized repository client that hides the internal mechanics of storage root discovery, storage layout path resolutions, inventory hashing, transactional staging, and version tree construction behind a clean, idiomatic, and intuitive API.

### Optional High-Level Abstraction

The `OcflRepository` facade is **completely optional**:
- **When to use the `OcflRepository` facade**: For most archival applications, microservices, and ingest pipelines that need simple, robust, and transactional object operations (`put_object`, `update_object`, `get_object`, `read_file`, `describe_object`, `validate_repository`, `list_object_ids`) without managing low-level component lifecycles.
- **When to use direct low-level APIs**: When fine-grained control is required over custom extension hooks, low-level inventory manipulations, custom validation listeners, or manual version builder parameters, developers can continue using `StorageRoot`, `OcflObject`, and `VersionBuilder` directly. You can also access the underlying `StorageRoot` at any time via `repo.storage_root()`.

---

## Architecture

The `OcflRepository` facade wraps a `StorageRoot` and coordinates interactions between `OcflObject`, `VersionBuilder`, `Inventory`, and filesystem operations.

```mermaid
classDiagram
    direction TB

    class Repository {
        <<trait>>
        +contains_object(id) Result~bool~
        +describe_object(id) Result~ObjectDetails~
        +get_inventory(id) Result~Inventory~
        +put_object(id, source_dir, info) Result~String~
        +get_object(id, dest_dir, version) Result~()~
        +read_file(id, logical_path) Result~Vec~u8~~
        +read_file_version(id, logical_path, version) Result~Vec~u8~~
        +list_object_ids() Result~Vec~String~~
        +validate_object(id) Result~ValidationReport~
        +validate_repository() Result~ValidationReport~
        +purge_object(id) Result~()~
        +storage_root() &StorageRoot
    }

    class ObjectUpdater {
        +add_bytes(logical_path, bytes) &mut Self
        +add_file(logical_path, source_path) Result~&mut Self~
        +add_directory(dir_path, prefix) Result~&mut Self~
        +delete_file(logical_path) &mut Self
        +remove_file(logical_path) &mut Self
        +rename_file(source_path, dest_path) Result~&mut Self~
    }

    class ObjectDetails {
        +String id
        +OcflVersion ocfl_version
        +String head
        +DigestAlgorithm digest_algorithm
        +Vec~String~ versions
        +Vec~String~ files
        +PathBuf path
    }

    class VersionInfo {
        +Option~String~ message
        +Option~String~ user_name
        +Option~String~ user_address
        +Option~String~ created
        +new() VersionInfo
        +with_message(msg) VersionInfo
        +with_user(name, address) VersionInfo
        +with_created(created) VersionInfo
    }

    class OcflRepository {
        -storage_root StorageRoot
        -default_digest_algorithm DigestAlgorithm
        -default_version OcflVersion
        -upgrade_on_write bool
        +new(storage_root) OcflRepository
        +init(path, version, layout, extension_manager) Result~OcflRepository~
        +load(path, extension_manager) Result~OcflRepository~
        +update_object(id, info, update_fn) Result~String~
    }

    class StorageRoot {
        +path() &Path
        +version() OcflVersion
        +get_object_path(id) Result~PathBuf~
        +create_object(id, digest_algo, content_dir) Result~OcflObject~
        +open_object(id) Result~OcflObject~
        +list_objects() Result~Vec~PathBuf~~
        +validate() Result~ValidationReport~
    }

    class OcflObject {
        +start_version(user, message) VersionBuilder
        +commit_version(builder) Result~String~
        +extract(version, target_dir) Result~()~
        +validate() Result~ValidationReport~
    }

    Repository <|.. OcflRepository : implements
    OcflRepository o-- StorageRoot : wraps
    OcflRepository ..> OcflObject : orchestrates
    OcflRepository ..> ObjectUpdater : provides in update_object
    Repository ..> ObjectDetails : returns
    Repository ..> VersionInfo : consumes
```

---

## Workflows & Sequence Diagrams

### 1. Ingesting & Updating an Object (`update_object`)

When creating or modifying an object, `update_object` manages directory resolution, object initialization, version staging, and committing the change atomically within a closure.

```mermaid
sequenceDiagram
    autonumber
    actor Caller as Client Application
    participant Repo as OcflRepository
    participant Root as StorageRoot
    participant Obj as OcflObject
    participant Up as ObjectUpdater

    Caller->>Repo: update_object("item-001", info, update_fn)
    Repo->>Root: get_object_path("item-001")
    Root-->>Repo: PathBuf (/repo/69c/96f/725/item-001)

    alt Object does not exist
        Repo->>Root: create_object("item-001", digest_algo, None)
        Root-->>Repo: OcflObject (v1 init)
    else Object exists
        Repo->>Root: open_object("item-001")
        Root-->>Repo: OcflObject (loaded)
    end

    Repo->>Obj: start_version(user, message)
    Obj-->>Repo: VersionBuilder (inherits HEAD state)

    Repo->>Up: ObjectUpdater::new(&object, builder)
    Repo->>Caller: update_fn(&mut updater)

    opt Staging changes
        Caller->>Up: add_bytes("data/file.txt", bytes)
        Caller->>Up: rename_file("docs/old.md", "README.md")
        Caller->>Up: delete_file("obsolete.tmp")
    end

    Caller-->>Repo: Ok(())
    Repo->>Obj: commit_version(updater.builder)
    Obj-->>Repo: "v2"
    Repo-->>Caller: Result::Ok("v2")
```

---

## Usage Guide & Code Examples

### 1. Initializing and Loading a Repository

```rust
use std::path::PathBuf;
use std::sync::Arc;
use anyhow::Result;

use gocfl_core::extension::ExtensionManager;
use gocfl_core::repository::{OcflRepository, Repository};
use gocfl_core::spec::OcflVersion;
use gocfl_extensions::{register_all_extensions, HashAndIdNTupleLayout};
use gocfl_utils::DigestAlgorithm;

fn main() -> Result<()> {
    let mut manager = ExtensionManager::new();
    register_all_extensions(&mut manager);

    // Initialize with SHA-256 3-tuple storage layout
    let layout = Arc::new(HashAndIdNTupleLayout::new("sha256", 3, 3));
    let repo_path = PathBuf::from("/var/data/ocfl-repo");

    let repo = OcflRepository::init(
        repo_path.clone(),
        OcflVersion::V1_1,
        Some(layout),
        manager.clone(),
    )?
    .with_default_digest_algorithm(DigestAlgorithm::Sha512);

    // Or load an existing repository:
    let loaded_repo = OcflRepository::load(repo_path, manager)?;
    assert!(loaded_repo.storage_root().path().exists());

    Ok(())
}
```

### 2. Transactional Object Ingestion (`update_object`)

```rust
use gocfl_core::repository::{OcflRepository, VersionInfo};
use anyhow::Result;

fn deposit_record(repo: &OcflRepository, record_id: &str) -> Result<String> {
    let info = VersionInfo::new()
        .with_message("Initial ingestion of digitized collection")
        .with_user("Archivist Alice", Some("alice@example.org".to_string()));

    let head_version = repo.update_object(record_id, Some(info), |updater| {
        updater.add_bytes("metadata/dublin_core.xml", b"<dc:title>Record 001</dc:title>".to_vec());
        updater.add_bytes("data/notes.txt", b"Transcribed field notes.\n".to_vec());
        Ok(())
    })?;

    println!("Successfully committed version: {}", head_version);
    Ok(head_version)
}
```

### 3. Modifying an Existing Object (Version 2)

```rust
fn update_record(repo: &OcflRepository, record_id: &str) -> Result<String> {
    let info = VersionInfo::new()
        .with_message("Add scans and rename notes to README.md")
        .with_user("Curator Bob", Some("bob@example.org".to_string()));

    let head_version = repo.update_object(record_id, Some(info), |updater| {
        // Rename existing file
        updater.rename_file("data/notes.txt", "README.md")?;
        // Add new file content
        updater.add_bytes("data/scans/page01.tif", b"BINARY_IMAGE_DATA".to_vec());
        Ok(())
    })?;

    Ok(head_version)
}
```

### 4. Reading Files and Inspecting Metadata

```rust
use gocfl_core::repository::{OcflRepository, Repository};
use anyhow::Result;

fn inspect_object(repo: &OcflRepository, record_id: &str) -> Result<()> {
    // Check existence
    if !repo.contains_object(record_id)? {
        println!("Object '{}' does not exist.", record_id);
        return Ok(());
    }

    // Describe object summary
    let details = repo.describe_object(record_id)?;
    println!("Object ID:        {}", details.id);
    println!("HEAD Version:     {}", details.head);
    println!("Versions:         {:?}", details.versions);
    println!("HEAD Files:       {:?}", details.files);

    // Direct read from HEAD
    let readme_bytes = repo.read_file(record_id, "README.md")?;
    println!("README:\n{}", String::from_utf8_lossy(&readme_bytes));

    // Historical read from v1
    let old_notes = repo.read_file_version(record_id, "data/notes.txt", Some("v1"))?;
    println!("Historical Notes (v1):\n{}", String::from_utf8_lossy(&old_notes));

    Ok(())
}
```

### 5. Bulk Directory Ingestion (`put_object`) & Extraction (`get_object`)

```rust
use std::path::Path;
use gocfl_core::repository::{OcflRepository, Repository, VersionInfo};
use anyhow::Result;

fn bulk_operations(repo: &OcflRepository) -> Result<()> {
    // Ingest folder as v1
    let source_folder = Path::new("/tmp/ingest_data");
    let info = VersionInfo::new().with_message("Batch ingest from disk");
    let head = repo.put_object("ark:/12345/collection-01", source_folder, Some(info))?;

    // Extract version to destination directory
    let export_dir = Path::new("/tmp/exported_object");
    repo.get_object("ark:/12345/collection-01", export_dir, Some("v1"))?;

    Ok(())
}
```

### 6. Repository Validation & Object Purging

```rust
use gocfl_core::repository::{OcflRepository, Repository};
use anyhow::Result;

fn maintenance(repo: &OcflRepository) -> Result<()> {
    // Validate entire repository
    let report = repo.validate_repository()?;
    if report.is_valid() {
        println!("Repository is 100% compliant with the OCFL specification!");
    } else {
        eprintln!("{}", report.to_string_pretty());
    }

    // List all object IDs
    let all_ids = repo.list_object_ids()?;
    println!("Discovered {} objects: {:?}", all_ids.len(), all_ids);

    // Permanently purge an object
    repo.purge_object("ark:/12345/temporary-record")?;

    Ok(())
}
```
