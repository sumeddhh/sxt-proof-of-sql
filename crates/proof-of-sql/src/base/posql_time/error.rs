use alloc::string::{String, ToString};
use serde::{Deserialize, Serialize};
use snafu::Snafu;

/// Errors related to time operations, including timezone and timestamp conversions.
#[derive(Snafu, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PoSQLTimestampError {
    /// Error when the timezone string provided cannot be parsed into a valid timezone.
    #[snafu(display("invalid timezone string: {timezone}"))]
    InvalidTimezone {
        /// The invalid timezone
        timezone: String,
    },

    /// Error indicating an invalid timezone offset was provided.
    #[snafu(display("invalid timezone offset"))]
    InvalidTimezoneOffset,

    /// Indicates a failure to convert between different representations of time units.
    #[snafu(display("Invalid time unit"))]
    InvalidTimeUnit {
        /// The underlying error
        error: String,
    },

    /// Represents a failure to parse a provided time unit precision value, `PoSQL` supports
    /// Seconds, Milliseconds, Microseconds, and Nanoseconds
    #[snafu(display("Unsupported precision for timestamp: {error}"))]
    UnsupportedPrecision {
        /// The underlying error
        error: String,
    },
}

// This exists because TryFrom<DataType> for ColumnType error is String
impl From<PoSQLTimestampError> for String {
    fn from(error: PoSQLTimestampError) -> Self {
        error.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::PoSQLTimestampError;

    #[test]
    fn timestamp_errors_convert_to_their_display_string() {
        let invalid_timezone = String::from(PoSQLTimestampError::InvalidTimezone {
            timezone: "MARS".to_string(),
        });
        assert_eq!(invalid_timezone, "invalid timezone string: MARS");

        let invalid_offset = String::from(PoSQLTimestampError::InvalidTimezoneOffset);
        assert_eq!(invalid_offset, "invalid timezone offset");

        let invalid_time_unit = String::from(PoSQLTimestampError::InvalidTimeUnit {
            error: "bad unit".to_string(),
        });
        assert_eq!(invalid_time_unit, "Invalid time unit");

        let unsupported_precision = String::from(PoSQLTimestampError::UnsupportedPrecision {
            error: "42".to_string(),
        });
        assert_eq!(unsupported_precision, "Unsupported precision for timestamp: 42");
    }
}
