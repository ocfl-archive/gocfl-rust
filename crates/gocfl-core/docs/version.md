# OCFL Versions & Namaste (`gocfl_core::version`)

OCFL specification versions (`1.0` and `1.1`) are tracked and identified via `Namaste` declaration files in the root of repositories and objects.

---

## 1. Specification Conformance Matrix

| Specification | Storage Root Namaste | Object Namaste | Inventory Type URI |
| :--- | :--- | :--- | :--- |
| **OCFL v1.0** | `0=ocfl_1.0` (`ocfl_1.0\n`) | `0=ocfl_object_1.0` (`ocfl_object_1.0\n`) | `https://ocfl.io/1.0/spec/#inventory` |
| **OCFL v1.1** | `0=ocfl_1.1` (`ocfl_1.1\n`) | `0=ocfl_object_1.1` (`ocfl_object_1.1\n`) | `https://ocfl.io/1.1/spec/#inventory` |

---

## 2. Version Detection Mechanism

```mermaid
sequenceDiagram
    autonumber
    actor Engine as OcflEngine
    participant Dir as Target Directory
    participant Detector as Namaste Detector

    Engine->>Dir: Scan directory root entries
    Dir-->>Detector: List of file names
    Detector->>Detector: Match regex `^0=ocfl_object_(.+)$` or `^0=ocfl_(.+)$`
    Detector->>Dir: Read matching file content to verify match
    Detector-->>Engine: Some(OcflVersion::V1_1)
```
