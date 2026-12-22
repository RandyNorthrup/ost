// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' event time zones, in the order its picker lists them (the
//! events scheduling form's list, read from Teams desktop 26304 on
//! 2026-11-18): Teams' key, the IANA zone it maps it to (module 331201)
//! and the label it shows.
//!
//! Two tables come from elsewhere. WINDOWS_IDS is CLDR's windowsZones list
//! as jiff 1.0.3 carries it (src/tz/system/windows/windows_zones.rs,
//! Unlicense OR MIT). OLD_NAMES is upstream tzdata's (eggert/tz 2026f,
//! public domain): every Link of its `backward` file, regenerated with
//! `awk '$1 == "Link" { print $3, $2 }' backward | sort`; the Link GMT ->
//! Etc/GMT of its `etcetera` file; and the four System V zones `backward`
//! keeps as zones of their own (EST5EDT, CST6CDT, MST7MDT, PST8PDT), read
//! as America/New_York, Chicago, Denver and Los_Angeles, which follow the
//! same US rules as those zones since 1967. Debian and Ubuntu ship
//! `backward` only in tzdata-legacy: without it, these names are missing.

pub const ZONES: [(&str, &str, &str); 140] = [
    (
        "DatelineSt",
        "Etc/GMT+12",
        "(UTC-12:00) International Date Line West",
    ),
    (
        "UtcMinus11",
        "Etc/GMT+11",
        "(UTC-11:00) Coordinated Universal Time-11",
    ),
    ("AleutianSt", "US/Aleutian", "(UTC-10:00) Aleutian Islands"),
    ("HawaiianSt", "US/Hawaii", "(UTC-10:00) Hawaii"),
    (
        "MarquesasSt",
        "Pacific/Marquesas",
        "(UTC-09:30) Marquesas Islands",
    ),
    ("AlaskanSt", "US/Alaska", "(UTC-09:00) Alaska"),
    (
        "UtcMinus09",
        "Etc/GMT+9",
        "(UTC-09:00) Coordinated Universal Time-09",
    ),
    ("YukonSt", "Canada/Yukon", "(UTC-07:00) Yukon"),
    (
        "PacificStMexico",
        "Mexico/BajaNorte",
        "(UTC-08:00) Baja California",
    ),
    (
        "UtcMinus08",
        "Etc/GMT+8",
        "(UTC-08:00) Coordinated Universal Time-08",
    ),
    (
        "PacificSt",
        "US/Pacific",
        "(UTC-08:00) Pacific Time (US & Canada)",
    ),
    ("UsMountainSt", "US/Arizona", "(UTC-07:00) Arizona"),
    (
        "MountainStMexico",
        "America/Chihuahua",
        "(UTC-07:00) Chihuahua, La Paz, Mazatlan",
    ),
    (
        "MountainSt",
        "US/Mountain",
        "(UTC-07:00) Mountain Time (US & Canada)",
    ),
    ("EasternStMexico", "America/Cancun", "(UTC-05:00) Chetumal"),
    (
        "CentralAmericaSt",
        "Etc/GMT+6",
        "(UTC-06:00) Central America",
    ),
    (
        "CentralSt",
        "US/Central",
        "(UTC-06:00) Central Time (US & Canada)",
    ),
    (
        "EasterIslandSt",
        "Pacific/Easter",
        "(UTC-06:00) Easter Island",
    ),
    (
        "CentralStMexico",
        "Mexico/General",
        "(UTC-06:00) Guadalajara, Mexico City, Monterrey",
    ),
    (
        "CanadaCentralSt",
        "Canada/Saskatchewan",
        "(UTC-06:00) Saskatchewan",
    ),
    (
        "SaPacificSt",
        "Etc/GMT+5",
        "(UTC-05:00) Bogota, Lima, Quito, Rio Branco",
    ),
    (
        "EasternSt",
        "US/Eastern",
        "(UTC-05:00) Eastern Time (US & Canada)",
    ),
    ("HaitiSt", "America/Port-au-Prince", "(UTC-05:00) Haiti"),
    ("CubaSt", "America/Havana", "(UTC-05:00) Havana"),
    (
        "UsEasternSt",
        "US/East-Indiana",
        "(UTC-05:00) Indiana (East)",
    ),
    (
        "TurksAndCaicosSt",
        "America/Grand_Turk",
        "(UTC-05:00) Turks and Caicos",
    ),
    ("VenezulaSt", "America/Caracas", "(UTC-04:00) Caracas"),
    (
        "MagallanesSt",
        "America/Punta_Arenas",
        "(UTC-03:00) Punta Arenas",
    ),
    ("ParaguaySt", "America/Asuncion", "(UTC-03:00) Asuncion"),
    (
        "AtlanticSt",
        "Canada/Atlantic",
        "(UTC-04:00) Atlantic Time (Canada)",
    ),
    ("CentralBrazilianSt", "America/Cuiaba", "(UTC-04:00) Cuiaba"),
    (
        "SaWesternSt",
        "Etc/GMT+4",
        "(UTC-04:00) Georgetown, La Paz, Manaus, San Juan",
    ),
    ("PacificSaSt", "America/Santiago", "(UTC-04:00) Santiago"),
    (
        "NewfoundlandSt",
        "Canada/Newfoundland",
        "(UTC-03:30) Newfoundland",
    ),
    ("TocantinsSt", "America/Araguaina", "(UTC-03:00) Araguaina"),
    ("ESouthAmericaSt", "Brazil/East", "(UTC-03:00) Brasilia"),
    (
        "SaEasternSt",
        "America/Cayenne",
        "(UTC-03:00) Cayenne, Fortaleza",
    ),
    (
        "ArgentinaSt",
        "America/Argentina/Buenos_Aires",
        "(UTC-03:00) City of Buenos Aires",
    ),
    ("GreenlandSt", "America/Godthab", "(UTC-02:00) Greenland"),
    (
        "MontevideoSt",
        "America/Montevideo",
        "(UTC-03:00) Montevideo",
    ),
    (
        "SaintPierreSt",
        "America/Miquelon",
        "(UTC-03:00) Saint Pierre and Miquelon",
    ),
    ("BahiaSt", "America/Bahia", "(UTC-03:00) Salvador"),
    (
        "UtcMinus02",
        "Etc/GMT+2",
        "(UTC-02:00) Coordinated Universal Time-02",
    ),
    (
        "MidAtlanticSt",
        "Atlantic/South_Georgia",
        "(UTC-02:00) Mid-Atlantic",
    ),
    ("AzoresSt", "Atlantic/Azores", "(UTC-01:00) Azores"),
    (
        "CapeVerdeSt",
        "Atlantic/Cape_Verde",
        "(UTC-01:00) Cabo Verde Is.",
    ),
    ("Utc", "Etc/UTC", "(UTC) Coordinated Universal Time"),
    (
        "GmtSt",
        "Europe/Dublin",
        "(UTC+00:00) Dublin, Edinburgh, Lisbon, London",
    ),
    (
        "GreenwichSt",
        "Africa/Monrovia",
        "(UTC+00:00) Monrovia, Reykjavik",
    ),
    ("MoroccoSt", "Africa/Casablanca", "(UTC+01:00) Casablanca"),
    (
        "WEuropeSt",
        "Europe/Amsterdam",
        "(UTC+01:00) Amsterdam, Berlin, Bern, Rome, Stockholm, Vienna",
    ),
    (
        "CentralEuropeSt",
        "Europe/Belgrade",
        "(UTC+01:00) Belgrade, Bratislava, Budapest, Ljubljana, Prague",
    ),
    (
        "RomanceSt",
        "Europe/Brussels",
        "(UTC+01:00) Brussels, Copenhagen, Madrid, Paris",
    ),
    (
        "CentralEuropeanSt",
        "Europe/Sarajevo",
        "(UTC+01:00) Sarajevo, Skopje, Warsaw, Zagreb",
    ),
    (
        "WCentralAfricaSt",
        "Africa/Lagos",
        "(UTC+01:00) West Central Africa",
    ),
    ("LibyaSt", "Africa/Tripoli", "(UTC+02:00) Tripoli"),
    ("NamibiaSt", "Africa/Windhoek", "(UTC+02:00) Windhoek"),
    ("JordanSt", "Asia/Amman", "(UTC+03:00) Amman"),
    ("GTBSt", "Europe/Athens", "(UTC+02:00) Athens, Bucharest"),
    ("MiddleEastSt", "Asia/Beirut", "(UTC+02:00) Beirut"),
    ("EgyptSt", "Africa/Cairo", "(UTC+02:00) Cairo"),
    ("EEuropeSt", "Europe/Chisinau", "(UTC+02:00) Chisinau"),
    ("SyriaSt", "Asia/Damascus", "(UTC+03:00) Damascus"),
    ("WestBankSt", "Asia/Gaza", "(UTC+02:00) Gaza, Hebron"),
    (
        "SouthAfricaSt",
        "Africa/Harare",
        "(UTC+02:00) Harare, Pretoria",
    ),
    (
        "FLESt",
        "Europe/Helsinki",
        "(UTC+02:00) Helsinki, Kyiv, Riga, Sofia, Tallinn, Vilnius",
    ),
    ("IsraelSt", "Asia/Jerusalem", "(UTC+02:00) Jerusalem"),
    ("SSudanSt", "Africa/Juba", "(UTC+02:00) Juba"),
    (
        "KaliningradSt",
        "Europe/Kaliningrad",
        "(UTC+02:00) Kaliningrad",
    ),
    ("SudanSt", "Africa/Khartoum", "(UTC+02:00) Khartoum"),
    ("TurkeySt", "Europe/Istanbul", "(UTC+03:00) Istanbul"),
    ("BelarusSt", "Europe/Minsk", "(UTC+03:00) Minsk"),
    ("ArabicSt", "Asia/Baghdad", "(UTC+03:00) Baghdad"),
    ("ArabSt", "Asia/Kuwait", "(UTC+03:00) Kuwait, Riyadh"),
    (
        "RussianSt",
        "Europe/Moscow",
        "(UTC+03:00) Moscow, St. Petersburg",
    ),
    ("EAfricaSt", "Africa/Nairobi", "(UTC+03:00) Nairobi"),
    (
        "AstrakhanSt",
        "Europe/Astrakhan",
        "(UTC+04:00) Astrakhan, Ulyanovsk",
    ),
    (
        "RussiaTimeZone3",
        "Europe/Samara",
        "(UTC+04:00) Izhevsk, Samara",
    ),
    ("SaratovSt", "Europe/Saratov", "(UTC+04:00) Saratov"),
    ("VolgogradSt", "Europe/Volgograd", "(UTC+03:00) Volgograd"),
    ("IranSt", "Asia/Tehran", "(UTC+03:30) Tehran"),
    ("ArabianSt", "Asia/Dubai", "(UTC+04:00) Abu Dhabi, Muscat"),
    ("AzerbaijanSt", "Asia/Baku", "(UTC+04:00) Baku"),
    ("MauritiusSt", "Indian/Mauritius", "(UTC+04:00) Port Louis"),
    ("GeorgianSt", "Asia/Tbilisi", "(UTC+04:00) Tbilisi"),
    ("CaucasusSt", "Asia/Yerevan", "(UTC+04:00) Yerevan"),
    ("AfghanistanSt", "Asia/Kabul", "(UTC+04:30) Kabul"),
    (
        "WestAsiaSt",
        "Asia/Ashgabat",
        "(UTC+05:00) Ashgabat, Toshkent",
    ),
    (
        "EkaterinburgSt",
        "Asia/Yekaterinburg",
        "(UTC+05:00) Ekaterinburg",
    ),
    (
        "PakistanSt",
        "Asia/Karachi",
        "(UTC+05:00) Islamabad, Karachi",
    ),
    ("QyzylordaSt", "Asia/Qyzylorda", "(UTC+05:00) Qyzylorda"),
    (
        "IndianSt",
        "Asia/Kolkata",
        "(UTC+05:30) Chennai, Kolkata, Mumbai, New Delhi",
    ),
    (
        "SriLankaSt",
        "Asia/Colombo",
        "(UTC+05:30) Sri Jayawardenepura",
    ),
    ("NepalSt", "Asia/Kathmandu", "(UTC+05:45) Kathmandu"),
    ("CentralAsiaSt", "Asia/Bishkek", "(UTC+06:00) Bishkek"),
    ("BangladeshSt", "Asia/Dhaka", "(UTC+06:00) Dhaka"),
    ("OmskSt", "Asia/Omsk", "(UTC+06:00) Omsk"),
    (
        "AltaiSt",
        "Asia/Barnaul",
        "(UTC+07:00) Barnaul, Gorno-Altaysk",
    ),
    (
        "NCentralAsiaSt",
        "Asia/Novosibirsk",
        "(UTC+07:00) Novosibirsk",
    ),
    ("TomskSt", "Asia/Tomsk", "(UTC+07:00) Tomsk"),
    ("MyanmarSt", "Asia/Yangon", "(UTC+06:30) Yangon (Rangoon)"),
    (
        "SeAsiaSt",
        "Asia/Bangkok",
        "(UTC+07:00) Bangkok, Hanoi, Jakarta",
    ),
    ("WestMongoliaSt", "Asia/Hovd", "(UTC+07:00) Hovd"),
    ("NAsiaSt", "Asia/Krasnoyarsk", "(UTC+07:00) Krasnoyarsk"),
    (
        "ChinaSt",
        "Asia/Shanghai",
        "(UTC+08:00) Beijing, Chongqing, Hong Kong, Urumqi",
    ),
    ("NorthAsiaEastSt", "Asia/Irkutsk", "(UTC+08:00) Irkutsk"),
    (
        "SingaporeSt",
        "Asia/Singapore",
        "(UTC+08:00) Kuala Lumpur, Singapore",
    ),
    ("WAustraliaSt", "Australia/Perth", "(UTC+08:00) Perth"),
    ("TaipeiSt", "Asia/Taipei", "(UTC+08:00) Taipei"),
    (
        "UlaanbaatarSt",
        "Asia/Ulaanbaatar",
        "(UTC+08:00) Ulaanbaatar",
    ),
    ("TransbaikalSt", "Asia/Chita", "(UTC+09:00) Chita"),
    ("NorthKoreaSt", "Asia/Pyongyang", "(UTC+09:00) Pyongyang"),
    ("AusCentralWestSt", "Australia/Eucla", "(UTC+08:45) Eucla"),
    ("TokyoSt", "Asia/Tokyo", "(UTC+09:00) Osaka, Sapporo, Tokyo"),
    ("KoreaSt", "Asia/Seoul", "(UTC+09:00) Seoul"),
    ("YakutskSt", "Asia/Yakutsk", "(UTC+09:00) Yakutsk"),
    (
        "CenAustraliaSt",
        "Australia/Adelaide",
        "(UTC+09:30) Adelaide",
    ),
    ("AusCentralSt", "Australia/Darwin", "(UTC+09:30) Darwin"),
    ("EAustraliaSt", "Australia/Brisbane", "(UTC+10:00) Brisbane"),
    (
        "AusEasternSt",
        "Australia/Canberra",
        "(UTC+10:00) Canberra, Melbourne, Sydney",
    ),
    (
        "WestPacificSt",
        "Pacific/Guam",
        "(UTC+10:00) Guam, Port Moresby",
    ),
    ("TasmaniaSt", "Australia/Hobart", "(UTC+10:00) Hobart"),
    (
        "VladivostokSt",
        "Asia/Vladivostok",
        "(UTC+10:00) Vladivostok",
    ),
    (
        "BougainvilleSt",
        "Pacific/Bougainville",
        "(UTC+11:00) Bougainville Island",
    ),
    ("MagadanSt", "Asia/Magadan", "(UTC+11:00) Magadan"),
    ("SakhalinSt", "Asia/Sakhalin", "(UTC+11:00) Sakhalin"),
    (
        "LordHoweSt",
        "Australia/Lord_Howe",
        "(UTC+10:30) Lord Howe Island",
    ),
    (
        "RussiaTimeZone10",
        "Asia/Srednekolymsk",
        "(UTC+11:00) Chokurdakh",
    ),
    ("NorfolkSt", "Pacific/Norfolk", "(UTC+11:00) Norfolk Island"),
    (
        "CentralPacificSt",
        "Pacific/Guadalcanal",
        "(UTC+11:00) Solomon Is., New Caledonia",
    ),
    (
        "RussiaTimeZone11",
        "Asia/Anadyr",
        "(UTC+12:00) Anadyr, Petropavlovsk-Kamchatsky",
    ),
    (
        "NewZealandSt",
        "Pacific/Auckland",
        "(UTC+12:00) Auckland, Wellington",
    ),
    (
        "UTCPlus12",
        "Etc/GMT-12",
        "(UTC+12:00) Coordinated Universal Time+12",
    ),
    ("FijiSt", "Pacific/Fiji", "(UTC+12:00) Fiji"),
    (
        "KamchatkaSt",
        "Asia/Kamchatka",
        "(UTC+12:00) Petropavlovsk-Kamchatsky - Old",
    ),
    (
        "ChathamIslandsSt",
        "Pacific/Chatham",
        "(UTC+12:45) Chatham Islands",
    ),
    (
        "UtcPlus13",
        "Etc/GMT-13",
        "(UTC+13:00) Coordinated Universal Time+13",
    ),
    ("TongaSt", "Pacific/Tongatapu", "(UTC+13:00) Nuku'alofa"),
    ("SamoaSt", "Pacific/Apia", "(UTC+13:00) Samoa"),
    (
        "LineIslandsSt",
        "Pacific/Kiritimati",
        "(UTC+14:00) Kiritimati Island",
    ),
];

/// Canonical names for the old IANA links Teams' list uses (Debian and
/// Ubuntu ship these links only in tzdata-legacy).
const LEGACY: [(&str, &str); 18] = [
    ("US/Aleutian", "America/Adak"),
    ("US/Hawaii", "Pacific/Honolulu"),
    ("US/Alaska", "America/Anchorage"),
    ("Canada/Yukon", "America/Whitehorse"),
    ("Mexico/BajaNorte", "America/Tijuana"),
    ("US/Pacific", "America/Los_Angeles"),
    ("US/Arizona", "America/Phoenix"),
    ("US/Mountain", "America/Denver"),
    ("US/Central", "America/Chicago"),
    ("Mexico/General", "America/Mexico_City"),
    ("Canada/Saskatchewan", "America/Regina"),
    ("US/Eastern", "America/New_York"),
    ("US/East-Indiana", "America/Indiana/Indianapolis"),
    ("Canada/Atlantic", "America/Halifax"),
    ("Canada/Newfoundland", "America/St_Johns"),
    ("Brazil/East", "America/Sao_Paulo"),
    ("America/Godthab", "America/Nuuk"),
    ("Australia/Canberra", "Australia/Sydney"),
];

/// The names upstream tzdata's `backward` file keeps for old and merged
/// zones ("Asia/Calcutta", "Japan", "CET", "US/Pacific", "EST5EDT"), and
/// GMT, with the zone each is read as (see the module's header).
const OLD_NAMES: [(&str, &str); 257] = [
    ("Africa/Accra", "Africa/Abidjan"),
    ("Africa/Addis_Ababa", "Africa/Nairobi"),
    ("Africa/Asmara", "Africa/Nairobi"),
    ("Africa/Asmera", "Africa/Nairobi"),
    ("Africa/Bamako", "Africa/Abidjan"),
    ("Africa/Bangui", "Africa/Lagos"),
    ("Africa/Banjul", "Africa/Abidjan"),
    ("Africa/Blantyre", "Africa/Maputo"),
    ("Africa/Brazzaville", "Africa/Lagos"),
    ("Africa/Bujumbura", "Africa/Maputo"),
    ("Africa/Conakry", "Africa/Abidjan"),
    ("Africa/Dakar", "Africa/Abidjan"),
    ("Africa/Dar_es_Salaam", "Africa/Nairobi"),
    ("Africa/Djibouti", "Africa/Nairobi"),
    ("Africa/Douala", "Africa/Lagos"),
    ("Africa/Freetown", "Africa/Abidjan"),
    ("Africa/Gaborone", "Africa/Maputo"),
    ("Africa/Harare", "Africa/Maputo"),
    ("Africa/Kampala", "Africa/Nairobi"),
    ("Africa/Kigali", "Africa/Maputo"),
    ("Africa/Kinshasa", "Africa/Lagos"),
    ("Africa/Libreville", "Africa/Lagos"),
    ("Africa/Lome", "Africa/Abidjan"),
    ("Africa/Luanda", "Africa/Lagos"),
    ("Africa/Lubumbashi", "Africa/Maputo"),
    ("Africa/Lusaka", "Africa/Maputo"),
    ("Africa/Malabo", "Africa/Lagos"),
    ("Africa/Maseru", "Africa/Johannesburg"),
    ("Africa/Mbabane", "Africa/Johannesburg"),
    ("Africa/Mogadishu", "Africa/Nairobi"),
    ("Africa/Niamey", "Africa/Lagos"),
    ("Africa/Nouakchott", "Africa/Abidjan"),
    ("Africa/Ouagadougou", "Africa/Abidjan"),
    ("Africa/Porto-Novo", "Africa/Lagos"),
    ("Africa/Timbuktu", "Africa/Abidjan"),
    ("America/Anguilla", "America/Puerto_Rico"),
    ("America/Antigua", "America/Puerto_Rico"),
    (
        "America/Argentina/ComodRivadavia",
        "America/Argentina/Catamarca",
    ),
    ("America/Aruba", "America/Puerto_Rico"),
    ("America/Atikokan", "America/Panama"),
    ("America/Atka", "America/Adak"),
    ("America/Blanc-Sablon", "America/Puerto_Rico"),
    ("America/Buenos_Aires", "America/Argentina/Buenos_Aires"),
    ("America/Catamarca", "America/Argentina/Catamarca"),
    ("America/Cayman", "America/Panama"),
    ("America/Coral_Harbour", "America/Panama"),
    ("America/Cordoba", "America/Argentina/Cordoba"),
    ("America/Creston", "America/Phoenix"),
    ("America/Curacao", "America/Puerto_Rico"),
    ("America/Dominica", "America/Puerto_Rico"),
    ("America/Ensenada", "America/Tijuana"),
    ("America/Fort_Wayne", "America/Indiana/Indianapolis"),
    ("America/Godthab", "America/Nuuk"),
    ("America/Grenada", "America/Puerto_Rico"),
    ("America/Guadeloupe", "America/Puerto_Rico"),
    ("America/Indianapolis", "America/Indiana/Indianapolis"),
    ("America/Jujuy", "America/Argentina/Jujuy"),
    ("America/Knox_IN", "America/Indiana/Knox"),
    ("America/Kralendijk", "America/Puerto_Rico"),
    ("America/Louisville", "America/Kentucky/Louisville"),
    ("America/Lower_Princes", "America/Puerto_Rico"),
    ("America/Marigot", "America/Puerto_Rico"),
    ("America/Mendoza", "America/Argentina/Mendoza"),
    ("America/Montreal", "America/Toronto"),
    ("America/Montserrat", "America/Puerto_Rico"),
    ("America/Nassau", "America/Toronto"),
    ("America/Nipigon", "America/Toronto"),
    ("America/Pangnirtung", "America/Iqaluit"),
    ("America/Port_of_Spain", "America/Puerto_Rico"),
    ("America/Porto_Acre", "America/Rio_Branco"),
    ("America/Rainy_River", "America/Winnipeg"),
    ("America/Rosario", "America/Argentina/Cordoba"),
    ("America/Santa_Isabel", "America/Tijuana"),
    ("America/Shiprock", "America/Denver"),
    ("America/St_Barthelemy", "America/Puerto_Rico"),
    ("America/St_Kitts", "America/Puerto_Rico"),
    ("America/St_Lucia", "America/Puerto_Rico"),
    ("America/St_Thomas", "America/Puerto_Rico"),
    ("America/St_Vincent", "America/Puerto_Rico"),
    ("America/Thunder_Bay", "America/Toronto"),
    ("America/Tortola", "America/Puerto_Rico"),
    ("America/Virgin", "America/Puerto_Rico"),
    ("America/Yellowknife", "America/Edmonton"),
    ("Antarctica/DumontDUrville", "Pacific/Port_Moresby"),
    ("Antarctica/McMurdo", "Pacific/Auckland"),
    ("Antarctica/South_Pole", "Pacific/Auckland"),
    ("Antarctica/Syowa", "Asia/Riyadh"),
    ("Arctic/Longyearbyen", "Europe/Berlin"),
    ("Asia/Aden", "Asia/Riyadh"),
    ("Asia/Ashkhabad", "Asia/Ashgabat"),
    ("Asia/Bahrain", "Asia/Qatar"),
    ("Asia/Brunei", "Asia/Kuching"),
    ("Asia/Calcutta", "Asia/Kolkata"),
    ("Asia/Choibalsan", "Asia/Ulaanbaatar"),
    ("Asia/Chongqing", "Asia/Shanghai"),
    ("Asia/Chungking", "Asia/Shanghai"),
    ("Asia/Dacca", "Asia/Dhaka"),
    ("Asia/Harbin", "Asia/Shanghai"),
    ("Asia/Istanbul", "Europe/Istanbul"),
    ("Asia/Kashgar", "Asia/Urumqi"),
    ("Asia/Katmandu", "Asia/Kathmandu"),
    ("Asia/Kuala_Lumpur", "Asia/Singapore"),
    ("Asia/Kuwait", "Asia/Riyadh"),
    ("Asia/Macao", "Asia/Macau"),
    ("Asia/Muscat", "Asia/Dubai"),
    ("Asia/Phnom_Penh", "Asia/Bangkok"),
    ("Asia/Rangoon", "Asia/Yangon"),
    ("Asia/Saigon", "Asia/Ho_Chi_Minh"),
    ("Asia/Tel_Aviv", "Asia/Jerusalem"),
    ("Asia/Thimbu", "Asia/Thimphu"),
    ("Asia/Ujung_Pandang", "Asia/Makassar"),
    ("Asia/Ulan_Bator", "Asia/Ulaanbaatar"),
    ("Asia/Vientiane", "Asia/Bangkok"),
    ("Atlantic/Faeroe", "Atlantic/Faroe"),
    ("Atlantic/Jan_Mayen", "Europe/Berlin"),
    ("Atlantic/Reykjavik", "Africa/Abidjan"),
    ("Atlantic/St_Helena", "Africa/Abidjan"),
    ("Australia/ACT", "Australia/Sydney"),
    ("Australia/Canberra", "Australia/Sydney"),
    ("Australia/Currie", "Australia/Hobart"),
    ("Australia/LHI", "Australia/Lord_Howe"),
    ("Australia/NSW", "Australia/Sydney"),
    ("Australia/North", "Australia/Darwin"),
    ("Australia/Queensland", "Australia/Brisbane"),
    ("Australia/South", "Australia/Adelaide"),
    ("Australia/Tasmania", "Australia/Hobart"),
    ("Australia/Victoria", "Australia/Melbourne"),
    ("Australia/West", "Australia/Perth"),
    ("Australia/Yancowinna", "Australia/Broken_Hill"),
    ("Brazil/Acre", "America/Rio_Branco"),
    ("Brazil/DeNoronha", "America/Noronha"),
    ("Brazil/East", "America/Sao_Paulo"),
    ("Brazil/West", "America/Manaus"),
    ("CET", "Europe/Brussels"),
    ("CST6CDT", "America/Chicago"),
    ("Canada/Atlantic", "America/Halifax"),
    ("Canada/Central", "America/Winnipeg"),
    ("Canada/Eastern", "America/Toronto"),
    ("Canada/Mountain", "America/Edmonton"),
    ("Canada/Newfoundland", "America/St_Johns"),
    ("Canada/Pacific", "America/Vancouver"),
    ("Canada/Saskatchewan", "America/Regina"),
    ("Canada/Yukon", "America/Whitehorse"),
    ("Chile/Continental", "America/Santiago"),
    ("Chile/EasterIsland", "Pacific/Easter"),
    ("Cuba", "America/Havana"),
    ("EET", "Europe/Athens"),
    ("EST", "America/Panama"),
    ("EST5EDT", "America/New_York"),
    ("Egypt", "Africa/Cairo"),
    ("Eire", "Europe/Dublin"),
    ("Etc/GMT+0", "Etc/GMT"),
    ("Etc/GMT-0", "Etc/GMT"),
    ("Etc/GMT0", "Etc/GMT"),
    ("Etc/Greenwich", "Etc/GMT"),
    ("Etc/UCT", "Etc/UTC"),
    ("Etc/Universal", "Etc/UTC"),
    ("Etc/Zulu", "Etc/UTC"),
    ("Europe/Amsterdam", "Europe/Brussels"),
    ("Europe/Belfast", "Europe/London"),
    ("Europe/Bratislava", "Europe/Prague"),
    ("Europe/Busingen", "Europe/Zurich"),
    ("Europe/Copenhagen", "Europe/Berlin"),
    ("Europe/Guernsey", "Europe/London"),
    ("Europe/Isle_of_Man", "Europe/London"),
    ("Europe/Jersey", "Europe/London"),
    ("Europe/Kiev", "Europe/Kyiv"),
    ("Europe/Ljubljana", "Europe/Belgrade"),
    ("Europe/Luxembourg", "Europe/Brussels"),
    ("Europe/Mariehamn", "Europe/Helsinki"),
    ("Europe/Monaco", "Europe/Paris"),
    ("Europe/Nicosia", "Asia/Nicosia"),
    ("Europe/Oslo", "Europe/Berlin"),
    ("Europe/Podgorica", "Europe/Belgrade"),
    ("Europe/San_Marino", "Europe/Rome"),
    ("Europe/Sarajevo", "Europe/Belgrade"),
    ("Europe/Skopje", "Europe/Belgrade"),
    ("Europe/Stockholm", "Europe/Berlin"),
    ("Europe/Tiraspol", "Europe/Chisinau"),
    ("Europe/Uzhgorod", "Europe/Kyiv"),
    ("Europe/Vaduz", "Europe/Zurich"),
    ("Europe/Vatican", "Europe/Rome"),
    ("Europe/Zagreb", "Europe/Belgrade"),
    ("Europe/Zaporozhye", "Europe/Kyiv"),
    ("GB", "Europe/London"),
    ("GB-Eire", "Europe/London"),
    ("GMT", "Etc/GMT"),
    ("GMT+0", "Etc/GMT"),
    ("GMT-0", "Etc/GMT"),
    ("GMT0", "Etc/GMT"),
    ("Greenwich", "Etc/GMT"),
    ("HST", "Pacific/Honolulu"),
    ("Hongkong", "Asia/Hong_Kong"),
    ("Iceland", "Africa/Abidjan"),
    ("Indian/Antananarivo", "Africa/Nairobi"),
    ("Indian/Christmas", "Asia/Bangkok"),
    ("Indian/Cocos", "Asia/Yangon"),
    ("Indian/Comoro", "Africa/Nairobi"),
    ("Indian/Kerguelen", "Indian/Maldives"),
    ("Indian/Mahe", "Asia/Dubai"),
    ("Indian/Mayotte", "Africa/Nairobi"),
    ("Indian/Reunion", "Asia/Dubai"),
    ("Iran", "Asia/Tehran"),
    ("Israel", "Asia/Jerusalem"),
    ("Jamaica", "America/Jamaica"),
    ("Japan", "Asia/Tokyo"),
    ("Kwajalein", "Pacific/Kwajalein"),
    ("Libya", "Africa/Tripoli"),
    ("MET", "Europe/Brussels"),
    ("MST", "America/Phoenix"),
    ("MST7MDT", "America/Denver"),
    ("Mexico/BajaNorte", "America/Tijuana"),
    ("Mexico/BajaSur", "America/Mazatlan"),
    ("Mexico/General", "America/Mexico_City"),
    ("NZ", "Pacific/Auckland"),
    ("NZ-CHAT", "Pacific/Chatham"),
    ("Navajo", "America/Denver"),
    ("PRC", "Asia/Shanghai"),
    ("PST8PDT", "America/Los_Angeles"),
    ("Pacific/Chuuk", "Pacific/Port_Moresby"),
    ("Pacific/Enderbury", "Pacific/Kanton"),
    ("Pacific/Funafuti", "Pacific/Tarawa"),
    ("Pacific/Johnston", "Pacific/Honolulu"),
    ("Pacific/Majuro", "Pacific/Tarawa"),
    ("Pacific/Midway", "Pacific/Pago_Pago"),
    ("Pacific/Pohnpei", "Pacific/Guadalcanal"),
    ("Pacific/Ponape", "Pacific/Guadalcanal"),
    ("Pacific/Saipan", "Pacific/Guam"),
    ("Pacific/Samoa", "Pacific/Pago_Pago"),
    ("Pacific/Truk", "Pacific/Port_Moresby"),
    ("Pacific/Wake", "Pacific/Tarawa"),
    ("Pacific/Wallis", "Pacific/Tarawa"),
    ("Pacific/Yap", "Pacific/Port_Moresby"),
    ("Poland", "Europe/Warsaw"),
    ("Portugal", "Europe/Lisbon"),
    ("ROC", "Asia/Taipei"),
    ("ROK", "Asia/Seoul"),
    ("Singapore", "Asia/Singapore"),
    ("Turkey", "Europe/Istanbul"),
    ("UCT", "Etc/UTC"),
    ("US/Alaska", "America/Anchorage"),
    ("US/Aleutian", "America/Adak"),
    ("US/Arizona", "America/Phoenix"),
    ("US/Central", "America/Chicago"),
    ("US/East-Indiana", "America/Indiana/Indianapolis"),
    ("US/Eastern", "America/New_York"),
    ("US/Hawaii", "Pacific/Honolulu"),
    ("US/Indiana-Starke", "America/Indiana/Knox"),
    ("US/Michigan", "America/Detroit"),
    ("US/Mountain", "America/Denver"),
    ("US/Pacific", "America/Los_Angeles"),
    ("US/Samoa", "Pacific/Pago_Pago"),
    ("UTC", "Etc/UTC"),
    ("Universal", "Etc/UTC"),
    ("W-SU", "Europe/Moscow"),
    ("WET", "Europe/Lisbon"),
    ("Zulu", "Etc/UTC"),
];

/// A zone by its IANA name, or, where this system's tzdata lacks the name,
/// by the zone tzdata links it to.
fn iana_zone(name: &str) -> Option<jiff::tz::TimeZone> {
    jiff::tz::TimeZone::get(name).ok().or_else(|| {
        let (_, now) = OLD_NAMES.iter().chain(&LEGACY).find(|l| l.0 == name)?;
        jiff::tz::TimeZone::get(now).ok()
    })
}

/// Zones Windows (CLDR's windowsZones) files under a key other than the
/// first one in Teams' list that keeps the same time: the key it names.
const ALIASES: [(&str, &[&str]); 25] = [
    (
        "PacificSt",
        &["America/Los_Angeles", "America/Vancouver", "PST8PDT"],
    ),
    (
        "UsMountainSt",
        &[
            "America/Phoenix",
            "America/Creston",
            "America/Hermosillo",
            "America/Dawson_Creek",
            "America/Fort_Nelson",
            "MST",
        ],
    ),
    (
        "CentralStMexico",
        &[
            "America/Mexico_City",
            "America/Monterrey",
            "America/Merida",
            "America/Bahia_Banderas",
        ],
    ),
    (
        "SaPacificSt",
        &[
            "America/Bogota",
            "America/Lima",
            "America/Guayaquil",
            "America/Rio_Branco",
            "America/Eirunepe",
            "America/Panama",
            "America/Jamaica",
            "America/Cayman",
            "America/Atikokan",
            "America/Coral_Harbour",
        ],
    ),
    ("CentralBrazilianSt", &["America/Campo_Grande"]),
    (
        "SaEasternSt",
        &[
            "America/Belem",
            "America/Fortaleza",
            "America/Recife",
            "America/Maceio",
            "America/Santarem",
            "America/Paramaribo",
            "Antarctica/Rothera",
            "Atlantic/Stanley",
        ],
    ),
    (
        "GreenwichSt",
        &[
            "Atlantic/Reykjavik",
            "Atlantic/St_Helena",
            "Africa/Abidjan",
            "Africa/Accra",
            "Africa/Bamako",
            "Africa/Banjul",
            "Africa/Bissau",
            "Africa/Conakry",
            "Africa/Dakar",
            "Africa/Freetown",
            "Africa/Lome",
            "Africa/Nouakchott",
            "Africa/Ouagadougou",
            "Africa/Sao_Tome",
        ],
    ),
    (
        "GmtSt",
        &[
            "Europe/London",
            "Europe/Lisbon",
            "Europe/Guernsey",
            "Europe/Isle_of_Man",
            "Europe/Jersey",
            "Atlantic/Canary",
            "Atlantic/Faroe",
            "Atlantic/Madeira",
            "WET",
        ],
    ),
    (
        "RomanceSt",
        &[
            "Europe/Paris",
            "Europe/Brussels",
            "Europe/Madrid",
            "Europe/Copenhagen",
            "Africa/Ceuta",
        ],
    ),
    (
        "CentralEuropeSt",
        &[
            "Europe/Belgrade",
            "Europe/Bratislava",
            "Europe/Budapest",
            "Europe/Ljubljana",
            "Europe/Prague",
            "Europe/Podgorica",
            "Europe/Tirane",
        ],
    ),
    (
        "CentralEuropeanSt",
        &[
            "Europe/Sarajevo",
            "Europe/Skopje",
            "Europe/Warsaw",
            "Europe/Zagreb",
        ],
    ),
    (
        "FLESt",
        &[
            "Europe/Kyiv",
            "Europe/Kiev",
            "Europe/Riga",
            "Europe/Sofia",
            "Europe/Tallinn",
            "Europe/Vilnius",
            "Europe/Mariehamn",
            "Europe/Uzhgorod",
            "Europe/Zaporozhye",
        ],
    ),
    (
        "SouthAfricaSt",
        &[
            "Africa/Johannesburg",
            "Africa/Maputo",
            "Africa/Lusaka",
            "Africa/Lubumbashi",
            "Africa/Gaborone",
            "Africa/Blantyre",
            "Africa/Bujumbura",
            "Africa/Kigali",
            "Africa/Maseru",
            "Africa/Mbabane",
        ],
    ),
    (
        "ArabSt",
        &["Asia/Riyadh", "Asia/Aden", "Asia/Bahrain", "Asia/Qatar"],
    ),
    (
        "EAfricaSt",
        &[
            "Africa/Addis_Ababa",
            "Africa/Asmara",
            "Africa/Dar_es_Salaam",
            "Africa/Djibouti",
            "Africa/Kampala",
            "Africa/Mogadishu",
            "Indian/Antananarivo",
            "Indian/Comoro",
            "Indian/Mayotte",
            "Antarctica/Syowa",
        ],
    ),
    ("RussianSt", &["Europe/Simferopol", "Europe/Kirov"]),
    ("ArabianSt", &["Asia/Muscat", "Etc/GMT-4"]),
    ("MauritiusSt", &["Indian/Reunion", "Indian/Mahe"]),
    ("IndianSt", &["Asia/Calcutta"]),
    (
        "SeAsiaSt",
        &[
            "Asia/Jakarta",
            "Asia/Ho_Chi_Minh",
            "Asia/Saigon",
            "Asia/Phnom_Penh",
            "Asia/Vientiane",
            "Asia/Pontianak",
            "Indian/Christmas",
            "Antarctica/Davis",
            "Etc/GMT-7",
        ],
    ),
    (
        "SingaporeSt",
        &[
            "Asia/Kuala_Lumpur",
            "Asia/Kuching",
            "Asia/Manila",
            "Asia/Makassar",
            "Asia/Brunei",
            "Etc/GMT-8",
        ],
    ),
    (
        "TokyoSt",
        &["Asia/Jayapura", "Asia/Dili", "Pacific/Palau", "Etc/GMT-9"],
    ),
    (
        "WestPacificSt",
        &[
            "Pacific/Guam",
            "Pacific/Port_Moresby",
            "Pacific/Saipan",
            "Pacific/Chuuk",
            "Antarctica/DumontDUrville",
            "Etc/GMT-10",
        ],
    ),
    (
        "CentralPacificSt",
        &[
            "Pacific/Noumea",
            "Pacific/Pohnpei",
            "Pacific/Kosrae",
            "Pacific/Efate",
            "Antarctica/Macquarie",
            "Etc/GMT-11",
        ],
    ),
    (
        "Utc",
        &[
            "UTC",
            "Etc/GMT",
            "Etc/UCT",
            "Etc/Universal",
            "Etc/Zulu",
            "GMT",
            "UCT",
            "Universal",
            "Zulu",
        ],
    ),
];

/// Teams' key for an IANA zone ("Europe/Berlin" -> "WEuropeSt"), always
/// one of [`ZONES`]: the zone itself in the list, Windows' choice for it,
/// else the first zone in the list that keeps the same time (preferring
/// a "Coordinated Universal Time" one, as Windows does for zones without
/// daylight saving), else one with the same standard offset, else "Utc".
pub fn key_for_iana(iana: &str) -> &'static str {
    let iana = iana.trim();
    if let Some(z) = ZONES.iter().find(|z| z.1 == iana) {
        return z.0;
    }
    if let Some((k, _)) = ALIASES.iter().find(|(_, names)| names.contains(&iana)) {
        return k;
    }
    if let Some(z) = ZONES.iter().find(|z| canonical(z.1) == iana) {
        return z.0;
    }
    // (An old or merged name: the zone tzdata links it to, by that name.)
    if let Some((_, now)) = OLD_NAMES.iter().find(|l| l.0 == iana) {
        return key_for_iana(now);
    }
    if iana.starts_with("America/Argentina/") {
        return "ArgentinaSt";
    }
    let Some(tz) = iana_zone(iana) else {
        return "Utc";
    };
    keeps_same_time(&tz).unwrap_or("Utc")
}

/// The IANA name jiff knows for a zone of [`ZONES`].
fn canonical(iana: &str) -> &str {
    LEGACY
        .iter()
        .find(|l| l.0 == iana)
        .map(|l| l.1)
        .unwrap_or(iana)
}

/// A zone of Teams' list by its key ("PacificSt").
pub fn zone_for_key(key: &str) -> Option<jiff::tz::TimeZone> {
    let z = ZONES.iter().find(|z| z.0 == key)?;
    iana_zone(canonical(z.1)).or_else(|| iana_zone(z.1))
}

/// Teams' key for a Windows zone name ("W. Europe Standard Time",
/// "tzone://Microsoft/Utc"), or for a key already ("WEuropeSt").
pub fn key_for_windows(name: &str) -> Option<&'static str> {
    let name = name.trim();
    let name = name.strip_prefix("tzone://Microsoft/").unwrap_or(name);
    let special = match name {
        "UTC" | "Utc" | "Coordinated Universal Time" => Some("Utc"),
        "India Standard Time" => Some("IndianSt"),
        "Venezuela Standard Time" => Some("VenezulaSt"),
        "W. Mongolia Standard Time" => Some("WestMongoliaSt"),
        "North Asia Standard Time" => Some("NAsiaSt"),
        "Aus Central W. Standard Time" => Some("AusCentralWestSt"),
        "South Sudan Standard Time" => Some("SSudanSt"),
        "Mexico Standard Time" => Some("CentralStMexico"),
        "Mexico Standard Time 2" => Some("MountainStMexico"),
        _ => None,
    };
    if special.is_some() {
        return special;
    }
    let norm = |s: &str| {
        // ("UTC-11" -> "utcminus11", as Teams' "UtcMinus11".)
        let s = if s.to_ascii_uppercase().starts_with("UTC") {
            s.replace('-', "Minus").replace('+', "Plus")
        } else {
            s.to_string()
        };
        s.replace("Standard Time", "St")
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase()
    };
    let want = norm(name);
    ZONES.iter().find(|z| norm(z.0) == want).map(|z| z.0)
}

/// A zone by any name an event carries for it: IANA ("Europe/Berlin"),
/// Windows ("W. Europe Standard Time") or Teams' key ("WEuropeSt"). None
/// for a custom zone or a name nothing knows.
pub fn zone_named(name: &str) -> Option<jiff::tz::TimeZone> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    if name.contains('/')
        && !name.starts_with("tzone:")
        && let Some(tz) = iana_zone(name)
    {
        return Some(tz);
    }
    if let Some(k) = key_for_windows(name) {
        return zone_for_key(k);
    }
    iana_zone(name)
}

/// Windows' time zone ids, the names Graph's dateTimeTimeZone takes:
/// CLDR's windowsZones list as jiff 1.0.3 carries it
/// (src/tz/system/windows/windows_zones.rs, Unlicense OR MIT), and the two
/// older ids Teams' list still has (Kamchatka, Mid-Atlantic).
const WINDOWS_IDS: [&str; 144] = [
    "Afghanistan Standard Time",
    "Alaskan Standard Time",
    "Alberta Standard Time",
    "Aleutian Standard Time",
    "Altai Standard Time",
    "Arab Standard Time",
    "Arabian Standard Time",
    "Arabic Standard Time",
    "Argentina Standard Time",
    "Astrakhan Standard Time",
    "Atlantic Standard Time",
    "AUS Central Standard Time",
    "Aus Central W. Standard Time",
    "AUS Eastern Standard Time",
    "Azerbaijan Standard Time",
    "Azores Standard Time",
    "Bahia Standard Time",
    "Bangladesh Standard Time",
    "Belarus Standard Time",
    "Bougainville Standard Time",
    "British Columbia Standard Time",
    "Canada Central Standard Time",
    "Cape Verde Standard Time",
    "Caucasus Standard Time",
    "Cen. Australia Standard Time",
    "Central America Standard Time",
    "Central Asia Standard Time",
    "Central Brazilian Standard Time",
    "Central Europe Standard Time",
    "Central European Standard Time",
    "Central Pacific Standard Time",
    "Central Standard Time",
    "Central Standard Time (Mexico)",
    "Chatham Islands Standard Time",
    "China Standard Time",
    "Cuba Standard Time",
    "Dateline Standard Time",
    "E. Africa Standard Time",
    "E. Australia Standard Time",
    "E. Europe Standard Time",
    "E. South America Standard Time",
    "Easter Island Standard Time",
    "Eastern Standard Time",
    "Eastern Standard Time (Mexico)",
    "Egypt Standard Time",
    "Ekaterinburg Standard Time",
    "Fiji Standard Time",
    "FLE Standard Time",
    "Georgian Standard Time",
    "GMT Standard Time",
    "Greenland Standard Time",
    "Greenwich Standard Time",
    "GTB Standard Time",
    "Haiti Standard Time",
    "Hawaiian Standard Time",
    "India Standard Time",
    "Iran Standard Time",
    "Israel Standard Time",
    "Jordan Standard Time",
    "Kaliningrad Standard Time",
    "Korea Standard Time",
    "Libya Standard Time",
    "Line Islands Standard Time",
    "Lord Howe Standard Time",
    "Magadan Standard Time",
    "Magallanes Standard Time",
    "Manitoba Standard Time",
    "Marquesas Standard Time",
    "Mauritius Standard Time",
    "Middle East Standard Time",
    "Montevideo Standard Time",
    "Morocco Standard Time",
    "Mountain Standard Time",
    "Mountain Standard Time (Mexico)",
    "Myanmar Standard Time",
    "N. Central Asia Standard Time",
    "Namibia Standard Time",
    "Nepal Standard Time",
    "New Zealand Standard Time",
    "Newfoundland Standard Time",
    "Norfolk Standard Time",
    "North Asia East Standard Time",
    "North Asia Standard Time",
    "North Korea Standard Time",
    "Omsk Standard Time",
    "Pacific SA Standard Time",
    "Pacific Standard Time",
    "Pacific Standard Time (Mexico)",
    "Pakistan Standard Time",
    "Paraguay Standard Time",
    "Qyzylorda Standard Time",
    "Romance Standard Time",
    "Russia Time Zone 10",
    "Russia Time Zone 11",
    "Russia Time Zone 3",
    "Russian Standard Time",
    "SA Eastern Standard Time",
    "SA Pacific Standard Time",
    "SA Western Standard Time",
    "Saint Pierre Standard Time",
    "Sakhalin Standard Time",
    "Samoa Standard Time",
    "Sao Tome Standard Time",
    "Saratov Standard Time",
    "SE Asia Standard Time",
    "Singapore Standard Time",
    "South Africa Standard Time",
    "South Sudan Standard Time",
    "Sri Lanka Standard Time",
    "Sudan Standard Time",
    "Syria Standard Time",
    "Taipei Standard Time",
    "Tasmania Standard Time",
    "Tocantins Standard Time",
    "Tokyo Standard Time",
    "Tomsk Standard Time",
    "Tonga Standard Time",
    "Transbaikal Standard Time",
    "Turkey Standard Time",
    "Turks And Caicos Standard Time",
    "Ulaanbaatar Standard Time",
    "US Eastern Standard Time",
    "US Mountain Standard Time",
    "UTC",
    "UTC+12",
    "UTC+13",
    "UTC-02",
    "UTC-08",
    "UTC-09",
    "UTC-11",
    "Venezuela Standard Time",
    "Vladivostok Standard Time",
    "Volgograd Standard Time",
    "W. Australia Standard Time",
    "W. Central Africa Standard Time",
    "W. Europe Standard Time",
    "W. Mongolia Standard Time",
    "West Asia Standard Time",
    "West Bank Standard Time",
    "West Pacific Standard Time",
    "Yakutsk Standard Time",
    "Yukon Standard Time",
    "Kamchatka Standard Time",
    "Mid-Atlantic Standard Time",
];

/// The Windows id Graph takes for a zone named any way [`zone_named`]
/// reads (IANA, Windows or Teams' key): the id of that zone in Teams'
/// list, checked to keep the same time. None for a name nothing knows or
/// a zone without such an id, never UTC in its place.
pub fn windows_id(name: &str) -> Option<&'static str> {
    let name = name.trim();
    let tz = zone_named(name)?;
    // (Any other name zone_named reads is an IANA one, with a slash or
    // without: "Asia/Tokyo", "Japan", "CET", "GMT".)
    let key = key_for_windows(name).unwrap_or_else(|| key_for_iana(name));
    let id = WINDOWS_IDS
        .iter()
        .copied()
        .find(|w| key_for_windows(w) == Some(key))?;
    // (key_for_iana's last resort is "Utc" or a zone with the same
    // standard offset: only a zone with the same offsets all year counts.)
    let theirs = zone_named(id)?;
    let year = crate::clock::local_now().year();
    let same = (0..8i16).all(|q| {
        jiff::civil::date(year + q / 4, (q % 4) as i8 * 3 + 1, 15)
            .at(12, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .is_ok_and(|t| tz.to_offset(t.timestamp()) == theirs.to_offset(t.timestamp()))
    });
    same.then_some(id)
}

/// Teams' key for a zone named any way [`windows_id`] reads, checked the
/// same way: the middle tier's name for it.
pub fn teams_key(name: &str) -> Option<&'static str> {
    windows_id(name).and_then(key_for_windows)
}

/// The zones of [`ZONES`] that jiff can read, in order.
fn listed() -> &'static [(&'static str, jiff::tz::TimeZone)] {
    static LISTED: std::sync::OnceLock<Vec<(&'static str, jiff::tz::TimeZone)>> =
        std::sync::OnceLock::new();
    LISTED.get_or_init(|| {
        ZONES
            .iter()
            .filter_map(|z| zone_for_key(z.0).map(|tz| (z.0, tz)))
            .collect()
    })
}

/// The first key of Teams' list whose zone keeps the same time as `tz`
/// (the same offsets and changes from the start of last year for four
/// years), preferring a "Coordinated Universal Time" one; else the first
/// with this year's winter and summer offsets; else the first with the
/// same standard (lower) offset this year.
fn keeps_same_time(tz: &jiff::tz::TimeZone) -> Option<&'static str> {
    let year = crate::clock::local_now().year();
    let at = |y: i16, m: i8, d: i8| {
        jiff::civil::date(y, m, d)
            .at(12, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .ok()
            .map(|z| z.timestamp())
    };
    let (jan, jul) = (at(year, 1, 15)?, at(year, 7, 15)?);
    let (first, last) = (at(year - 1, 1, 1)?, at(year + 3, 1, 1)?);
    let probe = |z: &jiff::tz::TimeZone| (z.to_offset(jan), z.to_offset(jul));
    let mine = probe(tz);
    // The offset at `first` and each change of it until `last`.
    let changes = |z: &jiff::tz::TimeZone| {
        let mut now = z.to_offset(first);
        let mut out = vec![(first, now)];
        for t in z.following(first) {
            if t.timestamp() > last {
                break;
            }
            if t.offset() != now {
                now = t.offset();
                out.push((t.timestamp(), now));
            }
        }
        out
    };
    let ours = changes(tz);
    let same = |z: &jiff::tz::TimeZone| probe(z) == mine && changes(z) == ours;
    let matching: Vec<&'static str> = listed()
        .iter()
        .filter(|(_, z)| same(z))
        .map(|(k, _)| *k)
        .collect();
    let etc = |k: &&&str| ZONES.iter().any(|z| z.0 == **k && z.1.starts_with("Etc/"));
    if let Some(k) = matching.iter().find(etc).or(matching.first()) {
        return Some(*k);
    }
    // (A zone whose rules change soon, as Alberta's in 2026: this year's
    // winter and summer offsets.)
    if let Some((k, _)) = listed().iter().find(|(_, z)| probe(z) == mine) {
        return Some(*k);
    }
    let standard = mine.0.min(mine.1);
    listed()
        .iter()
        .find(|(_, z)| {
            let (a, b) = probe(z);
            a.min(b) == standard
        })
        .map(|(k, _)| *k)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn listed_key(k: &str) -> bool {
        ZONES.iter().any(|z| z.0 == k)
    }

    /// The zones OST named by Windows name before (search::windows_zone)
    /// land on the keys Teams' list has: eight of them missed it
    /// ("GMTSt", "W.EuropeSt", "IndiaSt", "AUSEasternSt",
    /// "W.AustraliaSt", "E.SouthAmericaSt", "USMountainSt", "UTC").
    #[test]
    fn known_zones_map_to_teams_keys() {
        for (iana, key) in [
            ("America/Los_Angeles", "PacificSt"),
            ("America/Vancouver", "PacificSt"),
            ("America/Tijuana", "PacificStMexico"),
            ("America/Denver", "MountainSt"),
            ("America/Edmonton", "MountainSt"),
            ("America/Boise", "MountainSt"),
            ("America/Phoenix", "UsMountainSt"),
            ("America/Chicago", "CentralSt"),
            ("America/Winnipeg", "CentralSt"),
            ("America/Mexico_City", "CentralStMexico"),
            ("America/New_York", "EasternSt"),
            ("America/Toronto", "EasternSt"),
            ("America/Detroit", "EasternSt"),
            ("America/Anchorage", "AlaskanSt"),
            ("Pacific/Honolulu", "HawaiianSt"),
            ("America/Halifax", "AtlanticSt"),
            ("America/Sao_Paulo", "ESouthAmericaSt"),
            ("America/Bogota", "SaPacificSt"),
            ("America/Argentina/Cordoba", "ArgentinaSt"),
            ("Europe/London", "GmtSt"),
            ("Europe/Dublin", "GmtSt"),
            ("Europe/Lisbon", "GmtSt"),
            ("Europe/Berlin", "WEuropeSt"),
            ("Europe/Amsterdam", "WEuropeSt"),
            ("Europe/Rome", "WEuropeSt"),
            ("Europe/Stockholm", "WEuropeSt"),
            ("Europe/Vienna", "WEuropeSt"),
            ("Europe/Zurich", "WEuropeSt"),
            ("Europe/Oslo", "WEuropeSt"),
            ("Europe/Paris", "RomanceSt"),
            ("Europe/Madrid", "RomanceSt"),
            ("Europe/Prague", "CentralEuropeSt"),
            ("Europe/Warsaw", "CentralEuropeanSt"),
            ("Europe/Helsinki", "FLESt"),
            ("Europe/Kyiv", "FLESt"),
            ("Europe/Athens", "GTBSt"),
            ("Europe/Bucharest", "GTBSt"),
            ("Europe/Istanbul", "TurkeySt"),
            ("Europe/Moscow", "RussianSt"),
            ("Asia/Dubai", "ArabianSt"),
            ("Asia/Kolkata", "IndianSt"),
            ("Asia/Calcutta", "IndianSt"),
            ("Asia/Shanghai", "ChinaSt"),
            ("Asia/Hong_Kong", "ChinaSt"),
            ("Asia/Singapore", "SingaporeSt"),
            ("Asia/Tokyo", "TokyoSt"),
            ("Asia/Seoul", "KoreaSt"),
            ("Australia/Sydney", "AusEasternSt"),
            ("Australia/Melbourne", "AusEasternSt"),
            ("Australia/Perth", "WAustraliaSt"),
            ("Pacific/Auckland", "NewZealandSt"),
            ("UTC", "Utc"),
            ("Etc/UTC", "Utc"),
            ("Etc/GMT+5", "SaPacificSt"),
        ] {
            assert_eq!(key_for_iana(iana), key, "{iana}");
        }
    }

    /// Every zone the system knows maps to a key of Teams' list, and,
    /// where the list has a zone that keeps the same time, to one that
    /// does (today's offset, winter's and summer's).
    #[test]
    fn every_zone_maps_to_a_listed_key() {
        let names: Vec<String> = jiff::tz::db().available().map(|n| n.to_string()).collect();
        assert!(names.len() > 300, "the system's zone list");
        let year = crate::clock::local_now().year();
        let at = |m: i8| {
            jiff::civil::date(year, m, 15)
                .at(12, 0, 0, 0)
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .unwrap()
                .timestamp()
        };
        let mut same_time = 0;
        for name in &names {
            let key = key_for_iana(name);
            assert!(listed_key(key), "{name} -> {key}");
            let (Ok(tz), Some(kz)) = (jiff::tz::TimeZone::get(name), zone_for_key(key)) else {
                continue;
            };
            if [1, 7]
                .iter()
                .all(|m| tz.to_offset(at(*m)) == kz.to_offset(at(*m)))
            {
                same_time += 1;
            }
        }
        // (Only a few zones keep a time no zone of the list keeps.)
        assert!(
            same_time * 100 / names.len() >= 95,
            "{same_time} of {}",
            names.len()
        );
        assert_eq!(key_for_iana("Not/A_Zone"), "Utc");
    }

    /// Every key of the list reads as a zone, the old links among them
    /// too (Ubuntu ships those only in tzdata-legacy).
    #[test]
    fn every_listed_key_reads_as_a_zone() {
        for z in ZONES {
            assert!(zone_for_key(z.0).is_some(), "{}", z.0);
        }
    }

    #[test]
    fn windows_names_map_to_teams_keys() {
        for (name, key) in [
            ("Pacific Standard Time", "PacificSt"),
            ("GMT Standard Time", "GmtSt"),
            ("W. Europe Standard Time", "WEuropeSt"),
            ("India Standard Time", "IndianSt"),
            ("AUS Eastern Standard Time", "AusEasternSt"),
            ("W. Australia Standard Time", "WAustraliaSt"),
            ("E. South America Standard Time", "ESouthAmericaSt"),
            ("US Mountain Standard Time", "UsMountainSt"),
            ("UTC", "Utc"),
            ("tzone://Microsoft/Utc", "Utc"),
            ("UTC-11", "UtcMinus11"),
            ("UTC+12", "UTCPlus12"),
            ("Mid-Atlantic Standard Time", "MidAtlanticSt"),
            ("Pacific Standard Time (Mexico)", "PacificStMexico"),
            ("Venezuela Standard Time", "VenezulaSt"),
            ("PacificSt", "PacificSt"),
        ] {
            assert_eq!(key_for_windows(name), Some(key), "{name}");
        }
        assert_eq!(key_for_windows("Customized Time Zone"), None);
        // Every Windows name OST itself sends has a key.
        for iana in [
            "America/Los_Angeles",
            "Europe/Berlin",
            "Asia/Kolkata",
            "Nowhere",
        ] {
            let w = super::super::search::windows_zone(iana);
            assert!(key_for_windows(w).is_some(), "{w}");
        }
    }

    #[test]
    fn zones_by_any_name() {
        let jan = crate::clock::parse_instant("2026-01-15T12:00:00Z").unwrap();
        let off = |n: &str| zone_named(n).map(|z| z.to_offset(jan).seconds() / 3600);
        assert_eq!(off("America/Los_Angeles"), Some(-8));
        assert_eq!(off("Pacific Standard Time"), Some(-8));
        assert_eq!(off("PacificSt"), Some(-8));
        assert_eq!(off("W. Europe Standard Time"), Some(1));
        assert_eq!(off("AUS Eastern Standard Time"), Some(11));
        assert_eq!(off("UTC"), Some(0));
        assert_eq!(off(""), None);
        assert_eq!(off("Customized Time Zone"), None);
    }

    #[test]
    fn every_zone_of_teams_list_has_the_windows_id_graph_takes() {
        // (A new event on another calendar goes to Graph in its zone by
        // this id, TASK-1004.)
        for z in ZONES.iter().filter(|z| zone_for_key(z.0).is_some()) {
            let id = windows_id(z.0).unwrap_or_else(|| panic!("{} has no Windows id", z.0));
            assert_eq!(key_for_windows(id), Some(z.0), "{id}");
            assert!(WINDOWS_IDS.contains(&id));
        }
        for (name, id) in [
            ("PacificSt", "Pacific Standard Time"),
            ("Pacific Standard Time", "Pacific Standard Time"),
            ("America/Los_Angeles", "Pacific Standard Time"),
            ("Asia/Tokyo", "Tokyo Standard Time"),
            ("Asia/Kolkata", "India Standard Time"),
            ("Asia/Calcutta", "India Standard Time"),
            ("IndianSt", "India Standard Time"),
            ("Asia/Kathmandu", "Nepal Standard Time"),
            ("Europe/Berlin", "W. Europe Standard Time"),
            ("tzone://Microsoft/Utc", "UTC"),
            (" Etc/UTC ", "UTC"),
        ] {
            assert_eq!(windows_id(name), Some(id), "{name}");
        }
    }

    #[test]
    fn a_name_without_a_slash_gets_the_windows_id_of_its_zone() {
        // (A system on "Japan", "CET" or "GMT" names its zone without a
        // slash: still an IANA name, and still a zone Outlook has an id
        // for. OLD_NAMES reads these where tzdata lacks them.)
        assert_eq!(windows_id("Japan"), Some("Tokyo Standard Time"));
        assert_eq!(teams_key("Japan"), Some("TokyoSt"));
        for name in ["CET", "GMT", "EST5EDT", "Asia/Saigon"] {
            let id = windows_id(name).unwrap_or_else(|| panic!("{name} has no Windows id"));
            let (ours, theirs) = (zone_named(name).unwrap(), zone_named(id).unwrap());
            for month in [1, 7] {
                let t = jiff::civil::date(2027, month, 15)
                    .at(12, 0, 0, 0)
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .unwrap()
                    .timestamp();
                assert_eq!(ours.to_offset(t), theirs.to_offset(t), "{name} -> {id}");
            }
        }
    }

    #[test]
    fn every_old_name_is_read_as_the_zone_tzdata_links_it_to() {
        // (Ubuntu 26.04 without tzdata-legacy has "Asia/Kolkata" but not
        // "Asia/Calcutta": a zone OLD_NAMES links to is always a zone of
        // its own, never another link.)
        for (old, now) in OLD_NAMES.iter().chain(&LEGACY) {
            assert!(
                !OLD_NAMES.iter().any(|l| l.0 == *now),
                "{old} -> {now} is a link"
            );
            let (Some(a), Ok(b)) = (iana_zone(old), jiff::tz::TimeZone::get(now)) else {
                panic!("{old} -> {now} isn't read");
            };
            let t = jiff::Timestamp::from_second(1_800_000_000).unwrap();
            assert_eq!(a.to_offset(t), b.to_offset(t), "{old} -> {now}");
        }
        assert_eq!(
            key_for_iana("Asia/Saigon"),
            key_for_iana("Asia/Ho_Chi_Minh")
        );
        assert_eq!(key_for_iana("Japan"), "TokyoSt");
    }

    /// Whether two zones keep the same offsets on the 15th of every third
    /// month this year and next.
    fn same_offsets(a: &jiff::tz::TimeZone, b: &jiff::tz::TimeZone) -> bool {
        let year = crate::clock::local_now().year();
        (0..8i16).all(|q| {
            let t = jiff::civil::date(year + q / 4, (q % 4) as i8 * 3 + 1, 15)
                .at(12, 0, 0, 0)
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .unwrap()
                .timestamp();
            a.to_offset(t) == b.to_offset(t)
        })
    }

    #[test]
    fn an_old_name_gets_its_zones_id_or_none_never_a_neighbours() {
        // (tzdata 2026d links "Canada/Mountain" to America/Edmonton, which
        // no zone of Teams' list keeps the time of: none, never Mountain
        // Standard Time.)
        for (old, now) in OLD_NAMES {
            let tz = iana_zone(now).unwrap();
            let id = windows_id(old);
            assert_eq!(id.is_some(), windows_id(now).is_some(), "{old} -> {now}");
            if let Some(id) = id {
                assert!(same_offsets(&tz, &zone_named(id).unwrap()), "{old} -> {id}");
            }
            if !listed().iter().any(|(_, z)| same_offsets(&tz, z)) {
                assert_eq!(id, None, "{old} -> {now}: no zone of Teams' list");
            }
        }
    }

    #[test]
    fn a_zone_without_a_windows_id_has_none_never_utcs() {
        for name in [
            "",
            "Mars/Olympus",
            "Nowhere Standard Time",
            "Customized Time Zone",
        ] {
            assert_eq!(windows_id(name), None, "{name:?}");
        }
        // A real zone no id keeps the time of (UTC in winter, UTC+2 in
        // summer): none rather than the closest id (key_for_iana's last
        // resort, a zone with the same standard offset).
        assert!(zone_named("Antarctica/Troll").is_some());
        assert_eq!(windows_id("Antarctica/Troll"), None);
    }
}
