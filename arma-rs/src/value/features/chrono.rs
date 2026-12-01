use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, TimeZone, Timelike};

use crate::{FromArma, FromArmaError, IntoArma, Value};

impl IntoArma for NaiveDateTime {
    fn to_arma(&self) -> Value {
        (
            self.year(),
            self.month(),
            self.day(),
            self.hour(),
            self.minute(),
            self.second(),
            // Leap seconds are represented as nanosecond >= 1_000_000_000
            (self.nanosecond() / 1_000_000).min(999),
        )
            .to_arma()
    }
}

impl<T: TimeZone> IntoArma for DateTime<T> {
    fn to_arma(&self) -> Value {
        self.naive_utc().to_arma()
    }
}

impl FromArma for NaiveDateTime {
    fn from_arma(s: String) -> Result<Self, FromArmaError> {
        let (year, month, day, hour, minute, second, millisecond): (
            i32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) = FromArma::from_arma(s)?;
        NaiveDate::from_ymd_opt(year, month, day)
            .ok_or_else(|| FromArmaError::custom("invalid date"))?
            .and_hms_milli_opt(hour, minute, second, millisecond)
            .ok_or_else(|| FromArmaError::custom("invalid time"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let date = NaiveDate::from_ymd_opt(2024, 2, 29)
            .unwrap()
            .and_hms_milli_opt(13, 37, 42, 123)
            .unwrap();
        let arma = date.to_arma().to_string();
        assert_eq!(arma, "[2024,2,29,13,37,42,123]");
        assert_eq!(NaiveDateTime::from_arma(arma), Ok(date));
    }

    #[test]
    fn negative_year() {
        let date = NaiveDate::from_ymd_opt(-50, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        assert_eq!(date.to_arma().to_string(), "[-50,1,1,0,0,0,0]");
    }

    #[test]
    fn invalid() {
        assert_eq!(
            NaiveDateTime::from_arma("[2024,13,1,0,0,0,0]".to_string()),
            Err(FromArmaError::custom("invalid date"))
        );
        assert_eq!(
            NaiveDateTime::from_arma("[2024,1,1,25,0,0,0]".to_string()),
            Err(FromArmaError::custom("invalid time"))
        );
        assert!(NaiveDateTime::from_arma("[2024,-1,1,0,0,0,0]".to_string()).is_err());
        assert!(NaiveDateTime::from_arma("[2024,1,1]".to_string()).is_err());
    }
}
