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
use gocfl_core::error::{OcflError, Result};
use gocfl_core::extension::{Extension, StorageLayoutExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const EXTENSION_0010_NAME: &str = "0010-differential-n-tuple-omit-prefix-storage-layout";
pub const EXTENSION_0010_DESCRIPTION: &str =
    "pairtree-inspired root directory structure intended to support identifiers with differential tuple sizes";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DifferentialNTupleOmitPrefixLayout {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
    pub delimiter: String,
    #[serde(rename = "tupleSegmentSizes")]
    pub tuple_segment_sizes: Vec<usize>,
    #[serde(rename = "fullIdentifierAsObjectRoot")]
    pub full_identifier_as_object_root: bool,
}

impl Default for DifferentialNTupleOmitPrefixLayout {
    fn default() -> Self {
        Self {
            extension_name: EXTENSION_0010_NAME.to_string(),
            delimiter: ":".to_string(),
            tuple_segment_sizes: vec![2, 3, 2, 4],
            full_identifier_as_object_root: false,
        }
    }
}

impl DifferentialNTupleOmitPrefixLayout {
    pub fn new(
        delimiter: impl Into<String>,
        tuple_segment_sizes: Vec<usize>,
        full_identifier_as_object_root: bool,
    ) -> Self {
        Self {
            extension_name: EXTENSION_0010_NAME.to_string(),
            delimiter: delimiter.into(),
            tuple_segment_sizes,
            full_identifier_as_object_root,
        }
    }
}

impl Extension for DifferentialNTupleOmitPrefixLayout {
    fn name(&self) -> &str {
        EXTENSION_0010_NAME
    }

    fn description(&self) -> &str {
        EXTENSION_0010_DESCRIPTION
    }

    fn to_json(&self) -> Result<Value> {
        serde_json::to_value(self).map_err(Into::into)
    }
}

impl StorageLayoutExtension for DifferentialNTupleOmitPrefixLayout {
    fn build_storage_path(&self, object_id: &str) -> Result<String> {
        let mut prefix_omitted = object_id;
        if !self.delimiter.is_empty() {
            if let Some(pos) = object_id.rfind(&self.delimiter) {
                if pos + self.delimiter.len() == object_id.len() {
                    return Err(OcflError::LayoutError(format!(
                        "Delimiter '{}' found at end of ID '{}'",
                        self.delimiter, object_id
                    )));
                }
                prefix_omitted = &object_id[pos + self.delimiter.len()..];
            }
        }

        let total_size: usize = self.tuple_segment_sizes.iter().sum();
        if prefix_omitted.len() != total_size {
            return Err(OcflError::LayoutError(format!(
                "Length of prefix-omitted ID '{}' ({}) does not equal sum of tupleSegmentSizes ({})",
                prefix_omitted,
                prefix_omitted.len(),
                total_size
            )));
        }

        for b in prefix_omitted.as_bytes() {
            if *b < 0x20 || *b > 0x7E {
                return Err(OcflError::LayoutError(format!(
                    "ID '{}' contains non-ASCII or control character 0x{:02x}",
                    prefix_omitted, b
                )));
            }
        }

        let mut path_components = Vec::new();
        let mut current_pos = 0;
        for &size in &self.tuple_segment_sizes {
            path_components.push(&prefix_omitted[current_pos..current_pos + size]);
            current_pos += size;
        }

        if self.full_identifier_as_object_root {
            path_components.push(prefix_omitted);
        }

        Ok(path_components.join("/"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_differential_layout() {
        let layout = DifferentialNTupleOmitPrefixLayout::new(":", vec![2, 3, 2, 4], false);
        assert_eq!(layout.build_storage_path("namespace:12887296234").unwrap(), "12/887/29/6234");
    }

    #[test]
    fn test_full_identifier_as_object_root() {
        let layout = DifferentialNTupleOmitPrefixLayout::new(":", vec![2, 3, 2, 4], true);
        assert_eq!(
            layout.build_storage_path("namespace:12887296234").unwrap(),
            "12/887/29/6234/12887296234"
        );
    }
}
