use chrono::TimeZone;
use core::convert::TryFrom;
use num_traits::FromPrimitive;

// TODO: we already do validity checks on our own,
// would be nice if we could use the unsafe versions of these conversions
impl TryFrom<crate::Date> for chrono::NaiveDate {
    type Error = ();

    fn try_from(iso: crate::Date) -> Result<Self, Self::Error> {
        let maybe = match iso {
            crate::Date::YMD { year, month, day } => {
                chrono::NaiveDate::from_ymd_opt(year, month, day)
            }

            // ISO 8601 numbers the days of the week 1 (Monday) to 7 (Sunday),
            // while `chrono::Weekday::from_u32` counts from 0 (Monday).
            crate::Date::Week { year, ww, d } => d
                .checked_sub(1)
                .and_then(chrono::Weekday::from_u32)
                .and_then(|d| chrono::NaiveDate::from_isoywd_opt(year, ww, d)),

            crate::Date::Ordinal { year, ddd } => chrono::NaiveDate::from_yo_opt(year, ddd),
        };
        maybe.ok_or(())
    }
}

impl crate::Date {
    /// create a [`chrono::NativeDate`] if possible
    pub fn into_naive(&self) -> Option<chrono::NaiveDate> {
        chrono::NaiveDate::try_from(*self).ok()
    }
}

#[cfg(test)]
mod test_date {
    use chrono::Datelike;
    use core::convert::TryFrom;

    #[test]
    fn naivedate_from_ymd() {
        let iso = crate::date("2023-02-08").unwrap();
        let naive = chrono::NaiveDate::try_from(iso).unwrap();
        assert_eq!(naive.year(), 2023);
        assert_eq!(naive.month(), 2);
        assert_eq!(naive.day(), 8);
    }

    #[test]
    fn naivedate_from_ywd() {
        let iso = crate::date("2023-W06-3").unwrap();
        let naive = chrono::NaiveDate::try_from(iso).unwrap();
        assert_eq!(naive.year(), 2023);
        assert_eq!(naive.month(), 2);
        assert_eq!(naive.day(), 8);
    }

    #[test]
    fn naivedate_from_ywd_monday_and_sunday() {
        // ISO 8601 week days run from 1 (Monday) to 7 (Sunday).
        let monday = chrono::NaiveDate::try_from(crate::date("2023-W06-1").unwrap()).unwrap();
        assert_eq!(monday, chrono::NaiveDate::from_ymd_opt(2023, 2, 6).unwrap());
        assert_eq!(monday.weekday(), chrono::Weekday::Mon);

        let sunday = chrono::NaiveDate::try_from(crate::date("2023-W06-7").unwrap()).unwrap();
        assert_eq!(
            sunday,
            chrono::NaiveDate::from_ymd_opt(2023, 2, 12).unwrap()
        );
        assert_eq!(sunday.weekday(), chrono::Weekday::Sun);
    }

    #[test]
    fn naivedate_from_ordinal() {
        let iso = crate::date("2023-039").unwrap();
        let naive = chrono::NaiveDate::try_from(iso).unwrap();
        assert_eq!(naive.year(), 2023);
        assert_eq!(naive.month(), 2);
        assert_eq!(naive.day(), 8);
    }
}

impl TryFrom<crate::Time> for chrono::NaiveTime {
    type Error = ();
    fn try_from(iso: crate::Time) -> Result<Self, Self::Error> {
        // This parser accepts a leap second (`second == 60`, e.g. "23:59:60"),
        // but chrono represents a leap second as `second == 59` with the
        // millisecond part in the 1000..=1999 range. Translate accordingly so
        // that valid leap-second times convert instead of silently failing.
        let (second, millisecond) = if iso.second == 60 {
            (59, iso.millisecond + 1000)
        } else {
            (iso.second, iso.millisecond)
        };
        chrono::NaiveTime::from_hms_milli_opt(iso.hour, iso.minute, second, millisecond).ok_or(())
    }
}

impl crate::Time {
    /// create a [`chrono::NaiveTime`] if possible
    pub fn into_naive(self) -> Option<chrono::NaiveTime> {
        chrono::NaiveTime::try_from(self).ok()
    }
}

impl TryFrom<crate::DateTime> for chrono::DateTime<chrono::FixedOffset> {
    type Error = ();

    fn try_from(iso: crate::DateTime) -> Result<Self, Self::Error> {
        let crate::Time {
            tz_offset_hours,
            tz_offset_minutes,
            ..
        } = iso.time;

        let offset_seconds = tz_offset_hours * 3600 + tz_offset_minutes * 60;
        let offset = chrono::FixedOffset::east_opt(offset_seconds).ok_or(())?;

        let mut date = chrono::NaiveDate::try_from(iso.date)?;
        let mut time = iso.time;
        // "24:00:00" marks the end of a day, which is the same instant as
        // "00:00:00" on the following day. chrono has no hour 24, so roll
        // over to the next day instead of failing.
        if time.hour == 24 {
            date = date.succ_opt().ok_or(())?;
            time.hour = 0;
        }

        let naive_time = chrono::NaiveTime::try_from(time)?;
        let naive_date_time = date.and_time(naive_time);

        offset
            .from_local_datetime(&naive_date_time)
            .single()
            .ok_or(())
    }
}

impl crate::DateTime {
    /// create a [`chrono::DateTime<chrono::FixedOffset>`] if possible
    pub fn into_fixed_offset(self) -> Option<chrono::DateTime<chrono::FixedOffset>> {
        chrono::DateTime::<chrono::FixedOffset>::try_from(self).ok()
    }

    /// create a [`chrono::NativeDateTime`] if possible
    pub fn into_naive(self) -> Option<chrono::NaiveDateTime> {
        self.into_fixed_offset().map(|fxed| fxed.naive_local())
    }
}

#[cfg(test)]
mod test_datetime {
    use chrono::{Datelike, Offset, Timelike};
    use core::convert::TryFrom;

    #[test]
    fn datetime_from_iso_ymd_offset() {
        let iso = crate::datetime("2023-02-08T23:40:00+01:23").unwrap();
        let datetime = chrono::DateTime::try_from(iso).unwrap();

        assert_eq!(datetime.year(), 2023);
        assert_eq!(datetime.month(), 2);
        assert_eq!(datetime.day(), 8);
        assert_eq!(datetime.hour(), 23);
        assert_eq!(datetime.minute(), 40);
        assert_eq!(datetime.second(), 00);
        assert_eq!(datetime.offset().fix().local_minus_utc(), 4980);
    }

    #[test]
    fn datetime_from_iso_ymd_utc() {
        let iso = crate::datetime("2023-02-08T23:40:00Z").unwrap();
        let datetime = chrono::DateTime::try_from(iso).unwrap();

        assert_eq!(datetime.year(), 2023);
        assert_eq!(datetime.month(), 2);
        assert_eq!(datetime.day(), 8);
        assert_eq!(datetime.hour(), 23);
        assert_eq!(datetime.minute(), 40);
        assert_eq!(datetime.second(), 00);
        assert_eq!(datetime.offset().fix().local_minus_utc(), 0);
    }

    #[test]
    fn datetime_from_iso_ymd_no_offset() {
        let iso = crate::datetime("2023-02-08T23:40:00").unwrap();
        let datetime = chrono::DateTime::try_from(iso).unwrap();

        assert_eq!(datetime.year(), 2023);
        assert_eq!(datetime.month(), 2);
        assert_eq!(datetime.day(), 8);
        assert_eq!(datetime.hour(), 23);
        assert_eq!(datetime.minute(), 40);
        assert_eq!(datetime.second(), 00);
        assert_eq!(datetime.offset().fix().local_minus_utc(), 0);
    }

    #[test]
    fn datetime_from_iso_ywd() {
        let iso = crate::datetime("2023-W06-3T23:40:00+01:23").unwrap();
        let datetime = chrono::DateTime::try_from(iso).unwrap();

        assert_eq!(datetime.year(), 2023);
        assert_eq!(datetime.month(), 2);
        assert_eq!(datetime.day(), 8);
        assert_eq!(datetime.hour(), 23);
        assert_eq!(datetime.minute(), 40);
        assert_eq!(datetime.second(), 00);
        assert_eq!(datetime.offset().fix().local_minus_utc(), 4980);
    }

    #[test]
    fn naivetime_from_leap_second() {
        use chrono::Timelike;
        // The parser accepts leap seconds (e.g. "23:59:60"); the conversion
        // must not silently fail on them.
        let iso = crate::time("23:59:60").unwrap();
        let naive = chrono::NaiveTime::try_from(iso).unwrap();
        assert_eq!(naive.hour(), 23);
        assert_eq!(naive.minute(), 59);
        // chrono encodes a leap second as second 59 with nanosecond >= 1e9.
        assert_eq!(naive.second(), 59);
        assert_eq!(naive.nanosecond(), 1_000_000_000);

        // Fractional leap second ("23:59:60.500") stays inside the leap range.
        let iso = crate::time("23:59:60.500").unwrap();
        let naive = chrono::NaiveTime::try_from(iso).unwrap();
        assert_eq!(naive.nanosecond(), 1_500_000_000);
    }

    #[test]
    fn datetime_from_leap_second() {
        use chrono::Timelike;
        // The 2016-12-31 leap second, which the parser accepts.
        let iso = crate::datetime("2016-12-31T23:59:60Z").unwrap();
        let datetime = chrono::DateTime::try_from(iso).unwrap();
        assert_eq!(datetime.second(), 59);
        assert_eq!(datetime.nanosecond(), 1_000_000_000);
    }

    #[test]
    fn datetime_from_end_of_day() {
        use chrono::Timelike;
        // "24:00:00" is the end of the day, i.e. midnight of the next day.
        let iso = crate::datetime("2023-02-28T24:00:00+01:00").unwrap();
        let datetime = chrono::DateTime::try_from(iso).unwrap();
        assert_eq!(datetime.year(), 2023);
        assert_eq!(datetime.month(), 3);
        assert_eq!(datetime.day(), 1);
        assert_eq!(datetime.hour(), 0);
        assert_eq!(datetime.minute(), 0);
        assert_eq!(datetime.second(), 0);
        assert_eq!(datetime.offset().fix().local_minus_utc(), 3600);

        // also across the end of a year
        let iso = crate::datetime("2023-12-31T24:00Z").unwrap();
        let naive = iso.into_naive().unwrap();
        assert_eq!(
            naive,
            chrono::NaiveDate::from_ymd_opt(2024, 1, 1)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap()
        );
    }

    #[test]
    fn naivetime_from_hms_milli() {
        let iso = crate::time("23:40:15.123").unwrap();
        let naive = chrono::NaiveTime::try_from(iso).unwrap();

        assert_eq!(naive.hour(), 23);
        assert_eq!(naive.minute(), 40);
        assert_eq!(naive.second(), 15);
        assert_eq!(naive.nanosecond(), 123_000_000);
    }

    #[test]
    fn datetime_from_iso_ordinal() {
        let iso = crate::datetime("2023-039T23:40:00+01:23").unwrap();
        let datetime = chrono::DateTime::try_from(iso).unwrap();

        assert_eq!(datetime.year(), 2023);
        assert_eq!(datetime.month(), 2);
        assert_eq!(datetime.day(), 8);
        assert_eq!(datetime.hour(), 23);
        assert_eq!(datetime.minute(), 40);
        assert_eq!(datetime.second(), 00);
        assert_eq!(datetime.offset().fix().local_minus_utc(), 4980);
    }

    #[test]
    fn datetime_from_iso_ymd_negative_year() {
        let iso = crate::datetime("-2023-039T23:40:00+01:23").unwrap();
        let datetime = chrono::DateTime::try_from(iso).unwrap();

        assert_eq!(datetime.year(), -2023);
        assert_eq!(datetime.month(), 2);
        assert_eq!(datetime.day(), 8);
        assert_eq!(datetime.hour(), 23);
        assert_eq!(datetime.minute(), 40);
        assert_eq!(datetime.second(), 00);
        assert_eq!(datetime.offset().fix().local_minus_utc(), 4980);
    }

    #[test]
    fn datetime_from_iso_ymd_negative_offset() {
        let iso = crate::datetime("2023-02-08T23:40:00-05:30").unwrap();
        let datetime = chrono::DateTime::try_from(iso).unwrap();

        assert_eq!(datetime.year(), 2023);
        assert_eq!(datetime.month(), 2);
        assert_eq!(datetime.day(), 8);
        assert_eq!(datetime.hour(), 23);
        assert_eq!(datetime.minute(), 40);
        assert_eq!(datetime.second(), 00);
        assert_eq!(datetime.offset().fix().local_minus_utc(), -19800);
    }
}
