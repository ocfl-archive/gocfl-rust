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

//! Validation engine and standard validation code registry for OCFL Storage Roots and Objects.
//!
//! Provides full support for all OCFL v1.0 and v1.1 validation error codes (E000–E112)
//! and warning codes (W000–W016), specification descriptions, reference links,
//! and version mapping tables according to the official OCFL specification.

use crate::spec::OcflVersion;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

/// Standard OCFL Validation Error and Warning Codes.
///
/// Covers all official validation codes from the Oxford Common File Layout specification
/// for OCFL v1.0 and v1.1, as well as custom codes for extensibility.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    // Standard Errors
    E000, E001, E002, E003, E004, E005, E006, E007, E008, E009,
    E010, E011, E012, E013, E014, E015, E016, E017, E018, E019,
    E020, E021, E022, E023, E024, E025, E026, E027, E028, E029,
    E030, E031, E032, E033, E034, E035, E036, E037, E038, E039,
    E040, E041, E042, E043, E044, E045, E046, E047, E048, E049,
    E050, E051, E052, E053, E054, E055, E056, E057, E058, E059,
    E060, E061, E062, E063, E064, E066, E067, E068, E069, E070,
    E071, E072, E073, E074, E075, E076, E077, E078, E079, E080,
    E081, E082, E083, E084, E085, E086, E087, E088, E089, E090,
    E091, E092, E093, E094, E095, E096, E097, E098, E099, E100,
    E101, E102, E103, E104, E105, E106, E107, E108, E110, E111,
    E112,

    // Standard Warnings
    W000, W001, W002, W003, W004, W005, W007, W008, W009, W010,
    W011, W012, W013, W014, W015, W016,

    // Custom or unknown code
    Custom(String),
}

impl ErrorCode {
    /// Returns the string representation of this error code (e.g. `"E001"`, `"W001"`).
    pub fn as_str(&self) -> &str {
        match self {
            ErrorCode::E000 => "E000",
            ErrorCode::E001 => "E001",
            ErrorCode::E002 => "E002",
            ErrorCode::E003 => "E003",
            ErrorCode::E004 => "E004",
            ErrorCode::E005 => "E005",
            ErrorCode::E006 => "E006",
            ErrorCode::E007 => "E007",
            ErrorCode::E008 => "E008",
            ErrorCode::E009 => "E009",
            ErrorCode::E010 => "E010",
            ErrorCode::E011 => "E011",
            ErrorCode::E012 => "E012",
            ErrorCode::E013 => "E013",
            ErrorCode::E014 => "E014",
            ErrorCode::E015 => "E015",
            ErrorCode::E016 => "E016",
            ErrorCode::E017 => "E017",
            ErrorCode::E018 => "E018",
            ErrorCode::E019 => "E019",
            ErrorCode::E020 => "E020",
            ErrorCode::E021 => "E021",
            ErrorCode::E022 => "E022",
            ErrorCode::E023 => "E023",
            ErrorCode::E024 => "E024",
            ErrorCode::E025 => "E025",
            ErrorCode::E026 => "E026",
            ErrorCode::E027 => "E027",
            ErrorCode::E028 => "E028",
            ErrorCode::E029 => "E029",
            ErrorCode::E030 => "E030",
            ErrorCode::E031 => "E031",
            ErrorCode::E032 => "E032",
            ErrorCode::E033 => "E033",
            ErrorCode::E034 => "E034",
            ErrorCode::E035 => "E035",
            ErrorCode::E036 => "E036",
            ErrorCode::E037 => "E037",
            ErrorCode::E038 => "E038",
            ErrorCode::E039 => "E039",
            ErrorCode::E040 => "E040",
            ErrorCode::E041 => "E041",
            ErrorCode::E042 => "E042",
            ErrorCode::E043 => "E043",
            ErrorCode::E044 => "E044",
            ErrorCode::E045 => "E045",
            ErrorCode::E046 => "E046",
            ErrorCode::E047 => "E047",
            ErrorCode::E048 => "E048",
            ErrorCode::E049 => "E049",
            ErrorCode::E050 => "E050",
            ErrorCode::E051 => "E051",
            ErrorCode::E052 => "E052",
            ErrorCode::E053 => "E053",
            ErrorCode::E054 => "E054",
            ErrorCode::E055 => "E055",
            ErrorCode::E056 => "E056",
            ErrorCode::E057 => "E057",
            ErrorCode::E058 => "E058",
            ErrorCode::E059 => "E059",
            ErrorCode::E060 => "E060",
            ErrorCode::E061 => "E061",
            ErrorCode::E062 => "E062",
            ErrorCode::E063 => "E063",
            ErrorCode::E064 => "E064",
            ErrorCode::E066 => "E066",
            ErrorCode::E067 => "E067",
            ErrorCode::E068 => "E068",
            ErrorCode::E069 => "E069",
            ErrorCode::E070 => "E070",
            ErrorCode::E071 => "E071",
            ErrorCode::E072 => "E072",
            ErrorCode::E073 => "E073",
            ErrorCode::E074 => "E074",
            ErrorCode::E075 => "E075",
            ErrorCode::E076 => "E076",
            ErrorCode::E077 => "E077",
            ErrorCode::E078 => "E078",
            ErrorCode::E079 => "E079",
            ErrorCode::E080 => "E080",
            ErrorCode::E081 => "E081",
            ErrorCode::E082 => "E082",
            ErrorCode::E083 => "E083",
            ErrorCode::E084 => "E084",
            ErrorCode::E085 => "E085",
            ErrorCode::E086 => "E086",
            ErrorCode::E087 => "E087",
            ErrorCode::E088 => "E088",
            ErrorCode::E089 => "E089",
            ErrorCode::E090 => "E090",
            ErrorCode::E091 => "E091",
            ErrorCode::E092 => "E092",
            ErrorCode::E093 => "E093",
            ErrorCode::E094 => "E094",
            ErrorCode::E095 => "E095",
            ErrorCode::E096 => "E096",
            ErrorCode::E097 => "E097",
            ErrorCode::E098 => "E098",
            ErrorCode::E099 => "E099",
            ErrorCode::E100 => "E100",
            ErrorCode::E101 => "E101",
            ErrorCode::E102 => "E102",
            ErrorCode::E103 => "E103",
            ErrorCode::E104 => "E104",
            ErrorCode::E105 => "E105",
            ErrorCode::E106 => "E106",
            ErrorCode::E107 => "E107",
            ErrorCode::E108 => "E108",
            ErrorCode::E110 => "E110",
            ErrorCode::E111 => "E111",
            ErrorCode::E112 => "E112",

            ErrorCode::W000 => "W000",
            ErrorCode::W001 => "W001",
            ErrorCode::W002 => "W002",
            ErrorCode::W003 => "W003",
            ErrorCode::W004 => "W004",
            ErrorCode::W005 => "W005",
            ErrorCode::W007 => "W007",
            ErrorCode::W008 => "W008",
            ErrorCode::W009 => "W009",
            ErrorCode::W010 => "W010",
            ErrorCode::W011 => "W011",
            ErrorCode::W012 => "W012",
            ErrorCode::W013 => "W013",
            ErrorCode::W014 => "W014",
            ErrorCode::W015 => "W015",
            ErrorCode::W016 => "W016",

            ErrorCode::Custom(s) => s.as_str(),
        }
    }

    /// Returns `true` if this code represents an Error (starts with 'E' or not 'W').
    pub fn is_error(&self) -> bool {
        !self.is_warning()
    }

    /// Returns `true` if this code represents a Warning (starts with 'W').
    pub fn is_warning(&self) -> bool {
        match self {
            ErrorCode::W000
            | ErrorCode::W001
            | ErrorCode::W002
            | ErrorCode::W003
            | ErrorCode::W004
            | ErrorCode::W005
            | ErrorCode::W007
            | ErrorCode::W008
            | ErrorCode::W009
            | ErrorCode::W010
            | ErrorCode::W011
            | ErrorCode::W012
            | ErrorCode::W013
            | ErrorCode::W014
            | ErrorCode::W015
            | ErrorCode::W016 => true,
            ErrorCode::Custom(s) => s.starts_with('W') || s.starts_with('w'),
            _ => false,
        }
    }
}

impl FromStr for ErrorCode {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = match s.trim() {
            "E000" => ErrorCode::E000,
            "E001" => ErrorCode::E001,
            "E002" => ErrorCode::E002,
            "E003" => ErrorCode::E003,
            "E004" => ErrorCode::E004,
            "E005" => ErrorCode::E005,
            "E006" => ErrorCode::E006,
            "E007" => ErrorCode::E007,
            "E008" => ErrorCode::E008,
            "E009" => ErrorCode::E009,
            "E010" => ErrorCode::E010,
            "E011" => ErrorCode::E011,
            "E012" => ErrorCode::E012,
            "E013" => ErrorCode::E013,
            "E014" => ErrorCode::E014,
            "E015" => ErrorCode::E015,
            "E016" => ErrorCode::E016,
            "E017" => ErrorCode::E017,
            "E018" => ErrorCode::E018,
            "E019" => ErrorCode::E019,
            "E020" => ErrorCode::E020,
            "E021" => ErrorCode::E021,
            "E022" => ErrorCode::E022,
            "E023" => ErrorCode::E023,
            "E024" => ErrorCode::E024,
            "E025" => ErrorCode::E025,
            "E026" => ErrorCode::E026,
            "E027" => ErrorCode::E027,
            "E028" => ErrorCode::E028,
            "E029" => ErrorCode::E029,
            "E030" => ErrorCode::E030,
            "E031" => ErrorCode::E031,
            "E032" => ErrorCode::E032,
            "E033" => ErrorCode::E033,
            "E034" => ErrorCode::E034,
            "E035" => ErrorCode::E035,
            "E036" => ErrorCode::E036,
            "E037" => ErrorCode::E037,
            "E038" => ErrorCode::E038,
            "E039" => ErrorCode::E039,
            "E040" => ErrorCode::E040,
            "E041" => ErrorCode::E041,
            "E042" => ErrorCode::E042,
            "E043" => ErrorCode::E043,
            "E044" => ErrorCode::E044,
            "E045" => ErrorCode::E045,
            "E046" => ErrorCode::E046,
            "E047" => ErrorCode::E047,
            "E048" => ErrorCode::E048,
            "E049" => ErrorCode::E049,
            "E050" => ErrorCode::E050,
            "E051" => ErrorCode::E051,
            "E052" => ErrorCode::E052,
            "E053" => ErrorCode::E053,
            "E054" => ErrorCode::E054,
            "E055" => ErrorCode::E055,
            "E056" => ErrorCode::E056,
            "E057" => ErrorCode::E057,
            "E058" => ErrorCode::E058,
            "E059" => ErrorCode::E059,
            "E060" => ErrorCode::E060,
            "E061" => ErrorCode::E061,
            "E062" => ErrorCode::E062,
            "E063" => ErrorCode::E063,
            "E064" => ErrorCode::E064,
            "E066" => ErrorCode::E066,
            "E067" => ErrorCode::E067,
            "E068" => ErrorCode::E068,
            "E069" => ErrorCode::E069,
            "E070" => ErrorCode::E070,
            "E071" => ErrorCode::E071,
            "E072" => ErrorCode::E072,
            "E073" => ErrorCode::E073,
            "E074" => ErrorCode::E074,
            "E075" => ErrorCode::E075,
            "E076" => ErrorCode::E076,
            "E077" => ErrorCode::E077,
            "E078" => ErrorCode::E078,
            "E079" => ErrorCode::E079,
            "E080" => ErrorCode::E080,
            "E081" => ErrorCode::E081,
            "E082" => ErrorCode::E082,
            "E083" => ErrorCode::E083,
            "E084" => ErrorCode::E084,
            "E085" => ErrorCode::E085,
            "E086" => ErrorCode::E086,
            "E087" => ErrorCode::E087,
            "E088" => ErrorCode::E088,
            "E089" => ErrorCode::E089,
            "E090" => ErrorCode::E090,
            "E091" => ErrorCode::E091,
            "E092" => ErrorCode::E092,
            "E093" => ErrorCode::E093,
            "E094" => ErrorCode::E094,
            "E095" => ErrorCode::E095,
            "E096" => ErrorCode::E096,
            "E097" => ErrorCode::E097,
            "E098" => ErrorCode::E098,
            "E099" => ErrorCode::E099,
            "E100" => ErrorCode::E100,
            "E101" => ErrorCode::E101,
            "E102" => ErrorCode::E102,
            "E103" => ErrorCode::E103,
            "E104" => ErrorCode::E104,
            "E105" => ErrorCode::E105,
            "E106" => ErrorCode::E106,
            "E107" => ErrorCode::E107,
            "E108" => ErrorCode::E108,
            "E110" => ErrorCode::E110,
            "E111" => ErrorCode::E111,
            "E112" => ErrorCode::E112,

            "W000" => ErrorCode::W000,
            "W001" => ErrorCode::W001,
            "W002" => ErrorCode::W002,
            "W003" => ErrorCode::W003,
            "W004" => ErrorCode::W004,
            "W005" => ErrorCode::W005,
            "W007" => ErrorCode::W007,
            "W008" => ErrorCode::W008,
            "W009" => ErrorCode::W009,
            "W010" => ErrorCode::W010,
            "W011" => ErrorCode::W011,
            "W012" => ErrorCode::W012,
            "W013" => ErrorCode::W013,
            "W014" => ErrorCode::W014,
            "W015" => ErrorCode::W015,
            "W016" => ErrorCode::W016,

            other => ErrorCode::Custom(other.to_string()),
        };
        Ok(code)
    }
}

impl From<&str> for ErrorCode {
    fn from(s: &str) -> Self {
        s.parse().unwrap()
    }
}

impl From<String> for ErrorCode {
    fn from(s: String) -> Self {
        s.parse().unwrap()
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl Serialize for ErrorCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ErrorCode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        let code = s.parse().map_err(serde::de::Error::custom)?;
        Ok(code)
    }
}

/// Detailed definition of an OCFL validation error or warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationError {
    /// Validation error or warning code.
    pub code: ErrorCode,
    /// Official specification description text.
    pub description: String,
    /// Specification reference URL.
    pub ref_url: String,
    /// Additional dynamic details or occurrence message.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description2: String,
    /// Context in which the issue occurred (e.g. "storage root", "object root", "version v1").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub context: String,
    /// OCFL specification version.
    pub version: OcflVersion,
}

impl ValidationError {
    /// Creates a new `ValidationError` template.
    pub fn new(
        code: ErrorCode,
        description: impl Into<String>,
        ref_url: impl Into<String>,
        version: OcflVersion,
    ) -> Self {
        Self {
            code,
            description: description.into(),
            ref_url: ref_url.into(),
            description2: String::new(),
            context: String::new(),
            version,
        }
    }

    /// Appends text to `description2` with formatting.
    pub fn append_description(&self, desc: impl fmt::Display) -> Self {
        let desc_str = desc.to_string();
        if desc_str.trim().is_empty() {
            return self.clone();
        }
        let new_desc2 = if self.description2.is_empty() {
            desc_str.trim().to_string()
        } else {
            format!("{} {}", self.description2.trim(), desc_str.trim())
        };

        let mut res = self.clone();
        res.description2 = new_desc2;
        res
    }

    /// Appends text to `context` with formatting.
    pub fn append_context(&self, ctx: impl fmt::Display) -> Self {
        let ctx_str = ctx.to_string();
        if ctx_str.trim().is_empty() {
            return self.clone();
        }
        let new_ctx = if self.context.is_empty() {
            ctx_str.trim().to_string()
        } else {
            format!("{} {}", self.context.trim(), ctx_str.trim())
        };

        let mut res = self.clone();
        res.context = new_ctx;
        res
    }

    /// Sets additional description details.
    pub fn with_description2(&self, desc: impl Into<String>) -> Self {
        let mut res = self.clone();
        res.description2 = desc.into();
        res
    }

    /// Sets the validation context.
    pub fn with_context(&self, context: impl Into<String>) -> Self {
        let mut res = self.clone();
        res.context = context.into();
        res
    }

    /// Sets the OCFL version.
    pub fn with_version(&self, version: OcflVersion) -> Self {
        let mut res = self.clone();
        res.version = version;
        res
    }

    /// Returns `true` if this is an error.
    pub fn is_error(&self) -> bool {
        self.code.is_error()
    }

    /// Returns `true` if this is a warning.
    pub fn is_warning(&self) -> bool {
        self.code.is_warning()
    }

    /// Detail string prefix with version (e.g. `ocfl11.E001` or `ocfl10.E001`).
    pub fn detail_string(&self) -> String {
        let prefix = match self.version {
            OcflVersion::V1_1 => "ocfl11",
            OcflVersion::V1_0 => "ocfl10",
        };
        format!("{}.{}", prefix, self.code)
    }

    /// Formats the error matching the standard OCFL error message specification.
    pub fn message(&self) -> String {
        let kind = if self.is_warning() { "Warning" } else { "Error" };
        let space_sep = if self.is_warning() { "  " } else { " " };

        let ctx_part = if self.context.is_empty() {
            String::new()
        } else {
            format!("[{}]", self.context)
        };

        let ref_part = if self.ref_url.is_empty() {
            String::new()
        } else {
            format!("({})", self.ref_url)
        };

        let desc2_part = if self.description2.is_empty() {
            String::new()
        } else {
            format!("[{}]", self.description2)
        };

        let mut parts = Vec::new();
        parts.push(format!("{} #{}", kind, self.code));
        if !ctx_part.is_empty() {
            parts.push(ctx_part);
        }

        let prefix = parts.join(" ");
        let mut suffix_parts = Vec::new();
        if !self.description.is_empty() {
            suffix_parts.push(self.description.clone());
        }
        if !ref_part.is_empty() {
            suffix_parts.push(ref_part);
        }
        if !desc2_part.is_empty() {
            suffix_parts.push(desc2_part);
        }

        format!("{}{}{}", prefix, space_sep, suffix_parts.join(" "))
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

#[derive(Deserialize)]
struct RawErrorCatalog {
    #[serde(default)]
    mappings: HashMap<String, String>,
    #[serde(default)]
    errors: HashMap<String, RawErrorItem>,
}

#[derive(Deserialize)]
struct RawErrorItem {
    #[serde(default)]
    description: String,
    #[serde(default)]
    #[serde(rename = "ref")]
    ref_url: String,
}

struct CatalogStore {
    errors_1_0: HashMap<ErrorCode, ValidationError>,
    mappings_1_0: HashMap<ErrorCode, ErrorCode>,
    errors_1_1: HashMap<ErrorCode, ValidationError>,
    mappings_1_1: HashMap<ErrorCode, ErrorCode>,
}

static CATALOG: OnceLock<CatalogStore> = OnceLock::new();

fn init_catalog() -> CatalogStore {
    let raw_1_0: RawErrorCatalog = serde_json::from_str(include_str!("validation_errors_1.0.json"))
        .expect("Failed to parse embedded validation_errors_1.0.json");
    let raw_1_1: RawErrorCatalog = serde_json::from_str(include_str!("validation_errors_1.1.json"))
        .expect("Failed to parse embedded validation_errors_1.1.json");

    let parse_cat = |raw: RawErrorCatalog, ver: OcflVersion| -> (HashMap<ErrorCode, ValidationError>, HashMap<ErrorCode, ErrorCode>) {
        let mut errs = HashMap::new();
        let mut maps = HashMap::new();

        for (k, v) in raw.mappings {
            maps.insert(ErrorCode::from(k), ErrorCode::from(v));
        }

        for (k, v) in raw.errors {
            let code = ErrorCode::from(k);
            let item = ValidationError {
                code: code.clone(),
                description: v.description,
                ref_url: v.ref_url,
                description2: String::new(),
                context: String::new(),
                version: ver,
            };
            errs.insert(code, item);
        }

        (errs, maps)
    };

    let (errors_1_0, mappings_1_0) = parse_cat(raw_1_0, OcflVersion::V1_0);
    let (errors_1_1, mappings_1_1) = parse_cat(raw_1_1, OcflVersion::V1_1);

    CatalogStore {
        errors_1_0,
        mappings_1_0,
        errors_1_1,
        mappings_1_1,
    }
}

fn get_catalog() -> &'static CatalogStore {
    CATALOG.get_or_init(init_catalog)
}

/// Returns the error code mappings for the specified OCFL version.
pub fn get_validation_error_mapping(version: OcflVersion) -> &'static HashMap<ErrorCode, ErrorCode> {
    let cat = get_catalog();
    match version {
        OcflVersion::V1_0 => &cat.mappings_1_0,
        OcflVersion::V1_1 => &cat.mappings_1_1,
    }
}

/// Returns all validation error definitions for the specified OCFL version.
pub fn get_validation_errors(version: OcflVersion) -> &'static HashMap<ErrorCode, ValidationError> {
    let cat = get_catalog();
    match version {
        OcflVersion::V1_0 => &cat.errors_1_0,
        OcflVersion::V1_1 => &cat.errors_1_1,
    }
}

/// Retrieves the base `ValidationError` for a given OCFL version and error code.
///
/// If the error code is not defined directly for the version, the version's mapping table
/// is consulted. If still not found, returns an unknown error (E000) or warning (W000).
pub fn get_validation_error(version: OcflVersion, code: ErrorCode) -> ValidationError {
    let err_list = get_validation_errors(version);
    let mapping = get_validation_error_mapping(version);

    if let Some(err) = err_list.get(&code) {
        return err.clone();
    }

    if let Some(mapped_code) = mapping.get(&code) {
        if let Some(err) = err_list.get(mapped_code) {
            return err.clone();
        }
    }

    if code.is_warning() {
        ValidationError {
            code: ErrorCode::W000,
            description: format!("unknown warning {}", code),
            ref_url: String::new(),
            description2: String::new(),
            context: String::new(),
            version,
        }
    } else {
        ValidationError {
            code: ErrorCode::E000,
            description: format!("unknown error {}", code),
            ref_url: String::new(),
            description2: String::new(),
            context: String::new(),
            version,
        }
    }
}

/// Retrieves the base `ValidationError` for string-based code and OCFL version.
pub fn get_validation_error_str(version: OcflVersion, code_str: &str) -> ValidationError {
    get_validation_error(version, ErrorCode::from(code_str))
}

/// A validation issue recorded during validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationIssue {
    /// Validation error or warning code.
    pub code: String,
    /// Detailed message explaining the issue.
    pub message: String,
    /// Optional file or directory path where the issue was found.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Optional official specification description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional specification reference link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ref_url: Option<String>,
    /// Optional context (e.g. storage root, object root).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// Optional OCFL specification version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<OcflVersion>,
}

impl ValidationIssue {
    /// Creates a new validation issue.
    pub fn new(
        code: impl Into<String>,
        message: impl Into<String>,
        path: Option<String>,
    ) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            path,
            description: None,
            ref_url: None,
            context: None,
            version: None,
        }
    }

    /// Creates a `ValidationIssue` from a structured `ValidationError`.
    pub fn from_validation_error(err: &ValidationError, path: Option<String>) -> Self {
        Self {
            code: err.code.to_string(),
            message: err.message(),
            path,
            description: if err.description.is_empty() { None } else { Some(err.description.clone()) },
            ref_url: if err.ref_url.is_empty() { None } else { Some(err.ref_url.clone()) },
            context: if err.context.is_empty() { None } else { Some(err.context.clone()) },
            version: Some(err.version),
        }
    }

    /// Creates a `ValidationIssue` from an error code, version, and optional occurrence details.
    pub fn from_code(
        version: OcflVersion,
        code: ErrorCode,
        details: impl Into<String>,
        context: Option<String>,
        path: Option<String>,
    ) -> Self {
        let mut err = get_validation_error(version, code);
        let d = details.into();
        if !d.is_empty() {
            err = err.with_description2(d);
        }
        if let Some(ctx) = context {
            err = err.with_context(ctx);
        }
        Self::from_validation_error(&err, path)
    }

    /// Returns the parsed `ErrorCode`.
    pub fn error_code(&self) -> ErrorCode {
        ErrorCode::from(self.code.as_str())
    }

    /// Returns `true` if this issue represents an Error.
    pub fn is_error(&self) -> bool {
        self.error_code().is_error()
    }

    /// Returns `true` if this issue represents a Warning.
    pub fn is_warning(&self) -> bool {
        self.error_code().is_warning()
    }
}

impl fmt::Display for ValidationIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(ref path) = self.path {
            write!(f, "[{}] {} ({})", self.code, self.message, path)
        } else {
            write!(f, "[{}] {}", self.code, self.message)
        }
    }
}

/// Comprehensive report of OCFL validation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationReport {
    /// Validation errors encountered (violating specification requirements).
    pub errors: Vec<ValidationIssue>,
    /// Validation warnings encountered (non-fatal deviations or recommendations).
    pub warnings: Vec<ValidationIssue>,
}

impl ValidationReport {
    /// Creates a new empty validation report.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if validation passed without errors.
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    /// Returns slice of errors.
    pub fn errors(&self) -> &[ValidationIssue] {
        &self.errors
    }

    /// Returns slice of warnings.
    pub fn warnings(&self) -> &[ValidationIssue] {
        &self.warnings
    }

    /// Adds an error issue.
    pub fn add_error(
        &mut self,
        code: impl Into<String>,
        message: impl Into<String>,
        path: Option<String>,
    ) {
        self.errors.push(ValidationIssue::new(code, message, path));
    }

    /// Adds a warning issue.
    pub fn add_warning(
        &mut self,
        code: impl Into<String>,
        message: impl Into<String>,
        path: Option<String>,
    ) {
        self.warnings.push(ValidationIssue::new(code, message, path));
    }

    /// Adds a structured `ValidationError` as error or warning depending on its code.
    pub fn add_validation_error(&mut self, err: ValidationError, path: Option<String>) {
        let is_warn = err.is_warning();
        let issue = ValidationIssue::from_validation_error(&err, path);
        if is_warn {
            self.warnings.push(issue);
        } else {
            self.errors.push(issue);
        }
    }

    /// Adds a code-based error lookup issue.
    pub fn add_code_error(
        &mut self,
        version: OcflVersion,
        code: ErrorCode,
        message: impl Into<String>,
        context: Option<String>,
        path: Option<String>,
    ) {
        let issue = ValidationIssue::from_code(version, code, message, context, path);
        self.errors.push(issue);
    }

    /// Adds a code-based warning lookup issue.
    pub fn add_code_warning(
        &mut self,
        version: OcflVersion,
        code: ErrorCode,
        message: impl Into<String>,
        context: Option<String>,
        path: Option<String>,
    ) {
        let issue = ValidationIssue::from_code(version, code, message, context, path);
        self.warnings.push(issue);
    }

    /// Adds a general validation issue.
    pub fn add_issue(&mut self, issue: ValidationIssue) {
        if issue.is_warning() {
            self.warnings.push(issue);
        } else {
            self.errors.push(issue);
        }
    }

    /// Merges another validation report into this one.
    pub fn merge(&mut self, mut other: ValidationReport) {
        self.errors.append(&mut other.errors);
        self.warnings.append(&mut other.warnings);
    }

    /// Sorts issues by context and code, and removes exact duplicates.
    pub fn compact(&mut self) {
        let sort_fn = |a: &ValidationIssue, b: &ValidationIssue| -> Ordering {
            let a_ctx = a.context.as_deref().unwrap_or("");
            let b_ctx = b.context.as_deref().unwrap_or("");
            let a_sr = a_ctx.starts_with("storage root");
            let b_sr = b_ctx.starts_with("storage root");

            if a_sr != b_sr {
                return if a_sr {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }

            let key_a = format!("{}{}{}{}", a_ctx, a.code, a.message, a.path.as_deref().unwrap_or(""));
            let key_b = format!("{}{}{}{}", b_ctx, b.code, b.message, b.path.as_deref().unwrap_or(""));
            key_a.cmp(&key_b)
        };

        self.errors.sort_by(sort_fn);
        self.errors.dedup_by(|a, b| {
            a.code == b.code && a.context == b.context && a.message == b.message && a.path == b.path
        });

        self.warnings.sort_by(sort_fn);
        self.warnings.dedup_by(|a, b| {
            a.code == b.code && a.context == b.context && a.message == b.message && a.path == b.path
        });
    }

    /// Generates a formatted summary of the validation report.
    pub fn to_string_pretty(&self) -> String {
        let mut out = String::new();
        if self.is_valid() {
            out.push_str("Validation SUCCESS: No errors found.\n");
        } else {
            out.push_str(&format!("Validation FAILED: {} error(s) found.\n", self.errors.len()));
            for (idx, err) in self.errors.iter().enumerate() {
                out.push_str(&format!("  {}. {}\n", idx + 1, err));
            }
        }

        if !self.warnings.is_empty() {
            out.push_str(&format!("Warnings: {} warning(s) found.\n", self.warnings.len()));
            for (idx, warn) in self.warnings.iter().enumerate() {
                out.push_str(&format!("  {}. {}\n", idx + 1, warn));
            }
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_code_parsing_and_properties() {
        let e001 = ErrorCode::from("E001");
        assert_eq!(e001, ErrorCode::E001);
        assert_eq!(e001.as_str(), "E001");
        assert!(e001.is_error());
        assert!(!e001.is_warning());

        let w001 = ErrorCode::from("W001");
        assert_eq!(w001, ErrorCode::W001);
        assert_eq!(w001.as_str(), "W001");
        assert!(w001.is_warning());
        assert!(!w001.is_error());

        let custom = ErrorCode::from("CUSTOM_CODE");
        assert_eq!(custom.as_str(), "CUSTOM_CODE");
        assert!(custom.is_error());
    }

    #[test]
    fn test_validation_catalog_loading_1_0_and_1_1() {
        let errors10 = get_validation_errors(OcflVersion::V1_0);
        let errors11 = get_validation_errors(OcflVersion::V1_1);

        assert!(!errors10.is_empty(), "1.0 catalog must contain error codes");
        assert!(!errors11.is_empty(), "1.1 catalog must contain error codes");

        // Check essential codes
        assert!(errors11.contains_key(&ErrorCode::E001));
        assert!(errors11.contains_key(&ErrorCode::E069));
        assert!(errors11.contains_key(&ErrorCode::E111));
        assert!(errors11.contains_key(&ErrorCode::W001));
    }

    #[test]
    fn test_get_validation_error_mapping_e068() {
        // In OCFL 1.0, E068 exists directly
        let err10 = get_validation_error(OcflVersion::V1_0, ErrorCode::E068);
        assert_eq!(err10.code, ErrorCode::E068);
        assert_eq!(err10.version, OcflVersion::V1_0);

        // In OCFL 1.1, E068 is mapped to E000
        let err11 = get_validation_error(OcflVersion::V1_1, ErrorCode::E068);
        assert_eq!(err11.code, ErrorCode::E000);
        assert_eq!(err11.version, OcflVersion::V1_1);
    }

    #[test]
    fn test_get_validation_error_mapping_e104() {
        // In OCFL 1.0, E104 is mapped to E001
        let err10 = get_validation_error(OcflVersion::V1_0, ErrorCode::E104);
        assert_eq!(err10.code, ErrorCode::E001);

        // In OCFL 1.1, E104 exists directly
        let err11 = get_validation_error(OcflVersion::V1_1, ErrorCode::E104);
        assert_eq!(err11.code, ErrorCode::E104);
    }

    #[test]
    fn test_validation_error_formatting() {
        let err = ValidationError::new(
            ErrorCode::E001,
            "Invalid object root",
            "https://ocfl.io/1.1/spec/validation-codes.html#E001",
            OcflVersion::V1_1,
        )
        .with_context("object root")
        .with_description2("bad.txt");

        assert_eq!(
            err.message(),
            "Error #E001 [object root] Invalid object root (https://ocfl.io/1.1/spec/validation-codes.html#E001) [bad.txt]"
        );
        assert_eq!(err.detail_string(), "ocfl11.E001");

        let warn = ValidationError::new(
            ErrorCode::W001,
            "Zero padding warning",
            "https://ocfl.io/1.1/spec/validation-codes.html#W001",
            OcflVersion::V1_1,
        )
        .with_context("object root")
        .with_description2("found v01");

        assert_eq!(
            warn.message(),
            "Warning #W001 [object root]  Zero padding warning (https://ocfl.io/1.1/spec/validation-codes.html#W001) [found v01]"
        );
    }

    #[test]
    fn test_validation_report_compact_and_deduplication() {
        let mut report = ValidationReport::new();
        report.add_error("E001", "file invalid", Some("bad.txt".into()));
        report.add_error("E001", "file invalid", Some("bad.txt".into()));
        report.add_warning("W001", "padding warning", None);

        assert_eq!(report.errors.len(), 2);
        report.compact();
        assert_eq!(report.errors.len(), 1);
        assert_eq!(report.warnings.len(), 1);
        assert!(!report.is_valid());
    }
}
