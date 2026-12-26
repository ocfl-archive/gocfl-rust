# Architecture & Design of gocfl-rust

The `gocfl-rust` workspace provides a high-performance, memory-safe, and modular implementation of the **Oxford Common File Layout (OCFL)** specification (v1.0 and v1.1).

---

## Workspace Architecture

```mermaid
flowchart TD
    subgraph Applications ["Application & Examples Layer"]
        CLI["gocfl-cli<br/><i>(Terminal CLI tool with clap)</i>"]
        EXAMPLES["gocfl-examples<br/><i>(End-to-end repository lifecycle)</i>"]
    end

    subgraph CoreEngine ["gocfl-core (Core OCFL Engine & High-Level Facade)"]
        direction TB
        REPO["OcflRepository & Repository Trait<br/><i>(High-level facade, transactional updates, direct reads)</i>"]
        SR["StorageRoot<br/><i>(Root lifecycle, layout mapping, discovery)</i>"]
        OBJ["OcflObject<br/><i>(Object lifecycle, versioning, manifest/state)</i>"]
        INV["Inventory & Version<br/><i>(inventory.json, versions, fixities)</i>"]
        VAL["Validation Engine<br/><i>(E001-E111 error & warning checks)</i>"]
        EXT_TRAIT["ExtensionManager & Traits<br/><i>(ExtensionScope, StorageLayoutExtension, DefaultConfigProvider, Autoconfigurable)</i>"]

        REPO --> SR
        REPO --> OBJ
        SR --> EXT_TRAIT
        SR --> VAL
        OBJ --> INV
        OBJ --> VAL
        OBJ --> EXT_TRAIT
    end

    subgraph Extensions ["gocfl-extensions"]
        direction TB
        LAYOUTS["Storage Layouts<br/><i>(0002, 0003, 0004, 0006, 0007, 0010, 0011, 0012)</i>"]
        DIGESTS["Fixity Algorithms<br/><i>(0001, 0009)</i>"]
    end

    subgraph Utilities ["gocfl-utils (Streaming & Path Utils)"]
        direction TB
        MDW["MultiDigestWriter & MultiDigestReader<br/><i>(Parallel cryptographic stream hashing)</i>"]
        PATHS["Path Normalization & Safety<br/><i>(Cross-platform POSIX path validation)</i>"]
        DTIME["ISO 8601 / RFC 3339 Timestamps<br/><i>(UTC timestamp formatting & parsing)</i>"]
    end

    CLI --> CoreEngine
    CLI --> Extensions
    CLI --> Utilities
    EXAMPLES --> CoreEngine
    EXAMPLES --> Extensions
    EXAMPLES --> Utilities
    Extensions --> EXT_TRAIT
    Extensions --> Utilities
    CoreEngine --> Utilities

    %% Styling
    classDef core fill:#2b4c7e,stroke:#4a90e2,stroke-width:2px,color:#ffffff;
    classDef utils fill:#2d6a4f,stroke:#52b788,stroke-width:2px,color:#ffffff;
    classDef ext fill:#6c584c,stroke:#a98467,stroke-width:2px,color:#ffffff;
    classDef app fill:#495057,stroke:#6c757d,stroke-width:2px,color:#ffffff;

    class REPO,SR,OBJ,INV,VAL,EXT_TRAIT core;
    class MDW,PATHS,DTIME utils;
    class LAYOUTS,DIGESTS ext;
    class CLI,EXAMPLES app;
```

---

## Core Data Flow & Object Lifecycle

```mermaid
sequenceDiagram
    autonumber
    actor User as Client / CLI
    participant SR as StorageRoot
    participant Ext as Layout Extension (0003)
    participant Obj as OcflObject
    participant Utils as MultiDigestWriter
    participant Disk as Filesystem

    User->>SR: get_or_create_object(id)
    SR->>Ext: build_storage_root_path(id)
    Ext-->>SR: "487/326/d8c/my-obj-01"
    SR->>Obj: init(path, id, Sha512, OcflVersion::V1_1)
    Obj->>Disk: write "0=ocfl_object_1.1"
    
    User->>Obj: stage_file("sub/doc.pdf", source_path)
    Obj->>Utils: stream_copy_and_hash(source_file)
    Utils-->>Obj: digest (e.g. SHA-512 hex)
    Obj->>Disk: write to "v1/content/sub/doc.pdf"
    
    User->>Obj: commit_version("Initial deposit", "Alice <alice@example.com>")
    Obj->>Obj: build inventory.json (manifest, state v1)
    Obj->>Disk: write "inventory.json"
    Obj->>Disk: write "inventory.json.sha512"
    Obj-->>User: Result<Version 1 created>
```

---

## Validation Pipeline Flow

```mermaid
flowchart TD
    Start([Validate Path]) --> CheckNamaste{Namaste File Present?}
    CheckNamaste -- No --> ErrNamaste[Error: E001 / E069 Missing Namaste]
    CheckNamaste -- Yes --> ParseNamaste[Extract OCFL Version]
    
    ParseNamaste --> CheckInventory{inventory.json & sidecar present?}
    CheckInventory -- No --> ErrInv[Error: E034 / E058 Missing Inventory/Sidecar]
    CheckInventory -- Yes --> VerifySidecar{Sidecar Checksum Matches?}
    
    VerifySidecar -- No --> ErrSidecar[Error: E060 Sidecar Mismatch]
    VerifySidecar -- Yes --> ParseInv[Parse Inventory JSON]
    
    ParseInv --> ValidateManifest[Validate Manifest Digests vs Content Files]
    ValidateManifest --> ValidateVersions[Validate Version Head, States & Sequences]
    ValidateVersions --> ValidateFixities[Validate Fixity Blocks]
    
    ValidateFixities --> AllValid{Errors found?}
    AllValid -- Yes --> ReportErrors[Return ValidationReport with Errors/Warnings]
    AllValid -- No --> ReportSuccess[Valid OCFL Object / Storage Root]
```
