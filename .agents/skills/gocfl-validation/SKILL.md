---
name: gocfl-validation
description: Guide for validating OCFL Storage Roots and Objects in gocfl-rust. Use when verifying OCFL compliance (v1.0/v1.1), sidecar digests, inventory manifest integrity, version lineages, fixity checks, and analyzing ValidationReport outputs.
---

# GOCFL Rust Validation Guide

`gocfl-rust` includes a comprehensive validation engine compliant with the [OCFL Specification](https://ocfl.io/) (v1.0 & v1.1), supporting all official validation error codes (`E000`–`E112`) and warning codes (`W000`–`W016`).

---

## 1. Validation Architecture

Validation logic resides in `gocfl-core::validation`:

- **`ErrorCode`**: Strongly typed enum with all official OCFL codes (`E000`..`E112`, `W000`..`W016`, `Custom`).
- **`ValidationError`**: Complete specification definition including standard text, specification link (`ref_url`), dynamic context, and version mapping.
- **`ValidationIssue`**: Serializable issue representation recorded during validation runs.
- **`ValidationReport`**: Collects validation status, categorized error and warning issues, deduplication, and formatting.

```rust
use gocfl_core::spec::OcflVersion;
use gocfl_core::validation::{get_validation_error, ErrorCode, ValidationReport};

let err = get_validation_error(OcflVersion::V1_1, ErrorCode::E001);
println!("Code: {}, Ref: {}", err.code, err.ref_url);

let mut report = ValidationReport::new();
assert!(report.is_valid());
```

---

## 2. Object Validation Checks

When validating an `OcflObject`, `gocfl-rust` verifies:

1. **Namaste Marker (`E001`–`E007`)**:
   - Presence of `0=ocfl_object_1.0` or `0=ocfl_object_1.1` at the object root.
   - Exact content matches file name.
2. **Root Inventory (`E033`–`E057`)**:
   - Valid JSON syntax and adherence to schema.
   - `id` matches object identifier.
   - `type` equals `https://ocfl.io/1.0/spec/#inventory` or `https://ocfl.io/1.1/spec/#inventory`.
   - `digestAlgorithm` is a supported cryptographic algorithm (`sha512`, `sha256`, etc.).
   - `head` points to the most recent version in `versions`.
3. **Sidecar Digest (`E058`–`E061`)**:
   - Sidecar file (`inventory.json.<digestAlgorithm>`) exists and contains valid hex digest + file name.
   - Calculated digest of root `inventory.json` strictly matches sidecar.
4. **Version Consistency & Immutability (`E008`–`E032`)**:
   - Sequential version numbers (`v1`, `v2`, `v3`, ...).
   - Version inventories in `v1/inventory.json`, `v2/inventory.json` match historical states.
   - Version timestamps adhere to RFC 3339 / ISO 8601 UTC.
5. **Manifest & Content Directory Integrity (`E092`–`E102`)**:
   - All physical files referenced in `manifest` exist on disk.
   - Calculated file checksums on disk match their declared manifest digests.
   - No unexpected untracked files exist inside version `content/` directories.
6. **Extensions Conformance (`E103`–`E112`)**:
   - Extension directories in `extensions/` follow specification and registered layouts.

---

## 3. Validating an Object Programmatically

```rust
use std::path::PathBuf;
use gocfl_core::object::OcflObject;

let object = OcflObject::load(PathBuf::from("/var/data/repo/obj-01"))?;
let mut report = object.validate()?;

if report.is_valid() {
    println!("Object is fully valid.");
} else {
    report.compact();
    eprintln!("Object validation failed with {} errors:", report.errors().len());
    for err in report.errors() {
        eprintln!(" - {}", err);
    }
}
```

---

## 4. Storage Root Validation Checks

When validating a `StorageRoot`, `gocfl-rust` verifies:

1. **Root Namaste Marker (`E069`–`E071`)**:
   - Presence of `0=ocfl_1.0` or `0=ocfl_1.1` in repository root.
2. **Layout Extension (`E070`–`E075`)**:
   - Validity of `ocfl_layout.json` and active layout extension configuration in `extensions/`.
3. **Recursive Object Discovery**:
   - Traverses the entire directory hierarchy.
   - Discovers all contained OCFL Objects and validates each object individually.
   - Ensures no rogue files or invalid structures exist in intermediate hierarchy nodes.

```rust
use std::path::PathBuf;
use gocfl_core::extension::ExtensionManager;
use gocfl_core::storageroot::StorageRoot;
use gocfl_extensions::register_all_extensions;

let mut manager = ExtensionManager::new();
register_all_extensions(&mut manager);

let root = StorageRoot::load(PathBuf::from("/var/data/repo"), manager)?;
let mut report = root.validate()?;
report.compact();

println!("{}", report.to_string_pretty());
```

---

## 5. CLI Validation

Validation can be executed directly from the terminal using `gocfl-cli`:

```bash
# Validate entire storage root
gocfl validate --root /var/data/repo

# Validate single object
gocfl validate --object-path /var/data/repo/obj-01
```
