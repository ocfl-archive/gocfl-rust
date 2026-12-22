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
    [*] --> Initialized: OcflObject::init()
    [*] --> Loaded: OcflObject::load()
    
    Initialized --> Staging: stage_file() / stage_reader()
    Loaded --> Staging: stage_file() / stage_reader()
    
    Staging --> Staging: more files staged
    Staging --> Committed: commit_version(msg, user)
    
    Committed --> Staging: new version update
    Committed --> Extracting: extract_version()
    Committed --> Validating: validate()
```

---

## 3. Version Mutation & Commit Sequence

```mermaid
sequenceDiagram
    autonumber
    actor Client as Application
    participant Obj as OcflObject
    participant Utils as MultiDigestWriter
    participant FS as Local Filesystem

    Client->>Obj: stage_file("data/doc.pdf", "/local/doc.pdf")
    Obj->>FS: open source file
    Obj->>Utils: write to staging directory with MultiDigestWriter
    Utils-->>Obj: digest (SHA-512) & bytes written
    Obj->>Obj: record staged file in pending version state
    
    Client->>Obj: commit_version("Add report", User)
    Obj->>FS: create version folder (e.g. "v1/content")
    Obj->>FS: move staged files into version content directory
    Obj->>Obj: update inventory manifest & state
    Obj->>FS: write "v1/inventory.json" & "v1/inventory.json.sha512"
    Obj->>FS: write root "inventory.json" & "inventory.json.sha512"
    Obj-->>Client: Result<Ok>
```
