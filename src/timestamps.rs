use time::{OffsetDateTime, PrimitiveDateTime, UtcOffset, format_description::well_known::Rfc3339};

pub const JST: UtcOffset = time::macros::offset!(+9);

pub fn parse_recording_date(value: &str) -> Result<OffsetDateTime, time::error::Parse> {
    OffsetDateTime::parse(value, &Rfc3339).or_else(|_| {
        PrimitiveDateTime::parse(
            value,
            time::macros::format_description!("[year]-[month]-[day]T[hour]:[minute]:[second]"),
        )
        .map(|date| date.assume_offset(JST))
    })
}

// Retain the API's explicit UTC offset and the existing fractional precision.
pub fn format_api(date: OffsetDateTime) -> Result<String, time::error::Format> {
    use time::macros::format_description;
    let nanos = date.nanosecond();
    let format = if nanos == 0 {
        format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second][offset_hour sign:mandatory]:[offset_minute]"
        )
    } else if nanos % 1_000_000 == 0 {
        format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3][offset_hour sign:mandatory]:[offset_minute]"
        )
    } else if nanos % 1_000 == 0 {
        format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:6][offset_hour sign:mandatory]:[offset_minute]"
        )
    } else {
        format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:9][offset_hour sign:mandatory]:[offset_minute]"
        )
    };
    date.format(format)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_recording_and_reservation_time_formats() {
        for (input, expected) in [
            ("2026-12-05T00:00:00", "2026-12-05T00:00:00+09:00"),
            ("2026-12-05T00:00:00.1Z", "2026-12-05T00:00:00.100+00:00"),
            (
                "2026-12-05T00:00:00.12345-04:30",
                "2026-12-05T00:00:00.123450-04:30",
            ),
            (
                "2026-12-05T00:00:00.123456789+09:00",
                "2026-12-05T00:00:00.123456789+09:00",
            ),
        ] {
            assert_eq!(
                format_api(parse_recording_date(input).unwrap()).unwrap(),
                expected
            );
        }
        assert!(parse_recording_date("2026-02-30T00:00:00").is_err());
    }
}
