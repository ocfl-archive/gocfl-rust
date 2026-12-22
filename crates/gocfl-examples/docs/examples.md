# OCFL Examples & Lifecycle Guide (`gocfl-examples`)

The `gocfl-examples` crate provides an executable end-to-end demonstration of the complete Oxford Common File Layout repository lifecycle in Rust.

---

## 1. Lifecycle Sequence Flow

```mermaid
sequenceDiagram
    autonumber
    participant App as Examples Binary
    participant SR as StorageRoot
    participant Obj as OcflObject
    participant Val as Validator

    App->>SR: Initialize root with Layout 0003
    App->>Obj: Initialize Object `ark:/12345/item-01`
    
    rect rgb(230, 240, 255)
        note over App,Obj: Version 1 (Initial Deposit)
        App->>Obj: Stage `sample.txt` & `data.json`
        App->>Obj: Commit version v1
    end

    rect rgb(240, 255, 240)
        note over App,Obj: Version 2 (Forward-Delta Update)
        App->>Obj: Update `sample.txt` & Stage `photo.jpg`
        App->>Obj: Commit version v2 (deduplicating `data.json`)
    end

    App->>Obj: Extract version v1 & v2 to disk
    App->>Val: Run full structural validation on repository
    Val-->>App: Report (0 errors, 0 warnings, Valid)
```

---

## 2. Running the Example

```bash
cargo run -p gocfl-examples
```

Expected output:
```text
=== GOCFL-RUST End-to-End Lifecycle Example ===
1. Initializing Storage Root with Layout 0003 at: ...
2. Creating and populating Object: ark:/12345/item-01 (v1)
   -> Staging files...
   -> Committed Version v1
3. Updating Object with Version 2 (Forward-Delta)
   -> Updated sample.txt and added photo.jpg
   -> Committed Version v2
4. Extracting Versions to Disk
   -> Extracted v1 and v2
5. Validating Storage Root and Object
   -> Validation SUCCESS: Valid OCFL 1.1 repository (0 errors, 0 warnings)
=== Example Completed Successfully! ===
```
