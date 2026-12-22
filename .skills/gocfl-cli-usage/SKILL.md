---
name: gocfl-cli-usage
description: Guide for using the gocfl command-line interface (CLI) binary in Rust. Use when executing CLI commands to initialize repositories, create objects, add versions, extract files, validate storage roots and objects, and inspect inventory metadata.
---

# GOCFL Rust CLI Usage Guide

The `gocfl-cli` package provides a standalone binary (`gocfl`) for managing Oxford Common File Layout (OCFL) repositories, storage roots, and objects directly from the terminal.

---

## 1. Building and Installing the CLI

```bash
# Build release binary
cargo build --release -p gocfl-cli

# Run directly via Cargo
cargo run -p gocfl-cli -- --help
```

---

## 2. Command Reference

### 2.1 Initializing a Storage Root (`init`)

Initialize a new OCFL Storage Root directory:

```bash
# Initialize storage root with default layout (v1.1)
gocfl init --root /var/data/ocfl-repo

# Initialize with specific layout extension (e.g. 0003-hash-and-id-n-tuple-storage-layout)
gocfl init --root /var/data/ocfl-repo --layout 0003-hash-and-id-n-tuple-storage-layout

# Initialize OCFL v1.0 root
gocfl init --root /var/data/ocfl-repo --ocfl-version 1.0
```

### 2.2 Creating a New Object (`create`)

```bash
# Create object inside repository
gocfl create --root /var/data/ocfl-repo --id "ark:/12345/record-01"

# Create object with specific digest algorithm (e.g. sha256 or blake2b-512)
gocfl create --root /var/data/ocfl-repo --id "ark:/12345/record-01" --digest-algorithm sha256

# Create standalone object at specific path
gocfl create --object-path /var/data/my-standalone-object --id "record-01"
```

### 2.3 Adding Files and Committing Versions (`add`)

```bash
# Add single files with explicit logical mapping (<source>=<logical>)
gocfl add --root /var/data/ocfl-repo --id "ark:/12345/record-01" \
    --file "README.md=README.md" \
    --file "scans/scan01.tif=data/scan01.tif" \
    --message "Initial deposit" \
    --user-name "Archivist Alice" \
    --user-address "alice@archive.org"

# Add an entire directory recursively
gocfl add --root /var/data/ocfl-repo --id "ark:/12345/record-01" \
    --dir "staging_folder/" \
    --message "Add documents directory"

# Add to a standalone object
gocfl add --object-path /var/data/my-standalone-object \
    --file "metadata.xml" \
    --message "Deposit metadata"
```

### 2.4 Extracting Object Files (`extract`)

```bash
# Extract HEAD version of an object
gocfl extract --root /var/data/ocfl-repo --id "ark:/12345/record-01" --dest /tmp/extracted_head

# Extract a specific historical version (e.g. v1)
gocfl extract --root /var/data/ocfl-repo --id "ark:/12345/record-01" --version-id v1 --dest /tmp/extracted_v1

# Extract standalone object
gocfl extract --object-path /var/data/my-standalone-object --dest /tmp/extracted_obj
```

### 2.5 Validating Storage Roots & Objects (`validate`)

```bash
# Validate entire storage root (all objects and structure)
gocfl validate --root /var/data/ocfl-repo

# Validate single object in storage root
gocfl validate --root /var/data/ocfl-repo --id "ark:/12345/record-01"

# Validate standalone object path
gocfl validate --object-path /var/data/my-standalone-object
```

### 2.6 Listing and Inspecting Objects (`list`, `info`, `extensions`)

```bash
# List all objects in storage root
gocfl list --root /var/data/ocfl-repo

# Show object details and version history
gocfl info --root /var/data/ocfl-repo --id "ark:/12345/record-01"

# List supported layout and digest extensions
gocfl extensions
```
