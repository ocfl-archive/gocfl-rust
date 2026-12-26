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
use std::io::{self, Read};
use std::path::PathBuf;
use std::sync::Arc;

use filesystem_core::{FileInfo, ReadOnlyFileSystem, WritableFileSystem};

struct WritableAsReadOnly(Arc<dyn WritableFileSystem>);

impl ReadOnlyFileSystem for WritableAsReadOnly {
    fn open(&self, path: &str) -> io::Result<Box<dyn Read + Send>> {
        self.0.open(path)
    }

    fn read_dir(&self, path: &str) -> io::Result<Vec<FileInfo>> {
        self.0.read_dir(path)
    }

    fn stat(&self, path: &str) -> io::Result<FileInfo> {
        self.0.stat(path)
    }

    fn sub(&self, path: &str) -> io::Result<Box<dyn ReadOnlyFileSystem>> {
        self.0.sub(path)
    }

    fn read_file(&self, path: &str) -> io::Result<Vec<u8>> {
        self.0.read_file(path)
    }

    fn is_empty(&self, path: &str) -> io::Result<bool> {
        self.0.is_empty(path)
    }

    fn as_writable(&self) -> Option<&dyn WritableFileSystem> {
        Some(self.0.as_ref())
    }

    fn local_full_path(&self, path: &str) -> Option<io::Result<PathBuf>> {
        self.0.local_full_path(path)
    }

    fn close(&self) -> io::Result<()> {
        self.0.close()
    }
}

/// Converts an `Arc<dyn WritableFileSystem>` into an `Arc<dyn ReadOnlyFileSystem>`.
pub(crate) fn as_read_fs(fs: Arc<dyn WritableFileSystem>) -> Arc<dyn ReadOnlyFileSystem> {
    Arc::new(WritableAsReadOnly(fs))
}

/// Joins two `/`-separated relative filesystem paths, handling empty segments.
pub(crate) fn join_path(base: &str, rel: &str) -> String {
    let base = base.trim_matches('/');
    let rel = rel.trim_matches('/');
    if base.is_empty() {
        rel.to_string()
    } else if rel.is_empty() {
        base.to_string()
    } else {
        format!("{base}/{rel}")
    }
}

/// Normalizes a relative filesystem path to use `/` separators without leading/trailing slashes.
pub(crate) fn normalize_rel_path(path: &str) -> String {
    path.replace('\\', "/").trim_matches('/').to_string()
}

/// Returns the parent directory of a `/`-separated relative path, or `""` for top-level entries.
pub(crate) fn parent_of(path: &str) -> &str {
    let trimmed = path.trim_matches('/');
    match trimmed.rfind('/') {
        Some(idx) => &trimmed[..idx],
        None => "",
    }
}

/// Returns `true` if `path` exists in `fs`.
pub(crate) fn exists(fs: &dyn ReadOnlyFileSystem, path: &str) -> bool {
    fs.stat(path).is_ok()
}

/// Reads a file from `fs` and decodes it as UTF-8.
pub(crate) fn read_to_string(fs: &dyn ReadOnlyFileSystem, path: &str) -> io::Result<String> {
    let bytes = fs.read_file(path)?;
    String::from_utf8(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Writes a UTF-8 string to `path` in `fs`, creating parent directories as needed.
pub(crate) fn write_str(fs: &dyn WritableFileSystem, path: &str, content: &str) -> io::Result<()> {
    fs.write_file(path, content.as_bytes()).map(|_| ())
}

/// Recursively collects all file paths under `root` relative to the filesystem root.
pub(crate) fn walk_files(fs: &dyn ReadOnlyFileSystem, root: &str) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    walk_files_inner(fs, root, &mut files)?;
    Ok(files)
}

fn walk_files_inner(
    fs: &dyn ReadOnlyFileSystem,
    dir: &str,
    out: &mut Vec<String>,
) -> io::Result<()> {
    for entry in fs.read_dir(dir)? {
        let entry_path = join_path(dir, &entry.name);
        if entry.is_dir() {
            walk_files_inner(fs, &entry_path, out)?;
        } else {
            out.push(entry_path);
        }
    }
    Ok(())
}

/// Recursively removes a file or directory tree from `fs`.
pub(crate) fn remove_dir_all(fs: &dyn WritableFileSystem, path: &str) -> io::Result<()> {
    let info = fs.stat(path)?;
    if info.is_dir() {
        for entry in fs.read_dir(path)? {
            let child = join_path(path, &entry.name);
            if entry.is_dir() {
                remove_dir_all(fs, &child)?;
            } else {
                fs.remove(&child)?;
            }
        }
        if !path.trim_matches('/').is_empty() {
            fs.remove(path)?;
        }
    } else {
        fs.remove(path)?;
    }
    Ok(())
}
