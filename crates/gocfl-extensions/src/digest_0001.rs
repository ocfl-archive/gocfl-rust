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
use gocfl_core::extension::Extension;
use gocfl_core::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const EXTENSION_0001_NAME: &str = "0001-digest-algorithms";
pub const EXTENSION_0001_DESCRIPTION: &str =
    "Fixity digests for OCFL objects using md5, sha1, sha256, sha512, and blake2b-512";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Digest0001Extension {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
}

impl Default for Digest0001Extension {
    fn default() -> Self {
        Self {
            extension_name: EXTENSION_0001_NAME.to_string(),
        }
    }
}

impl Digest0001Extension {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Extension for Digest0001Extension {
    fn name(&self) -> &str {
        EXTENSION_0001_NAME
    }

    fn description(&self) -> &str {
        EXTENSION_0001_DESCRIPTION
    }

    fn to_json(&self) -> Result<Value> {
        serde_json::to_value(self).map_err(Into::into)
    }
}
