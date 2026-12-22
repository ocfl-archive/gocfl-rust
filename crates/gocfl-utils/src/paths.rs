/*
 * Copyright 2026 University Library Basel
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */
use std::path::{Path, PathBuf};
use crate::error::{Result, UtilError};

/// Converts any system path or string into an OCFL normalized relative path with forward slashes.
/// Removes leading/trailing slashes and handles backslashes.
pub fn normalize_ocfl_path(p: &str) -> String {
    let replaced = p.replace('\\', "/");
    let trimmed = replaced.trim_matches('/');
    
    // Collapse duplicate slashes
    let mut parts = Vec::new();
    for part in trimmed.split('/') {
        if !part.is_empty() && part != "." {
            parts.push(part);
        }
    }
    parts.join("/")
}

/// Validates that an OCFL path does not contain illegal segments (like '..' or empty parts).
pub fn validate_ocfl_path(p: &str) -> Result<()> {
    if p.starts_with('/') || p.ends_with('/') {
        return Err(UtilError::PathError(format!(
            "OCFL path '{}' must not start or end with a slash",
            p
        )));
    }
    for segment in p.split('/') {
        if segment.is_empty() {
            return Err(UtilError::PathError(format!(
                "OCFL path '{}' contains empty segment",
                p
            )));
        }
        if segment == "." || segment == ".." {
            return Err(UtilError::PathError(format!(
                "OCFL path '{}' contains illegal segment '{}'",
                p, segment
            )));
        }
    }
    Ok(())
}

/// Converts a local filesystem relative path to an OCFL path format (forward slashes).
pub fn path_to_ocfl_string<P: AsRef<Path>>(path: P) -> String {
    let p = path.as_ref();
    let components: Vec<&str> = p
        .iter()
        .filter_map(|c| c.to_str())
        .filter(|s| *s != ".")
        .collect();
    components.join("/")
}

/// Converts an OCFL path format to a PathBuf on the current platform.
pub fn ocfl_string_to_path(ocfl_path: &str) -> PathBuf {
    let mut buf = PathBuf::new();
    for part in ocfl_path.split('/') {
        if !part.is_empty() {
            buf.push(part);
        }
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_ocfl_path() {
        assert_eq!(normalize_ocfl_path("a/b/c"), "a/b/c");
        assert_eq!(normalize_ocfl_path("/a/b/c/"), "a/b/c");
        assert_eq!(normalize_ocfl_path("a\\b\\c"), "a/b/c");
        assert_eq!(normalize_ocfl_path("a//b///c"), "a/b/c");
        assert_eq!(normalize_ocfl_path("./a/b/c"), "a/b/c");
    }

    #[test]
    fn test_validate_ocfl_path() {
        assert!(validate_ocfl_path("a/b/c").is_ok());
        assert!(validate_ocfl_path("/a/b/c").is_err());
        assert!(validate_ocfl_path("a/b/c/").is_err());
        assert!(validate_ocfl_path("a/../b").is_err());
        assert!(validate_ocfl_path("a/./b").is_err());
        assert!(validate_ocfl_path("a//b").is_err());
    }
}
