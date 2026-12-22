# OCFL Validation Engine (`gocfl_core::validation`)

The `gocfl-core` validation engine validates OCFL Objects and Storage Roots against the official Oxford Common File Layout specification rules (E001–E111, W001–W016).

---

## 1. Validation Architecture & Flow

```mermaid
flowchart TD
    Target[OCFL Object / Storage Root Path] --> NamasteCheck[1. Namaste Conformance Check]
    
    NamasteCheck -->|Valid| InvSidecarCheck[2. Inventory & Sidecar Checksum Validation]
    NamasteCheck -->|Missing/Invalid| E_Namaste[Error E001 / E069]
    
    InvSidecarCheck -->|Match| ManifestDigestCheck[3. Content Files vs Manifest Hash Verification]
    InvSidecarCheck -->|Mismatch| E_Sidecar[Error E060]
    
    ManifestDigestCheck -->|Verified| VersionSequenceCheck[4. Version Sequence & Forward-Delta Check]
    ManifestDigestCheck -->|Mismatch| E_Digest[Error E092]
    
    VersionSequenceCheck -->|Valid| Report[Generate ValidationReport]
    VersionSequenceCheck -->|Invalid| E_Version[Error E010 / E040]
```

---

## 2. Key Validation Codes Supported

| Code | Severity | Description |
| :--- | :--- | :--- |
| **`E001`** | Error | OCFL Object root MUST contain exactly one Namaste declaration (`0=ocfl_object_1.x`). |
| **`E034`** | Error | An OCFL Object root MUST contain an `inventory.json` file. |
| **`E058`** | Error | Every `inventory.json` MUST have an accompanying digest sidecar file. |
| **`E060`** | Error | The sidecar file digest MUST exactly match the calculated digest of `inventory.json`. |
| **`E069`** | Error | Storage Root MUST contain exactly one Namaste declaration (`0=ocfl_1.x`). |
| **`E092`** | Error | Every file in the manifest MUST exist on disk and match its declared cryptographic digest. |
| **`W001`** | Warning | Inventory sidecar algorithm should use SHA-512 for optimal security. |

---

## 3. Usage Example

```rust
use gocfl_core::validation::Validator;
use std::path::Path;

let report = Validator::validate_object(Path::new("/data/storage/obj-01"))?;

if report.is_valid() {
    println!("Object is fully valid conforming to OCFL {}", report.version.unwrap());
} else {
    for err in &report.errors {
        eprintln!("Error [{}]: {}", err.code, err.message);
    }
    for warn in &report.warnings {
        eprintln!("Warning [{}]: {}", warn.code, warn.message);
    }
}
```
