# OCFL Numbered & Layout Extensions (`gocfl-extensions`)

The `gocfl-extensions` crate provides implementations of community and standard OCFL extensions that begin with numbers (excluding mutable-head).

---

## 1. Extension Catalog Overview

```mermaid
graph TD
    subgraph "Storage Layout Extensions (Root Directory Mapping)"
        E0002["0002-flat-direct-storage-layout<br/>(Direct 1:1 ID to Path)"]
        E0003["0003-hash-and-id-n-tuple-storage-layout<br/>(Hashed N-Tuple with Encapsulation)"]
        E0004["0004-hashed-n-tuple-storage-layout<br/>(Pure Hashed N-Tuple)"]
        E0006["0006-flat-omit-prefix-storage-layout<br/>(Delimiter Prefix Omission)"]
        E0007["0007-n-tuple-omit-prefix-storage-layout<br/>(Pairtree with Zero-Padding)"]
        E0010["0010-differential-n-tuple-omit-prefix-storage-layout<br/>(Differential Segment Lengths)"]
        E0011["0011-direct-clean-path-layout<br/>(Path Sanitization & UTF-Encoding)"]
        E0012["0012-hash-and-no-prefix-id-n-tuple-storage-layout<br/>(Multi-Delimiter Prefix Omission & Hash)"]
    end

    subgraph "Fixity & Digest Extensions"
        E0001["0001-digest-algorithms<br/>(Blake2b, SHA, MD5)"]
        E0009["0009-digest-algorithms<br/>(Extended Hash Algorithms & Size)"]
    end
```

---

## 2. Storage Layout Details

### 0002: Flat Direct Storage Layout
Direct 1:1 mapping of object identifiers to directory names without path modification.
- **Config**: None.
- **Example**: `ark:/12345/item01` -> `ark:/12345/item01`

---

### 0003: Hash and ID N-Tuple Storage Layout
Hashes the object ID, creates an N-tuple directory tree from the digest, and encapsulates the object inside an escaped identifier folder.
- **Parameters**: `digestAlgorithm` (default `sha256`), `tupleSize` (default 3), `numberOfTuples` (default 3).
- **Example**: `..hor/rib:le-$id` -> `487/326/d8c/%2e%2ehor%2frib%3ale-%24id`

```mermaid
flowchart LR
    ID["..hor/rib:le-$id"] --> HASH["Compute SHA-256 Digest<br/>'487326d8c78...'"]
    HASH --> TUPLES["Split first 3x3 chars<br/>487 / 326 / d8c"]
    ID --> ESCAPE["Percent-encode ID<br/>%2e%2ehor%2frib%3ale-%24id"]
    TUPLES --> COMBINE["Join Path"]
    ESCAPE --> COMBINE
    COMBINE --> RESULT["487/326/d8c/%2e%2ehor%2frib%3ale-%24id"]
```

---

### 0004: Hashed N-Tuple Storage Layout
Pure hashed hierarchy where the object directory is either the full digest or a short root.
- **Parameters**: `digestAlgorithm` (default `sha256`), `tupleSize` (default 3), `numberOfTuples` (default 3), `shortObjectRoot` (boolean).

---

### 0006: Flat Omit Prefix Storage Layout
Removes identifier prefixes preceding the configured delimiter (default `:`).
- **Parameters**: `delimiter` (default `:`).
- **Example**: `ark:/12345/item01` (delimiter `/`) -> `item01`

---

### 0007: N-Tuple Omit Prefix Storage Layout
Removes identifier prefix, pads the remaining ID with zeros to fill `tupleSize * numberOfTuples`, splits into tuples, and optionally reverses the root hierarchy.
- **Parameters**: `delimiter`, `tupleSize`, `numberOfTuples`, `zeroPadding`, `reverseObjectRoot`.

---

### 0010: Differential N-Tuple Omit Prefix Storage Layout
Supports heterogeneous tuple segment sizes (e.g. `[2, 3, 2, 4]`).
- **Parameters**: `delimiter`, `tupleSizes: Vec<usize>`, `fullIdentifierAsObjectRoot`.

---

### 0011: Direct Clean Path Layout
Sanitizes forbidden filesystem characters and control characters, replacing or encoding them into `=uXXXX` representations.
- **Parameters**: `maxPathLength`, `maxSegmentLength`, `replacementChar`, `encodeUtf`.

---

### 0012: Hash and No-Prefix ID N-Tuple Storage Layout
Omits prefixes across multiple configured delimiters and hashes the non-prefixed ID into N-tuples.
- **Parameters**: `digestAlgorithm`, `tupleSize`, `numberOfTuples`, `delimiters: Vec<String>`.

---

## 3. Registration & Usage Example in Rust

`register_all_extensions(&mut manager)` registers:
- Built-in extensions via `manager.register_builtins()` (`initial` and `NNNN-gocfl-extension-manager` in both `storageroot` and `object` scopes)
- Digest extensions (`Digest0001Extension`, `Digest0009Extension`) in `ExtensionScope::Object`
- All storage layout extensions (`0002`, `0003`, `0004`, `0006`, `0007`, `0010`, `0011`, `0012`) in `ExtensionScope::StorageRoot`

```rust
use gocfl_core::extension::{ExtensionManager, StorageLayoutExtension};
use gocfl_extensions::{register_all_extensions, HashAndIdNTupleLayout};

let mut manager = ExtensionManager::new();
register_all_extensions(&mut manager);

let layout = HashAndIdNTupleLayout::default();
let path = layout.build_storage_path("ark:/12345/item01").unwrap();
println!("Layout path: {}", path);
```
