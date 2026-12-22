# OCFL Inventory Model (`gocfl_core::inventory`)

The `Inventory` struct represents the canonical `inventory.json` metadata document required in every OCFL Object and version directory.

---

## 1. Inventory Data Structure & Schema

```mermaid
classDiagram
    class Inventory {
        +String id
        +String type
        +DigestAlgorithm digest_algorithm
        +String head
        +Option~String~ content_directory
        +Manifest manifest
        +HashMap~String, Version~ versions
        +Option~Fixity~ fixity
        +save(path, algo)$ Result~()~
        +load(path)$ Result~Inventory~
    }

    class Manifest {
        +HashMap~String, Vec~String~~ entries
        +get_paths(digest) Option~&Vec~String~~
        +insert(digest, path)
    }

    class Version {
        +String created
        +Option~String~ message
        +Option~User~ user
        +Manifest state
    }

    class User {
        +String name
        +Option~String~ address
    }

    class Fixity {
        +HashMap~DigestAlgorithm, HashMap~String, Vec~String~~~ entries
    }

    Inventory *-- Manifest : manifest
    Inventory *-- Version : versions map
    Inventory *-- Fixity : optional fixity
    Version *-- User : user info
    Version *-- Manifest : logical state
```

---

## 2. Example `inventory.json`

```json
{
  "id": "ark:/12345/bcd987",
  "type": "https://ocfl.io/1.1/spec/#inventory",
  "digestAlgorithm": "sha512",
  "head": "v2",
  "contentDirectory": "content",
  "manifest": {
    "4d7b...": ["v1/content/document.pdf"],
    "8a2f...": ["v1/content/image.png"],
    "3c91...": ["v2/content/document_v2.pdf"]
  },
  "versions": {
    "v1": {
      "created": "2026-12-22T19:00:00Z",
      "message": "Initial ingest",
      "user": {
        "name": "Alice Smith",
        "address": "mailto:alice@example.org"
      },
      "state": {
        "4d7b...": ["document.pdf"],
        "8a2f...": ["image.png"]
      }
    },
    "v2": {
      "created": "2026-12-22T19:30:00Z",
      "message": "Updated document",
      "user": {
        "name": "Bob Jones",
        "address": "mailto:bob@example.org"
      },
      "state": {
        "3c91...": ["document.pdf"],
        "8a2f...": ["image.png"]
      }
    }
  }
}
```
