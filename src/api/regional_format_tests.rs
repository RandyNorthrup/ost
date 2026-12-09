// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The formats in effect and the .NET patterns the existing tests don't
//! reach.

use super::*;

#[test]
fn the_formats_in_effect_format_times_and_dates() {
    // (Teams' defaults, which they already are: no other test changes them.)
    set_current(default_formats());
    assert_eq!(current_formats(), default_formats());
    let t = crate::clock::utc(
        jiff::civil::datetime(2026, 1, 31, 16, 9, 5, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .unwrap()
            .timestamp(),
    );
    assert_eq!(short_time(&t), "4:09 PM");
    assert_eq!(long_time(&t), "4:09:05 PM");
    assert_eq!(short_date(&t), "1/31/2026");
    assert_eq!(short_date_yy(&t), "1/31/26");
    assert_eq!(date_time(&t), "1/31/2026 4:09 PM");
}

#[test]
fn single_letter_minutes_seconds_and_percent_signs() {
    assert_eq!(to_strftime("H:m:s"), "%-H:%-M:%-S");
    assert_eq!(to_strftime("hh %% x"), "%I %%%% x");
    // Year words after the year go with it.
    assert_eq!(without_year("yyyy年M月d日", "ja-JP"), "M月d日");
    assert_eq!(without_year("yyyy'년' M'월' d'일'", "ko-KR"), "M'월' d'일'");
}
