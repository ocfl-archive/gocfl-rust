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

pub const EXTENSION_0007_NAME: &str = "0007-n-tuple-omit-prefix-storage-layout";
pub const EXTENSION_0007_DESCRIPTION: &str =
    "pairtree-like root directory structure derived from prefix-omitted object identifiers";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NTupleOmitPrefixLayout {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
    pub delimiter: String,
    #[serde(rename = "tupleSize")]
    pub tuple_size: usize,
    #[serde(rename = "numberOfTuples")]
    pub number_of_tuples: usize,
    #[serde(rename = "zeroPadding")]
    pub zero_padding: String,
    #[serde(rename = "reverseObjectRoot")]
    pub reverse_object_root: bool,
}

impl Default for NTupleOmitPrefixLayout {
    fn default() -> Self {
        Self {
            extension_name: EXTENSION_0007_NAME.to_string(),
            delimiter: ":".to_string(),
            tuple_size: 3,
            number_of_tuples: 3,
            zero_padding: "left".to_string(),
            reverse_object_root: false,
        }
    }
}

impl NTupleOmitPrefixLayout {
    pub fn new(
        delimiter: impl Into<String>,
        tuple_size: usize,
        number_of_tuples: usize,
        zero_padding: impl Into<String>,
        reverse_object_root: bool,
    ) -> Self {
        Self {
            extension_name: EXTENSION_0007_NAME.to_string(),
            delimiter: delimiter.into(),
            tuple_size,
            number_of_tuples,
            zero_padding: zero_padding.into(),
            reverse_object_root,
        }
    }
}

impl Extension for NTupleOmitPrefixLayout {
    fn name(&self) -> &str {
        EXTENSION_0007_NAME
    }

    fn description(&self) -> &str {
        EXTENSION_0007_DESCRIPTION
    }

    fn to_json(&self) -> Result<Value> {
        serde_json::to_value(self).map_err(Into::into)
    }
}

impl StorageLayoutExtension for NTupleOmitPrefixLayout {
    fn build_storage_path(&self, object_id: &str) -> Result<String> {
        let mut id = object_id;
        if !self.delimiter.is_empty() {
            if let Some(pos) = object_id.rfind(&self.delimiter) {
                id = &object_id[pos + self.delimiter.len()..];
            }
        }

        let target_len = self.tuple_size * self.number_of_tuples;
        let id_len = id.chars().count();

        let mut base = String::new();
        if self.zero_padding == "right" {
            base.push_str(id);
            if id_len < target_len {
                for _ in 0..(target_len - id_len) {
                    base.push('0');
                }
            }
        } else if self.zero_padding == "left" {
            if id_len < target_len {
                for _ in 0..(target_len - id_len) {
                    base.push('0');
                }
            }
            base.push_str(id);
        } else {
            base.push_str(id);
        }

        if self.reverse_object_root {
            base = base.chars().rev().collect();
        }

        if self.tuple_size == 0 {
            return Err(OcflError::LayoutError(
                "tupleSize must be greater than 0".to_string(),
            ));
        }

        let chars: Vec<char> = base.chars().collect();
        let mut parts = Vec::new();
        for i in 0..self.number_of_tuples {
            let start = i * self.tuple_size;
            let end = (i + 1) * self.tuple_size;
            if end > chars.len() {
                return Err(OcflError::LayoutError(format!(
                    "Base string '{}' too short for tuple {}",
                    base, i
                )));
            }
            let tuple: String = chars[start..end].iter().collect();
            parts.push(tuple);
        }

        parts.push(id.to_string());
        Ok(parts.join("/"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example1() {
        let layout = NTupleOmitPrefixLayout::new(":", 4, 2, "left", true);
        assert_eq!(layout.build_storage_path("namespace:12887296").unwrap(), "6927/8821/12887296");
        assert_eq!(
            layout.build_storage_path("urn:uuid:6e8bc430-9c3a-11d9-9669-0800200c9a66").unwrap(),
            "66a9/c002/6e8bc430-9c3a-11d9-9669-0800200c9a66"
        );
        assert_eq!(layout.build_storage_path("abc123").unwrap(), "321c/ba00/abc123");
    }

    #[test]
    fn test_example2() {
        let layout = NTupleOmitPrefixLayout::new("edu/", 3, 3, "right", false);
        assert_eq!(
            layout.build_storage_path("https://institution.edu/3448793").unwrap(),
            "344/879/300/3448793"
        );
        assert_eq!(
            layout.build_storage_path("https://institution.edu/abc/edu/f8.05v").unwrap(),
            "f8./05v/000/f8.05v"
        );
    }

    #[test]
    fn test_no_delimiter() {
        let layout = NTupleOmitPrefixLayout::new(":", 3, 3, "left", false);
        assert_eq!(layout.build_storage_path("object-01").unwrap(), "obj/ect/-01/object-01");
    }
}
