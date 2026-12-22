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
use chrono::{DateTime, SecondsFormat, Utc};
use crate::error::{Result, UtilError};

/// Formats a DateTime<Utc> into the standard OCFL timestamp format (YYYY-MM-DDTHH:MM:SSZ or with subseconds if requested).
pub fn format_ocfl_datetime(dt: &DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// Returns the current UTC time formatted for OCFL.
pub fn now_ocfl_datetime() -> String {
    format_ocfl_datetime(&Utc::now())
}

/// Parses an RFC3339 / ISO8601 string into DateTime<Utc>.
pub fn parse_ocfl_datetime(s: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| UtilError::DateTimeError(format!("Invalid RFC3339 timestamp '{}': {}", s, e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_and_parse() {
        let now = Utc::now();
        let formatted = format_ocfl_datetime(&now);
        assert!(formatted.ends_with('Z'));
        let parsed = parse_ocfl_datetime(&formatted).unwrap();
        assert_eq!(formatted, format_ocfl_datetime(&parsed));
    }

    #[test]
    fn test_parse_valid() {
        let ts = "2026-12-22T19:00:00Z";
        let parsed = parse_ocfl_datetime(ts).unwrap();
        assert_eq!(format_ocfl_datetime(&parsed), ts);
    }
}
