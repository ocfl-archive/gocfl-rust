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

pub const EXTENSION_0004_NAME: &str = "0004-hashed-n-tuple-storage-layout";
pub const EXTENSION_0004_DESCRIPTION: &str =
    "Hashed Truncated N-tuple Trees with Digest Encapsulating Directory for OCFL Storage Hierarchies";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HashedNTupleLayout {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
    #[serde(rename = "digestAlgorithm")]
    pub digest_algorithm: String,
    #[serde(rename = "tupleSize")]
    pub tuple_size: usize,
    #[serde(rename = "numberOfTuples")]
    pub number_of_tuples: usize,
    #[serde(rename = "shortObjectRoot")]
    pub short_object_root: bool,
}

impl Default for HashedNTupleLayout {
    fn default() -> Self {
        Self {
            extension_name: EXTENSION_0004_NAME.to_string(),
            digest_algorithm: "sha256".to_string(),
            tuple_size: 3,
            number_of_tuples: 3,
            short_object_root: false,
        }
    }
}

impl HashedNTupleLayout {
    pub fn new(
        digest_algorithm: impl Into<String>,
        tuple_size: usize,
        number_of_tuples: usize,
        short_object_root: bool,
    ) -> Self {
        let (ts, nt) = if tuple_size == 0 || number_of_tuples == 0 {
            (0, 0)
        } else {
            (tuple_size.min(32), number_of_tuples.min(32))
        };
        Self {
            extension_name: EXTENSION_0004_NAME.to_string(),
            digest_algorithm: digest_algorithm.into(),
            tuple_size: ts,
            number_of_tuples: nt,
            short_object_root,
        }
    }
}

impl Extension for HashedNTupleLayout {
    fn name(&self) -> &str {
        EXTENSION_0004_NAME
    }

    fn description(&self) -> &str {
        EXTENSION_0004_DESCRIPTION
    }

    fn to_json(&self) -> Result<Value> {
        serde_json::to_value(self).map_err(Into::into)
    }
}

impl StorageLayoutExtension for HashedNTupleLayout {
    fn build_storage_path(&self, object_id: &str) -> Result<String> {
        let algo = DigestAlgorithm::from_str(&self.digest_algorithm)
            .map_err(|e| OcflError::LayoutError(format!("Invalid digest algorithm in 0004: {}", e)))?;

        let digest = algo.digest_bytes(object_id.as_bytes());

        let total_prefix_len = self.tuple_size * self.number_of_tuples;
        if digest.len() < total_prefix_len {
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

        let object_root = if self.short_object_root {
            &digest[total_prefix_len..]
        } else {
            &digest[..]
        };

        if parts.is_empty() {
            Ok(object_root.to_string())
        } else {
            Ok(format!("{}/{}", parts.join("/"), object_root))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example1_default() {
        let layout = HashedNTupleLayout::new("sha256", 3, 3, false);
        assert_eq!(
            layout.build_storage_path("object-01").unwrap(),
            "3c0/ff4/240/3c0ff4240c1e116dba14c7627f2319b58aa3d77606d0d90dfc6161608ac987d4"
        );
        assert_eq!(
            layout.build_storage_path("..hor/rib:le-$id").unwrap(),
            "487/326/d8c/487326d8c2a3c0b885e23da1469b4d6671fd4e76978924b4443e9e3c316cda6d"
        );
    }

    #[test]
    fn test_example2_md5_short() {
        let layout = HashedNTupleLayout::new("md5", 2, 15, true);
        assert_eq!(
            layout.build_storage_path("object-01").unwrap(),
            "ff/75/53/44/92/48/5e/ab/b3/9f/86/35/67/28/88/4e"
        );
        assert_eq!(
            layout.build_storage_path("..hor/rib:le-$id").unwrap(),
            "08/31/97/66/fb/6c/29/35/dd/17/5b/94/26/77/17/e0"
        );
    }

    #[test]
    fn test_example3_edge_case_0_0() {
        let layout = HashedNTupleLayout::new("sha256", 0, 0, false);
        assert_eq!(
            layout.build_storage_path("object-01").unwrap(),
            "3c0ff4240c1e116dba14c7627f2319b58aa3d77606d0d90dfc6161608ac987d4"
        );
    }
}
