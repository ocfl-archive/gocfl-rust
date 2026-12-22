# OCFL Command-Line Interface (`gocfl-cli`)

`gocfl` is the native CLI utility for initializing repositories, managing OCFL objects, adding and extracting versions, validating compliance, and inspecting extensions.

---

## 1. Command Tree & Architecture

```mermaid
graph TD
    gocfl["gocfl (CLI Root)"]
    
    gocfl --> init["init<br/>(Initialize Storage Root)"]
    gocfl --> create["create<br/>(Create new OCFL object)"]
    gocfl --> add["add<br/>(Stage files & commit version)"]
    gocfl --> extract["extract<br/>(Extract version or head content)"]
    gocfl --> validate["validate<br/>(Validate object or storage root)"]
    gocfl --> extension["extension<br/>(list & info)"]
    
    extension --> ext_list["extension list"]
    extension --> ext_info["extension info"]
```

---

## 2. Command Index & Reference

| Command | Description | Documentation |
| :--- | :--- | :--- |
| **`gocfl init`** | Initializes a new OCFL storage root with layout configuration. | [**init.md**](init.md) |
| **`gocfl create`** | Bootstraps a new OCFL object within a storage root or standalone. | [**create.md**](create.md) |
| **`gocfl add`** | Adds files to an object, updates manifest, and commits a new version. | [**add.md**](add.md) |
| **`gocfl extract`** | Extracts files from HEAD or a specific version to a target directory. | [**extract.md**](extract.md) |
| **`gocfl validate`** | Validates specification compliance, digests, and forward deltas. | [**validate.md**](validate.md) |
| **`gocfl extension`** | Lists all registered extensions and displays parameter details. | [**extension.md**](extension.md) |
