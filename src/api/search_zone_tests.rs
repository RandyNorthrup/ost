// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Meetings tab's time zone by its Windows name.

use crate::api::events_tz::{windows_id_or_utc, windows_zone};

#[test]
fn iana_zones_go_by_their_windows_names() {
    for (iana, windows) in [
        ("America/Los_Angeles", "Pacific Standard Time"),
        ("America/Boise", "Mountain Standard Time"),
        ("America/Phoenix", "US Mountain Standard Time"),
        ("America/Mexico_City", "Central Standard Time (Mexico)"),
        ("America/Detroit", "Eastern Standard Time"),
        ("America/Anchorage", "Alaskan Standard Time"),
        ("Pacific/Honolulu", "Hawaiian Standard Time"),
        ("America/Halifax", "Atlantic Standard Time"),
        ("America/Sao_Paulo", "E. South America Standard Time"),
        ("Europe/Lisbon", "GMT Standard Time"),
        ("Europe/Oslo", "W. Europe Standard Time"),
        ("Europe/Madrid", "Romance Standard Time"),
        ("Europe/Budapest", "Central Europe Standard Time"),
        ("Europe/Kyiv", "FLE Standard Time"),
        ("Europe/Bucharest", "GTB Standard Time"),
        ("Europe/Istanbul", "Turkey Standard Time"),
        ("Europe/Moscow", "Russian Standard Time"),
        ("Asia/Dubai", "Arabian Standard Time"),
        ("Asia/Calcutta", "India Standard Time"),
        ("Asia/Hong_Kong", "China Standard Time"),
        ("Asia/Singapore", "Singapore Standard Time"),
        ("Asia/Tokyo", "Tokyo Standard Time"),
        ("Asia/Seoul", "Korea Standard Time"),
        ("Australia/Melbourne", "AUS Eastern Standard Time"),
        ("Australia/Perth", "W. Australia Standard Time"),
        ("Pacific/Auckland", "New Zealand Standard Time"),
        ("Antarctica/Troll", "UTC"),
        ("", "UTC"),
    ] {
        assert_eq!(windows_id_or_utc(iana), windows, "{iana}");
    }
}

/// British Columbia and Alberta keep one offset all year from November 2026
/// (tzdata 2026b, 2026c): the Meetings tab is asked in a zone that does too,
/// not in Pacific or Mountain Time (TASK-1121).
#[test]
fn the_meetings_tab_asks_in_a_zone_that_keeps_british_columbias_time() {
    let filters = super::Filters::default();
    for (iana, hours) in [("America/Vancouver", -7), ("America/Edmonton", -6)] {
        let sent = super::bodies("meetings", "plan", &filters, 0, iana, "me", "t");
        let text = sent[0].to_string();
        let (_, rest) = text.split_once("\"timezone\":\"").unwrap();
        let (id, _) = rest.split_once('"').unwrap();
        for month in [1, 7] {
            let at = jiff::civil::date(2027, month, 15)
                .at(12, 0, 0, 0)
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .unwrap()
                .timestamp();
            let offset = windows_zone(id).unwrap().to_offset(at).seconds();
            assert_eq!(offset, hours * 3600, "{iana} as {id}, month {month}");
        }
    }
}
