# Storage Root Management (`gocfl_core::storage_root`)

A **Storage Root** is the top-level directory in an OCFL repository hierarchy. It contains repository-level Namaste declarations (e.g. `0=ocfl_1.1`), layout configurations (`ocfl_layout.json`), repository extensions, and hierarchical object storage paths.

---

## 1. Storage Root Architecture

```mermaid
classDiagram
    class StorageRoot {
        +PathBuf root_path
        +OcflVersion version
        +Option~Arc~dyn StorageRootExtension~~ layout
        +init(path, version, layout)$ Result~StorageRoot~
        +load(path)$ Result~StorageRoot~
        +object_path(id) Result~String~
        +object_exists(id) bool
        +list_objects() Result~Vec~String~~
        +validate() Result~ValidationReport~
    }

    class StorageRootExtension {
        <<trait>>
        +name() &str
        +build_storage_root_path(id) Result~String~
        +config_json() Result~String~
    }

    StorageRoot o-- StorageRootExtension : uses layout
```

---

## 2. Directory Layout & Structure

```text
/my-ocfl-repository/
├── 0=ocfl_1.1                  <- Namaste conformance file
├── ocfl_1.1.md                 <- OCFL specification document
├── ocfl_layout.json            <- Layout extension declaration
├── extensions/                 <- Root extensions directory
│   └── 0003-hash-and-id-n-tuple-storage-layout/
│       └── config.json
└── 487/                        <- N-tuple layout hierarchy
    └── 326/
        └── d8c/
            └── ark+=12345=item01/   <- OCFL Object directory
                ├── 0=ocfl_object_1.1
                ├── inventory.json
                ├── inventory.json.sha512
                └── v1/
```

---

## 3. Storage Root Lifecycle & Discovery

```mermaid
sequenceDiagram
    autonumber
    actor App as Application / CLI
    participant SR as StorageRoot
    participant FS as Local Filesystem
    participant Layout as Layout Extension (e.g. 0003)

    App->>SR: StorageRoot::init(path, V1_1, Some(layout))
    SR->>FS: write "0=ocfl_1.1" -> "ocfl_1.1\n"
    SR->>FS: write "ocfl_layout.json"
    SR->>FS: write "extensions/<layout-name>/config.json"
    
    App->>SR: sr.object_path("ark:/12345/item01")
    SR->>Layout: build_storage_root_path("ark:/12345/item01")
    Layout-->>SR: "487/326/d8c/ark+=12345=item01"
    SR-->>App: "487/326/d8c/ark+=12345=item01"

    App->>SR: sr.list_objects()
    SR->>FS: recursive walk looking for "0=ocfl_object_*"
    FS-->>SR: discovered paths
    SR-->>App: Vec<String>
```
