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

pub const EXTENSION_0012_NAME: &str = "0012-hash-and-no-prefix-id-n-tuple-storage-layout";
pub const EXTENSION_0012_DESCRIPTION: &str =
    "Hashed Truncated N-tuple Trees with Non-prefixed Object ID Encapsulating Directory for OCFL Storage Hierarchies";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HashAndNoPrefixIdNTupleLayout {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
    #[serde(rename = "digestAlgorithm")]
    pub digest_algorithm: String,
    #[serde(rename = "tupleSize")]
    pub tuple_size: usize,
    #[serde(rename = "numberOfTuples")]
    pub number_of_tuples: usize,
    pub delimiters: Vec<String>,
}

impl Default for HashAndNoPrefixIdNTupleLayout {
    fn default() -> Self {
        Self {
            extension_name: EXTENSION_0012_NAME.to_string(),
            digest_algorithm: "sha256".to_string(),
            tuple_size: 3,
            number_of_tuples: 3,
            delimiters: Vec::new(),
        }
    }
}

impl HashAndNoPrefixIdNTupleLayout {
    pub fn new(
        digest_algorithm: impl Into<String>,
        tuple_size: usize,
        number_of_tuples: usize,
        delimiters: Vec<String>,
    ) -> Self {
        let (ts, nt) = if tuple_size == 0 || number_of_tuples == 0 {
            (0, 0)
        } else {
            (tuple_size.min(32), number_of_tuples.min(32))
        };
        Self {
            extension_name: EXTENSION_0012_NAME.to_string(),
            digest_algorithm: digest_algorithm.into(),
            tuple_size: ts,
            number_of_tuples: nt,
            delimiters,
        }
    }
}

impl Extension for HashAndNoPrefixIdNTupleLayout {
    fn name(&self) -> &str {
        EXTENSION_0012_NAME
    }

    fn description(&self) -> &str {
        EXTENSION_0012_DESCRIPTION
    }

    fn to_json(&self) -> Result<Value> {
        serde_json::to_value(self).map_err(Into::into)
    }
}

fn remove_prefixes(object_id: &str, delimiters: &[String]) -> String {
    let mut rightmost_idx = -1isize;
    if object_id.len() > 1 {
        let search_slice = &object_id[0..object_id.len() - 1];
        for delimiter in delimiters {
            if !delimiter.is_empty() {
                if let Some(idx) = search_slice.rfind(delimiter) {
                    let end_pos = (idx + delimiter.len()) as isize;
                    if end_pos > rightmost_idx {
                        rightmost_idx = end_pos;
                    }
                }
            }
        }
    }

    if rightmost_idx >= 0 {
        object_id[rightmost_idx as usize..].to_string()
    } else {
        object_id.to_string()
    }
}

fn escape_id_0012(s: &str) -> String {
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

impl StorageLayoutExtension for HashAndNoPrefixIdNTupleLayout {
    fn build_storage_path(&self, object_id: &str) -> Result<String> {
        let no_prefix_id = remove_prefixes(object_id, &self.delimiters);
        let path = escape_id_0012(&no_prefix_id);

        let algo = DigestAlgorithm::from_str(&self.digest_algorithm)
            .map_err(|e| OcflError::LayoutError(format!("Invalid digest algo in 0012: {}", e)))?;
        let digest = algo.digest_bytes(no_prefix_id.as_bytes());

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
    fn test_0012_examples() {
        let layout1 = HashAndNoPrefixIdNTupleLayout::new("sha256", 3, 3, vec![]);
        assert_eq!(layout1.build_storage_path("object-01").unwrap(), "3c0/ff4/240/object-01");
        assert_eq!(layout1.build_storage_path("..hor/rib:le-$id").unwrap(), "487/326/d8c/%2e%2ehor%2frib%3ale-%24id");

        let layout2 = HashAndNoPrefixIdNTupleLayout::new("md5", 2, 15, vec!["/".to_string()]);
        assert_eq!(layout2.build_storage_path("..hor/rib:le-$id").unwrap(), "5d/6e/4e/8c/b5/cd/0c/7a/8f/bf/65/c1/29/51/27/rib%3ale-%24id");

        let layout3 = HashAndNoPrefixIdNTupleLayout::new("sha256", 3, 3, vec!["-".to_string()]);
        assert_eq!(layout3.build_storage_path("object-01").unwrap(), "938/db8/c9f/01");
    }
}
