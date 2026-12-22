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
use gocfl_core::extension::{Extension, StorageLayoutExtension};
use gocfl_core::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const EXTENSION_0002_NAME: &str = "0002-flat-direct-storage-layout";
pub const EXTENSION_0002_DESCRIPTION: &str =
    "A flat storage layout that maps an object's identifier directly to a directory name in the OCFL storage root";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlatDirectLayout {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
}

impl Default for FlatDirectLayout {
    fn default() -> Self {
        Self {
            extension_name: EXTENSION_0002_NAME.to_string(),
        }
    }
}

impl FlatDirectLayout {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Extension for FlatDirectLayout {
    fn name(&self) -> &str {
        EXTENSION_0002_NAME
    }

    fn description(&self) -> &str {
        EXTENSION_0002_DESCRIPTION
    }

    fn to_json(&self) -> Result<Value> {
        serde_json::to_value(self).map_err(Into::into)
    }
}

impl StorageLayoutExtension for FlatDirectLayout {
    fn build_storage_path(&self, object_id: &str) -> Result<String> {
        Ok(object_id.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flat_direct_layout() {
        let layout = FlatDirectLayout::new();
        assert_eq!(layout.build_storage_path("object-01").unwrap(), "object-01");
        assert_eq!(layout.build_storage_path("..hor_rib:lé-$id").unwrap(), "..hor_rib:lé-$id");
        assert_eq!(layout.build_storage_path("info:fedora/object-01").unwrap(), "info:fedora/object-01");
    }
}
