# OCFL Object Management (`gocfl_core::object`)

The `OcflObject` struct encapsulates the complete lifecycle of an Oxford Common File Layout (OCFL) object, implementing **forward-delta versioning**, content deduplication, manifest and state mappings, extraction, and validation.

---

## 1. Object State & Forward-Delta Model

```mermaid
graph TD
    subgraph "OCFL Object: ark:/12345/item01"
        INV["inventory.json<br/>(Digest Algorithm: SHA-512)"]
        
        subgraph "Manifest (Physical Files on Disk)"
            M1["hash_A -> v1/content/document.pdf"]
            M2["hash_B -> v1/content/image.png"]
            M3["hash_C -> v2/content/document_updated.pdf"]
        end

        subgraph "Version States (Logical Views)"
            subgraph "Version 1"
                S1["document.pdf -> hash_A<br/>image.png -> hash_B"]
            end
            subgraph "Version 2 (Deduplicated)"
                S2["document.pdf -> hash_C (modified)<br/>image.png -> hash_B (reused/deduplicated)"]
            end
        end

        INV --> Manifest
        INV --> Versions
    end
```

---

## 2. Object Lifecycle State Machine

```mermaid
stateDiagram-v2
    [*] --> Initialized: create_object()
    [*] --> Loaded: open_object() / load()
    
    Initialized --> Staging: start_version()
    Loaded --> Staging: start_version()
    
    Staging --> Staging: add_file() / add_bytes()
    Staging --> Committed: commit_version()
    
    Committed --> Staging: start_version()
    Committed --> Extracting: extract()
    Committed --> Validating: validate()
    
    Extracting --> Committed
    Validating --> Committed
```

---

## 3. Version Mutation & Commit Sequence

```mermaid
sequenceDiagram
    autonumber
    actor Client as Application
    participant Obj as OcflObject
    participant VB as VersionBuilder
    participant FS as Local Filesystem

    Client->>Obj: start_version(user, "Add report")
    Obj-->>Client: VersionBuilder
    Client->>VB: add_file("data/doc.pdf", "/local/doc.pdf")
    Client->>VB: add_bytes("meta.json", data)
    Client->>Obj: commit_version(builder)
    Obj->>FS: create version directory (e.g. "v1/content")
    Obj->>FS: write / stage content files
    Obj->>Obj: compute digests & update inventory manifest & state
    Obj->>FS: write "v1/inventory.json" & "v1/inventory.json.sha512"
    Obj->>FS: write root "inventory.json" & "inventory.json.sha512"
    Obj-->>Client: Result<String> (HEAD version)
```
