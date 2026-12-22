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
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const EXTENSION_0011_NAME: &str = "0011-direct-clean-path-layout";
pub const EXTENSION_0011_DESCRIPTION: &str =
    "Maps OCFL object identifiers to storage paths by replacing or removing dangerous characters from names";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectCleanPathLayout {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
    #[serde(rename = "maxPathnameLen")]
    pub max_pathname_len: usize,
    #[serde(rename = "maxPathSegmentLen")]
    pub max_path_segment_len: usize,
    #[serde(rename = "replacementString")]
    pub replacement_string: String,
    #[serde(rename = "whitespaceReplacementString")]
    pub whitespace_replacement_string: String,
    #[serde(rename = "utfEncode")]
    pub utf_encode: bool,
    #[serde(rename = "fallbackDigestAlgorithm")]
    pub fallback_digest_algorithm: String,
    #[serde(rename = "fallbackFolder")]
    pub fallback_folder: String,
    #[serde(rename = "numberOfFallbackTuples")]
    pub number_of_fallback_tuples: usize,
    #[serde(rename = "fallbackTupleSize")]
    pub fallback_tuple_size: usize,
}

impl Default for DirectCleanPathLayout {
    fn default() -> Self {
        Self {
            extension_name: EXTENSION_0011_NAME.to_string(),
            max_pathname_len: 32000,
            max_path_segment_len: 127,
            replacement_string: "".to_string(),
            whitespace_replacement_string: "".to_string(),
            utf_encode: false,
            fallback_digest_algorithm: "sha512".to_string(),
            fallback_folder: "fallback".to_string(),
            number_of_fallback_tuples: 0,
            fallback_tuple_size: 0,
        }
    }
}

impl DirectCleanPathLayout {
    pub fn new() -> Self {
        Self::default()
    }

    fn encode_utf_code(c: char) -> String {
        format!("=u{:04X}", c as u32)
    }

    fn sanitize_segment(&self, segment: &str) -> String {
        if self.utf_encode {
            let re_equal = Regex::new(r"=(u[a-zA-Z0-9]{4})").unwrap();
            let s = re_equal.replace_all(segment, "=u003D$1").to_string();

            let mut out = String::new();
            for c in s.chars() {
                if is_dangerous_char(c) || c.is_whitespace() {
                    out.push_str(&Self::encode_utf_code(c));
                } else {
                    out.push(c);
                }
            }
            if out.starts_with('~') || out.chars().all(|c| c == '.') {
                let first = out.chars().next().unwrap();
                let rest: String = out.chars().skip(1).collect();
                out = format!("{}{}", Self::encode_utf_code(first), rest);
            }
            out
        } else {
            let s = segment.to_string();
            // Replace whitespace
            let mut out = String::new();
            for c in s.chars() {
                if c.is_whitespace() {
                    out.push_str(&self.whitespace_replacement_string);
                } else if is_dangerous_char(c) {
                    out.push_str(&self.replacement_string);
                } else {
                    out.push(c);
                }
            }
            // Trim leading/trailing ~ and -
            let trimmed = out.trim_matches(|c: char| c == '-' || c == '~');
            let mut res = trimmed.to_string();
            if res.chars().all(|c| c == '.') {
                res = format!("{}{}", self.replacement_string, &res[1.min(res.len())..]);
            }
            res
        }
    }

    fn fallback(&self, fname: &str) -> Result<String> {
        let algo = DigestAlgorithm::from_str(&self.fallback_digest_algorithm)
            .map_err(|e| OcflError::LayoutError(format!("Invalid fallback digest algo: {}", e)))?;
        let digest = algo.digest_bytes(fname.as_bytes());

        let mut parts = Vec::new();
        parts.push(self.fallback_folder.clone());

        for i in 0..self.number_of_fallback_tuples {
            let idx = self.number_of_fallback_tuples - i - 1;
            let end = idx + self.fallback_tuple_size;
            if end <= digest.len() {
                parts.push(digest[idx..end].to_string());
            }
        }

        // Chunk digest
        let seg_len = self.max_path_segment_len.max(1);
        let mut cur = 0;
        while cur < digest.len() {
            let end = (cur + seg_len).min(digest.len());
            parts.push(digest[cur..end].to_string());
            cur = end;
        }

        let res = parts.join("/");
        if res.len() > self.max_pathname_len {
            return Err(OcflError::LayoutError(format!(
                "Fallback result length {} exceeds max {}",
                res.len(),
                self.max_pathname_len
            )));
        }
        Ok(res)
    }
}

fn is_dangerous_char(c: char) -> bool {
    let u = c as u32;
    (u <= 0x1F)
        || u == 0x7F
        || matches!(
            c,
            '*' | '?'
                | ':'
                | '['
                | ']'
                | '"'
                | '<'
                | '>'
                | '|'
                | '('
                | ')'
                | '{'
                | '}'
                | '&'
                | '\''
                | '!'
                | ';'
                | '#'
                | '@'
        )
}

impl Extension for DirectCleanPathLayout {
    fn name(&self) -> &str {
        EXTENSION_0011_NAME
    }

    fn description(&self) -> &str {
        EXTENSION_0011_DESCRIPTION
    }

    fn to_json(&self) -> Result<Value> {
        serde_json::to_value(self).map_err(Into::into)
    }
}

impl StorageLayoutExtension for DirectCleanPathLayout {
    fn build_storage_path(&self, object_id: &str) -> Result<String> {
        let segments: Vec<&str> = object_id.split('/').filter(|s| !s.is_empty()).collect();
        let mut cleaned_segments = Vec::new();

        for seg in segments {
            let cleaned = self.sanitize_segment(seg);
            if cleaned.len() > self.max_path_segment_len {
                return self.fallback(object_id);
            }
            if !cleaned.is_empty() {
                cleaned_segments.push(cleaned);
            }
        }

        let result = cleaned_segments.join("/");
        if result.is_empty() || result.len() > self.max_pathname_len {
            self.fallback(object_id)
        } else {
            Ok(result)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_direct_clean_basic() {
        let layout = DirectCleanPathLayout::new();
        assert_eq!(layout.build_storage_path("object-01").unwrap(), "object-01");
        assert_eq!(layout.build_storage_path("namespace:12345").unwrap(), "namespace12345");
    }

    #[test]
    fn test_direct_clean_utf_encode() {
        let mut layout = DirectCleanPathLayout::new();
        layout.utf_encode = true;
        let res = layout.build_storage_path("object:01").unwrap();
        assert!(res.contains("=u003A"));
    }
}
