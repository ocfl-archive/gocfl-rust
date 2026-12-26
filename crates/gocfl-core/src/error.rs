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
use thiserror::Error;
use gocfl_utils::UtilError;

#[derive(Error, Debug)]
pub enum OcflError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Utility error: {0}")]
    Util(#[from] UtilError),

    #[error("Storage root already exists at {0}")]
    StorageRootAlreadyExists(String),

    #[error("Storage root not found at {0}")]
    StorageRootNotFound(String),

    #[error("Invalid Namaste declaration: {0}")]
    InvalidNamaste(String),

    #[error("Missing Namaste declaration at {0}")]
    MissingNamaste(String),

    #[error("Object not found with id '{0}' (expected at {1})")]
    ObjectNotFound(String, String),

    #[error("Object already exists at {0}")]
    ObjectAlreadyExists(String),

    #[error("Filesystem is read-only: {0}")]
    ReadOnly(String),

    #[error("File '{path}' not found in object '{id}' (version '{version}')")]
    FileNotFound {
        id: String,
        path: String,
        version: String,
    },

    #[error("Invalid inventory for object {id}: {reason}")]
    InvalidInventory { id: String, reason: String },

    #[error("Digest mismatch for {path}: expected {expected}, calculated {calculated}")]
    DigestMismatch {
        path: String,
        expected: String,
        calculated: String,
    },

    #[error("Sidecar digest mismatch: expected {expected}, calculated {calculated}")]
    SidecarDigestMismatch {
        expected: String,
        calculated: String,
    },

    #[error("Version {0} not found")]
    VersionNotFound(String),

    #[error("Invalid version sequence: {0}")]
    InvalidVersionSequence(String),

    #[error("Extension error: {0}")]
    ExtensionError(String),

    #[error("Extension '{0}' not found in registry")]
    ExtensionNotFound(String),

    #[error("Layout error: {0}")]
    LayoutError(String),

    #[error("Validation failed with {errors} errors and {warnings} warnings")]
    ValidationFailed { errors: usize, warnings: usize },

    #[error("General error: {0}")]
    General(String),
}

pub type Result<T> = std::result::Result<T, OcflError>;
