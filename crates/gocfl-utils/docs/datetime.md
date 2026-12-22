# OCFL Timestamps & Formatting (`gocfl_utils::datetime`)

The OCFL specification mandates RFC 3339 / ISO 8601 formatted UTC timestamps (`YYYY-MM-DDTHH:MM:SSZ`) for version creation dates.

---

## Functions

- `format_ocfl_datetime(dt: &DateTime<Utc>) -> String`: Formats a `chrono::DateTime<Utc>` into the standard OCFL RFC 3339 string.
- `now_ocfl_datetime() -> String`: Generates the current UTC timestamp formatted for OCFL version metadata.
- `parse_ocfl_datetime(s: &str) -> Result<DateTime<Utc>>`: Parses an RFC 3339 timestamp into a UTC DateTime object.
