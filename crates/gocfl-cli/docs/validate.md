# `gocfl validate`

Validates an OCFL storage root or individual OCFL object against specification rules.

---

## Synopsis

```bash
gocfl validate --root <PATH> [--id <OBJECT_ID>]
```

---

## Options

- `--root <PATH>`: Storage root path.
- `--id <OBJECT_ID>`: Optional object identifier. If omitted, the entire storage root and all discovered objects are validated.

---

## Example

```bash
# Validate entire repository
gocfl validate --root /data/storage

# Validate a specific object
gocfl validate --root /data/storage --id "ark:/12345/item01"
```
