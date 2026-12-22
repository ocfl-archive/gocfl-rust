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

pub const EXTENSION_0006_NAME: &str = "0006-flat-omit-prefix-storage-layout";
pub const EXTENSION_0006_DESCRIPTION: &str =
    "A flat storage layout that omits a prefix of the object identifier based on a delimiter";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlatOmitPrefixLayout {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
    pub delimiter: String,
}

impl Default for FlatOmitPrefixLayout {
    fn default() -> Self {
        Self {
            extension_name: EXTENSION_0006_NAME.to_string(),
            delimiter: ":".to_string(),
        }
    }
}

impl FlatOmitPrefixLayout {
    pub fn new(delimiter: impl Into<String>) -> Self {
        Self {
            extension_name: EXTENSION_0006_NAME.to_string(),
            delimiter: delimiter.into(),
        }
    }
}

impl Extension for FlatOmitPrefixLayout {
    fn name(&self) -> &str {
        EXTENSION_0006_NAME
    }

    fn description(&self) -> &str {
        EXTENSION_0006_DESCRIPTION
    }

    fn to_json(&self) -> Result<Value> {
        serde_json::to_value(self).map_err(Into::into)
    }
}

impl StorageLayoutExtension for FlatOmitPrefixLayout {
    fn build_storage_path(&self, object_id: &str) -> Result<String> {
        if self.delimiter.is_empty() {
            return Ok(object_id.to_string());
        }

        if let Some(pos) = object_id.rfind(&self.delimiter) {
            let omitted = &object_id[pos + self.delimiter.len()..];
            if omitted.is_empty() {
                return Err(OcflError::LayoutError(format!(
                    "Delimiter '{}' found at end of ID '{}'",
                    self.delimiter, object_id
                )));
            }
            Ok(omitted.to_string())
        } else {
            Ok(object_id.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example1() {
        let layout = FlatOmitPrefixLayout::new(":");
        assert_eq!(layout.build_storage_path("namespace:12887296").unwrap(), "12887296");
        assert_eq!(
            layout.build_storage_path("urn:uuid:6e8bc430-9c3a-11d9-9669-0800200c9a66").unwrap(),
            "6e8bc430-9c3a-11d9-9669-0800200c9a66"
        );
    }

    #[test]
    fn test_example2() {
        let layout = FlatOmitPrefixLayout::new("edu/");
        assert_eq!(layout.build_storage_path("https://institution.edu/3448793").unwrap(), "3448793");
        assert_eq!(layout.build_storage_path("https://institution.edu/abc/edu/f8.05v").unwrap(), "f8.05v");
    }

    #[test]
    fn test_example3() {
        let layout = FlatOmitPrefixLayout::new("info:");
        assert_eq!(layout.build_storage_path("info:fedora/object-01").unwrap(), "fedora/object-01");
        assert_eq!(
            layout.build_storage_path("https://example.org/info:/12345/x54xz321/s3/f8.05v").unwrap(),
            "/12345/x54xz321/s3/f8.05v"
        );
    }
}
