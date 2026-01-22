use chrono::{DateTime, Utc, NaiveDate};

pub fn parse_date(date_str: &str) -> Option<DateTime<Utc>> {
    // Try parsing YYYY-MM-DD format
    if let Ok(date) = NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
        let datetime = date.and_hms_opt(0, 0, 0)?;
        return Some(DateTime::<Utc>::from_naive_utc_and_offset(datetime, Utc));
    }

    // Try parsing DD-MM-YYYY format
    if let Ok(date) = NaiveDate::parse_from_str(date_str, "%d-%m-%Y") {
        let datetime = date.and_hms_opt(0, 0, 0)?;
        return Some(DateTime::<Utc>::from_naive_utc_and_offset(datetime, Utc));
    }

    None
}
