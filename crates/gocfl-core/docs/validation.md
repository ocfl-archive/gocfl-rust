# OCFL Validation Engine (`gocfl_core::validation`)

The `gocfl-core` validation engine validates OCFL Objects and Storage Roots against the official Oxford Common File Layout specification rules (E000–E112, W000–W016).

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

## 2. Complete Standard Validation Code Catalog

The validation module provides complete, strongly typed definitions for all official OCFL error and warning codes for **OCFL v1.0** and **OCFL v1.1**:

- **Errors (`E000`–`E112`)**: Covers object root constraints (`E001`), Namaste declarations (`E002`–`E007`, `E069`), inventory structure and schemas (`E033`–`E057`), sidecar checksum files (`E058`–`E061`), version histories and forward delta (`E008`–`E032`, `E064`–`E067`), storage root layouts (`E069`–`E089`), manifest digest integrity (`E092`–`E102`), and extension conformance (`E103`–`E112`).
- **Warnings (`W000`–`W016`)**: Covers recommended naming conventions, version padding consistency, digest algorithm best practices (`sha512`), and non-standard inventory fields.
- **Specification Version Mapping**: Automatically maps legacy/changed codes across specifications (e.g. `E104 -> E001` in v1.0, `E068 -> E000` in v1.1).

### Key Error Codes Overview

| Code | Type | Scope | Description |
| :--- | :--- | :--- | :--- |
| **`E001`** | Error | Object Root | OCFL Object Root must not contain files/directories other than specified. |
| **`E003`** | Error | Object Root | Exactly one version declaration Namaste file in object root. |
| **`E034`** | Error | Inventory | OCFL Object Root must contain an `inventory.json` file. |
| **`E058`** | Error | Sidecar | Every `inventory.json` must have an accompanying sidecar digest file. |
| **`E060`** | Error | Sidecar | Sidecar file digest must match the calculated digest of `inventory.json`. |
| **`E069`** | Error | Storage Root | Storage root must contain exactly one Namaste declaration (`0=ocfl_1.x`). |
| **`E070`** | Error | Storage Root | Storage root layout extension must be valid and conformant. |
| **`E092`** | Error | Manifest | Manifest files must exist on disk and match declared cryptographic digests. |
| **`E104`** | Error | Extensions | Extension directories and config files must follow OCFL layout rules. |
| **`W001`** | Warning | Security | Digest algorithm should preferably use SHA-512. |

---

## 3. Programmatic Usage

### Looking up Validation Code Metadata

```rust
use gocfl_core::spec::OcflVersion;
use gocfl_core::validation::{get_validation_error, ErrorCode};

// Look up standard specification description and reference URL
let err_def = get_validation_error(OcflVersion::V1_1, ErrorCode::E001);
println!("Code: {}", err_def.code);
println!("Spec Desc: {}", err_def.description);
println!("Ref Link: {}", err_def.ref_url);
```

### Validating Objects and Storage Roots

```rust
use gocfl_core::object::OcflObject;
use std::path::PathBuf;

let obj = OcflObject::load(PathBuf::from("/var/data/repo/obj-01"))?;
let mut report = obj.validate()?;

if report.is_valid() {
    println!("Object is fully valid.");
} else {
    report.compact(); // Sort and deduplicate issues
    println!("{}", report.to_string_pretty());
}
```
