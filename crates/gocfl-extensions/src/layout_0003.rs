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
use std::str::FromStr;

use gocfl_core::error::{OcflError, Result};
use gocfl_core::extension::{Extension, StorageLayoutExtension};
use gocfl_utils::DigestAlgorithm;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const EXTENSION_0003_NAME: &str = "0003-hash-and-id-n-tuple-storage-layout";
pub const EXTENSION_0003_DESCRIPTION: &str =
    "Hashed Truncated N-tuple Trees with Object ID Encapsulating Directory for OCFL Storage Hierarchies";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HashAndIdNTupleLayout {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
    #[serde(rename = "digestAlgorithm")]
    pub digest_algorithm: String,
    #[serde(rename = "tupleSize")]
    pub tuple_size: usize,
    #[serde(rename = "numberOfTuples")]
    pub number_of_tuples: usize,
}

impl Default for HashAndIdNTupleLayout {
    fn default() -> Self {
        Self {
            extension_name: EXTENSION_0003_NAME.to_string(),
            digest_algorithm: "sha256".to_string(),
            tuple_size: 3,
            number_of_tuples: 3,
        }
    }
}

impl HashAndIdNTupleLayout {
    pub fn new(digest_algorithm: impl Into<String>, tuple_size: usize, number_of_tuples: usize) -> Self {
        let (ts, nt) = if tuple_size == 0 || number_of_tuples == 0 {
            (0, 0)
        } else {
            (tuple_size.min(32), number_of_tuples.min(32))
        };
        Self {
            extension_name: EXTENSION_0003_NAME.to_string(),
            digest_algorithm: digest_algorithm.into(),
            tuple_size: ts,
            number_of_tuples: nt,
        }
    }
}

impl Extension for HashAndIdNTupleLayout {
    fn name(&self) -> &str {
        EXTENSION_0003_NAME
    }

    fn description(&self) -> &str {
        EXTENSION_0003_DESCRIPTION
    }

    fn to_json(&self) -> Result<Value> {
        serde_json::to_value(self).map_err(Into::into)
    }
}

fn escape_id(s: &str) -> String {
    let mut result = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_' {
            result.push(*b as char);
        } else {
            result.push_str(&format!("%{:02x}", b));
        }
    }
    result
}

impl StorageLayoutExtension for HashAndIdNTupleLayout {
    fn build_storage_path(&self, object_id: &str) -> Result<String> {
        let path = escape_id(object_id);
        let algo = DigestAlgorithm::from_str(&self.digest_algorithm)
            .map_err(|e| OcflError::LayoutError(format!("Invalid digest algorithm in 0003: {}", e)))?;

        let digest = algo.digest_bytes(object_id.as_bytes());

        if digest.len() < self.tuple_size * self.number_of_tuples {
            return Err(OcflError::LayoutError(format!(
                "Digest {} too short for {} tuples of size {}",
                self.digest_algorithm, self.number_of_tuples, self.tuple_size
            )));
        }

        let mut parts = Vec::new();
        for i in 0..self.number_of_tuples {
            let start = i * self.tuple_size;
            let end = start + self.tuple_size;
            parts.push(&digest[start..end]);
        }

        let mut path_string = path;
        if path_string.chars().count() > 100 {
            let truncated: String = path_string.chars().take(100).collect();
            path_string = format!("{}-{}", truncated, digest);
        }

        if parts.is_empty() {
            Ok(path_string)
        } else {
            Ok(format!("{}/{}", parts.join("/"), path_string))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example1_default() {
        let layout = HashAndIdNTupleLayout::new("sha256", 3, 3);
        assert_eq!(layout.build_storage_path("object-01").unwrap(), "3c0/ff4/240/object-01");
        assert_eq!(layout.build_storage_path("..hor/rib:le-$id").unwrap(), "487/326/d8c/%2e%2ehor%2frib%3ale-%24id");
    }

    #[test]
    fn test_example2_md5() {
        let layout = HashAndIdNTupleLayout::new("md5", 2, 15);
        assert_eq!(layout.build_storage_path("object-01").unwrap(), "ff/75/53/44/92/48/5e/ab/b3/9f/86/35/67/28/88/object-01");
        assert_eq!(layout.build_storage_path("..hor/rib:le-$id").unwrap(), "08/31/97/66/fb/6c/29/35/dd/17/5b/94/26/77/17/%2e%2ehor%2frib%3ale-%24id");
    }

    #[test]
    fn test_example3_edge_case_0_0() {
        let layout = HashAndIdNTupleLayout::new("sha256", 0, 0);
        assert_eq!(layout.build_storage_path("object-01").unwrap(), "object-01");
        assert_eq!(layout.build_storage_path("..hor/rib:le-$id").unwrap(), "%2e%2ehor%2frib%3ale-%24id");
    }

    #[test]
    fn test_long_id() {
        let layout = HashAndIdNTupleLayout::new("sha256", 3, 3);
        let long_id = "abcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghija";
        let expected = "5cc/73e/648/abcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij-5cc73e648fbcff136510e330871180922ddacf193b68fdeff855683a01464220";
        assert_eq!(layout.build_storage_path(long_id).unwrap(), expected);
    }
}
