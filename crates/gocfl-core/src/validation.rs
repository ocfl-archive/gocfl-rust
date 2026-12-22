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
use std::fmt;
use serde::{Deserialize, Serialize};

/// A validation error or warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl ValidationIssue {
    pub fn new(code: impl Into<String>, message: impl Into<String>, path: Option<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            path,
        }
    }
}

impl fmt::Display for ValidationIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(ref p) = self.path {
            write!(f, "[{}] {} (at {})", self.code, self.message, p)
        } else {
            write!(f, "[{}] {}", self.code, self.message)
        }
    }
}

/// Aggregated report of an OCFL validation run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationReport {
    pub errors: Vec<ValidationIssue>,
    pub warnings: Vec<ValidationIssue>,
}

impl ValidationReport {
    pub fn new() -> Self {
        Self {
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn add_error(&mut self, code: impl Into<String>, message: impl Into<String>, path: Option<String>) {
        self.errors.push(ValidationIssue::new(code, message, path));
    }

    pub fn add_warning(&mut self, code: impl Into<String>, message: impl Into<String>, path: Option<String>) {
        self.warnings.push(ValidationIssue::new(code, message, path));
    }

    pub fn merge(&mut self, other: ValidationReport) {
        self.errors.extend(other.errors);
        self.warnings.extend(other.warnings);
    }

    pub fn to_string_pretty(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "Validation result: {} ({} errors, {} warnings)\n",
            if self.is_valid() { "VALID" } else { "INVALID" },
            self.errors.len(),
            self.warnings.len()
        ));
        if !self.errors.is_empty() {
            out.push_str("\nErrors:\n");
            for err in &self.errors {
                out.push_str(&format!("  - {}\n", err));
            }
        }
        if !self.warnings.is_empty() {
            out.push_str("\nWarnings:\n");
            for warn in &self.warnings {
                out.push_str(&format!("  - {}\n", warn));
            }
        }
        out
    }
}
