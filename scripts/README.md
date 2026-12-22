# Repository Scripts

This directory contains utility scripts for maintaining the `gocfl-rust` codebase.

## License Header Management

- **`add-license-headers.ps1`**: Applies the standard Apache 2.0 license header with copyright notice `Copyright 2026 University Library Basel` to all Rust source files across all modules.
  ```powershell
  .\scripts\add-license-headers.ps1
  ```

- **`check-license-headers.ps1`**: Verifies that all Rust source files contain the required license and copyright header. Useful in CI/CD pipelines.
  ```powershell
  .\scripts\check-license-headers.ps1
  ```
