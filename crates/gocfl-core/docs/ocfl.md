# OCFL Core Orchestration & API (`gocfl-core`)

The `gocfl-core` crate delivers the core Oxford Common File Layout engine, providing data structures and operations for **OCFL Objects** and **Storage Roots** conforming to specifications **1.0** and **1.1**.

---

## 1. Architectural Overview

```mermaid
graph TD
    Client["Application / CLI / Service"] --> API["gocfl_core API"]

    subgraph "Storage Hierarchy & Lifecycle"
        API --> SR["StorageRoot<br/>(init, load, object_path, list_objects)"]
        API --> OBJ["OcflObject<br/>(init, load, stage_file, commit_version, extract)"]
    end

    subgraph "Specification & Integrity"
        OBJ --> INV["Inventory<br/>(manifest, versions, fixity, head)"]
        OBJ --> VAL["Validator<br/>(E001-E111 check rules)"]
        SR --> VAL
        OBJ --> NAM["Namaste<br/>(0=ocfl_object_1.x / 0=ocfl_1.x)"]
    end

    subgraph "Extensions & Layouts"
        SR --> EXT["ExtensionManager<br/>(StorageLayoutExtension, DefaultConfigProvider, Autoconfigurable)"]
    end
```

---

## 2. Typical Usage Patterns

### A. Initializing and Querying a Storage Root

```rust
use gocfl_core::{StorageRoot, OcflVersion, DigestAlgorithm};
use gocfl_extensions::layout0003::HashAndIdNTupleLayout;
use std::sync::Arc;

// Initialize Storage Root with Layout 0003
let mut root = StorageRoot::init(
    "/data/ocfl-storage",
    OcflVersion::V1_1,
    Some(Arc::new(HashAndIdNTupleLayout::new("sha256", 3, 3))),
)?;

// Resolve object ID to relative directory path
let rel_path = root.object_path("ark:/12345/bcd987")?;
println!("Storage Path: {}", rel_path);

// Check if an object exists on disk
let exists = root.object_exists("ark:/12345/bcd987");
```

---

### B. Creating and Committing Object Versions

```mermaid
sequenceDiagram
    autonumber
    actor App as Client Code
    participant Obj as OcflObject
    participant Staging as Staging Buffer / Disk
    participant Inv as Inventory State

    App->>Obj: OcflObject::init("/data/storage/obj-01", "ark:/12345/obj-01", Sha512, V1_1)
    Obj->>Staging: Write 0=ocfl_object_1.1
    
    App->>Obj: obj.stage_file("docs/readme.txt", "/tmp/readme.txt")
    Obj->>Staging: Copy to v1/content/docs/readme.txt and compute SHA-512
    
    App->>Obj: obj.commit_version(Some("Initial deposit"), Some(user))
    Obj->>Inv: Register manifest digests & v1 state map
    Obj->>Staging: Serialize inventory.json & inventory.json.sha512
    Obj-->>App: Result<Ok>
```

```rust
use gocfl_core::{OcflObject, OcflVersion, DigestAlgorithm, User};
use std::path::Path;

// Initialize an OCFL Object
let mut obj = OcflObject::init(
    "/data/storage/obj-01",
    "ark:/12345/obj-01",
    DigestAlgorithm::Sha512,
    OcflVersion::V1_1,
)?;

// Stage files into the active version
obj.stage_file("docs/report.pdf", Path::new("/tmp/report.pdf"))?;
obj.stage_file("data/records.csv", Path::new("/tmp/records.csv"))?;

// Commit version v1
let user = User {
    name: "Alice Smith".into(),
    address: Some("mailto:alice@example.org".into()),
};
obj.commit_version(Some("Initial ingest".into()), Some(user))?;
```

---

### C. Extracting Content

```rust
use gocfl_core::OcflObject;
use std::path::Path;

let obj = OcflObject::load("/data/storage/obj-01")?;

// Extract latest version (HEAD)
obj.extract_version(None, Path::new("/tmp/extracted-head"))?;

// Extract a specific historical version (e.g. "v1")
obj.extract_version(Some("v1"), Path::new("/tmp/extracted-v1"))?;
```
