# Path Normalization & Safety (`gocfl_utils::paths`)

The OCFL specification requires paths in manifests, states, and inventory files to use forward slashes (`/`), avoid leading and trailing slashes, and prohibit illegal segments such as `.` or `..`.

---

## 1. Path Safety & Normalization Pipeline

```mermaid
flowchart LR
    RawPath["Raw Path<br/>(e.g. 'data\\sub//file.txt/')"] --> Normalize["normalize_ocfl_path()"]
    Normalize --> CleanPath["Clean Forward-Slash Path<br/>'data/sub/file.txt'"]
    CleanPath --> Validate["validate_ocfl_path()"]
    Validate --> SafePath["Verified Safe OCFL Path"]
```

---

## 2. Functions

- `normalize_ocfl_path(p: &str) -> String`: Converts backslashes to forward slashes, trims leading and trailing slashes, and collapses duplicate slashes.
- `validate_ocfl_path(p: &str) -> Result<()>`: Validates that the path does not contain illegal segments (`.`, `..`, leading/trailing slashes).
- `path_to_ocfl_string<P: AsRef<Path>>(path: P) -> String`: Converts platform filesystem paths to normalized OCFL string representations.
- `ocfl_string_to_path(ocfl_path: &str) -> PathBuf`: Converts an OCFL path string into a platform-native `PathBuf`.
