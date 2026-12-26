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

## 2. Digest Algorithm Extensions

Both digest extensions are registered in the `object` scope. Their extension structs describe the numbered extension configuration; digest calculation and supported algorithm parsing are provided by `gocfl-utils::DigestAlgorithm`.

### 0001: Digest Algorithms

Supports `md5`, `sha1`, `sha256`, `sha512`, and `blake2b-512`. Its configuration contains only `extensionName`.

### 0009: Digest Algorithms

Adds `blake2b-160`, `blake2b-256`, `blake2b-384`, `blake2s-256`, `sha512/256`, `sha3-256`, `sha3-384`, and `sha3-512`. Its configuration contains only `extensionName`.

---

## 3. Storage Layout Details

### 0002: Flat Direct Storage Layout
Direct 1:1 mapping of object identifiers to directory names without path modification or escaping. The identifier may therefore contain path separators.
- **Config**: None.
- **Example**: `ark:/12345/item01` -> `ark:/12345/item01`

---

### 0003: Hash and ID N-Tuple Storage Layout
Hashes the object ID, creates an N-tuple directory tree from the digest, and encapsulates the object inside an escaped identifier folder.
- **Parameters**: `digestAlgorithm` (default `sha256`), `tupleSize` (default 3), `numberOfTuples` (default 3).
- **Example**: `..hor/rib:le-$id` -> `487/326/d8c/%2e%2ehor%2frib%3ale-%24id`
- Characters other than ASCII letters, digits, `-`, and `_` are percent-encoded by UTF-8 byte; the encoded ID is limited to 100 characters before a digest suffix is added for longer IDs.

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
- With `shortObjectRoot: false`, the final path component is the complete digest; when `true`, it is the digest remainder after the configured tuple prefix.

---

### 0006: Flat Omit Prefix Storage Layout
Uses the substring following the last occurrence of the configured delimiter (default `:`); if no delimiter is present, it keeps the identifier unchanged.
- **Parameters**: `delimiter` (default `:`).
- **Example**: `urn:uuid:6e8bc430` (delimiter `:`) -> `6e8bc430`

---

### 0007: N-Tuple Omit Prefix Storage Layout
Uses the substring after the last delimiter, pads it to `tupleSize * numberOfTuples`, optionally reverses that padded value, then emits the tuples followed by the unmodified suffix as the object directory.
- **Parameters**: `delimiter`, `tupleSize`, `numberOfTuples`, `zeroPadding`, `reverseObjectRoot`.
- `zeroPadding` accepts `left` or `right`; any other value leaves the suffix unpadded. Defaults are `:`, `3`, `3`, `left`, and `false` respectively.

---

### 0010: Differential N-Tuple Omit Prefix Storage Layout
Splits the substring after the last delimiter into heterogeneous tuple segments (for example, `[2, 3, 2, 4]`). The suffix must have exactly the sum of those segment lengths and contain printable ASCII characters.
- **Parameters**: `delimiter`, `tupleSegmentSizes: Vec<usize>`, `fullIdentifierAsObjectRoot`.
- **Example**: `namespace:12887296234` with segment sizes `[2, 3, 2, 4]` -> `12/887/29/6234`.

---

### 0011: Direct Clean Path Layout
Splits the identifier on `/`, removes empty components, and sanitizes each remaining path segment. Dangerous/control characters can be removed or replaced; with `utfEncode: true`, those characters and whitespace are encoded as `=uXXXX`.
- **Parameters**: `maxPathnameLen` (default `32000`), `maxPathSegmentLen` (default `127`), `replacementString` (default empty), `whitespaceReplacementString` (default empty), `utfEncode` (default `false`), `fallbackDigestAlgorithm` (default `sha512`), `fallbackFolder` (default `fallback`), `numberOfFallbackTuples` (default `0`), and `fallbackTupleSize` (default `0`).
- If a cleaned segment or full path exceeds its configured length, the implementation builds a digest-based fallback path.

---

### 0012: Hash and No-Prefix ID N-Tuple Storage Layout
Finds the rightmost match among the configured delimiters before the final identifier byte, hashes the resulting suffix, and uses that digest for the N-tuple prefix. The suffix is percent-encoded for the final object directory; a delimiter at the very end is not treated as a prefix separator.
- **Parameters**: `digestAlgorithm`, `tupleSize`, `numberOfTuples`, `delimiters: Vec<String>`.
- Defaults are `sha256`, `3`, `3`, and an empty delimiter list (no prefix removal).

---

## 4. Registration & Usage Example in Rust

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

The digest extensions `0001` and `0009` are registered in the `object` scope. Their available algorithms are implemented by `gocfl-utils`; the extension descriptors themselves do not calculate digests. See [configuration defaults](configuration.md) and [testing](testing.md) for additional crate guidance.
