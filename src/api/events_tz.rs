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
    // (A Windows id Teams' list lacks, "British Columbia Standard Time" and
    // "Alberta Standard Time" among them: the zone Windows means by it.
    // TASK-1121: such an event's zone read as none.)
    if let Some(tz) = windows_zone(name.strip_prefix("tzone://Microsoft/").unwrap_or(name)) {
        return Some(tz);
    }
    iana_zone(name)
}

/// Windows' time zone ids, the names Graph's dateTimeTimeZone takes, each
/// with the zone Windows itself means by it: CLDR's windowsZones list as
/// jiff 1.0.3 carries it (src/tz/system/windows/windows_zones.rs, Unlicense
/// OR MIT), and the two older ids Teams' list still has (Kamchatka,
/// Mid-Atlantic), which CLDR doesn't map, so they're never chosen.
const WINDOWS_IDS: [(&str, Option<&str>); 144] = [
    ("Afghanistan Standard Time", Some("Asia/Kabul")),
    ("Alaskan Standard Time", Some("America/Anchorage")),
    ("Alberta Standard Time", Some("America/Edmonton")),
    ("Aleutian Standard Time", Some("America/Adak")),
    ("Altai Standard Time", Some("Asia/Barnaul")),
    ("Arab Standard Time", Some("Asia/Riyadh")),
    ("Arabian Standard Time", Some("Asia/Dubai")),
    ("Arabic Standard Time", Some("Asia/Baghdad")),
    ("Argentina Standard Time", Some("America/Buenos_Aires")),
    ("Astrakhan Standard Time", Some("Europe/Astrakhan")),
    ("Atlantic Standard Time", Some("America/Halifax")),
    ("AUS Central Standard Time", Some("Australia/Darwin")),
    ("Aus Central W. Standard Time", Some("Australia/Eucla")),
    ("AUS Eastern Standard Time", Some("Australia/Sydney")),
    ("Azerbaijan Standard Time", Some("Asia/Baku")),
    ("Azores Standard Time", Some("Atlantic/Azores")),
    ("Bahia Standard Time", Some("America/Bahia")),
    ("Bangladesh Standard Time", Some("Asia/Dhaka")),
    ("Belarus Standard Time", Some("Europe/Minsk")),
    ("Bougainville Standard Time", Some("Pacific/Bougainville")),
    ("British Columbia Standard Time", Some("America/Vancouver")),
    ("Canada Central Standard Time", Some("America/Regina")),
    ("Cape Verde Standard Time", Some("Atlantic/Cape_Verde")),
    ("Caucasus Standard Time", Some("Asia/Yerevan")),
    ("Cen. Australia Standard Time", Some("Australia/Adelaide")),
    ("Central America Standard Time", Some("America/Guatemala")),
    ("Central Asia Standard Time", Some("Asia/Bishkek")),
    ("Central Brazilian Standard Time", Some("America/Cuiaba")),
    ("Central Europe Standard Time", Some("Europe/Budapest")),
    ("Central European Standard Time", Some("Europe/Warsaw")),
    ("Central Pacific Standard Time", Some("Pacific/Guadalcanal")),
    ("Central Standard Time", Some("America/Chicago")),
    (
        "Central Standard Time (Mexico)",
        Some("America/Mexico_City"),
    ),
    ("Chatham Islands Standard Time", Some("Pacific/Chatham")),
    ("China Standard Time", Some("Asia/Shanghai")),
    ("Cuba Standard Time", Some("America/Havana")),
    ("Dateline Standard Time", Some("Etc/GMT+12")),
    ("E. Africa Standard Time", Some("Africa/Nairobi")),
    ("E. Australia Standard Time", Some("Australia/Brisbane")),
    ("E. Europe Standard Time", Some("Europe/Chisinau")),
    ("E. South America Standard Time", Some("America/Sao_Paulo")),
    ("Easter Island Standard Time", Some("Pacific/Easter")),
    ("Eastern Standard Time", Some("America/New_York")),
    ("Eastern Standard Time (Mexico)", Some("America/Cancun")),
    ("Egypt Standard Time", Some("Africa/Cairo")),
    ("Ekaterinburg Standard Time", Some("Asia/Yekaterinburg")),
    ("Fiji Standard Time", Some("Pacific/Fiji")),
    ("FLE Standard Time", Some("Europe/Kiev")),
    ("Georgian Standard Time", Some("Asia/Tbilisi")),
    ("GMT Standard Time", Some("Europe/London")),
    ("Greenland Standard Time", Some("America/Godthab")),
    ("Greenwich Standard Time", Some("Atlantic/Reykjavik")),
    ("GTB Standard Time", Some("Europe/Bucharest")),
    ("Haiti Standard Time", Some("America/Port-au-Prince")),
    ("Hawaiian Standard Time", Some("Pacific/Honolulu")),
    ("India Standard Time", Some("Asia/Calcutta")),
    ("Iran Standard Time", Some("Asia/Tehran")),
    ("Israel Standard Time", Some("Asia/Jerusalem")),
    ("Jordan Standard Time", Some("Asia/Amman")),
    ("Kaliningrad Standard Time", Some("Europe/Kaliningrad")),
    ("Korea Standard Time", Some("Asia/Seoul")),
    ("Libya Standard Time", Some("Africa/Tripoli")),
    ("Line Islands Standard Time", Some("Pacific/Kiritimati")),
    ("Lord Howe Standard Time", Some("Australia/Lord_Howe")),
    ("Magadan Standard Time", Some("Asia/Magadan")),
    ("Magallanes Standard Time", Some("America/Punta_Arenas")),
    ("Manitoba Standard Time", Some("America/Winnipeg")),
    ("Marquesas Standard Time", Some("Pacific/Marquesas")),
    ("Mauritius Standard Time", Some("Indian/Mauritius")),
    ("Middle East Standard Time", Some("Asia/Beirut")),
    ("Montevideo Standard Time", Some("America/Montevideo")),
    ("Morocco Standard Time", Some("Africa/Casablanca")),
    ("Mountain Standard Time", Some("America/Denver")),
    ("Mountain Standard Time (Mexico)", Some("America/Mazatlan")),
    ("Myanmar Standard Time", Some("Asia/Rangoon")),
    ("N. Central Asia Standard Time", Some("Asia/Novosibirsk")),
    ("Namibia Standard Time", Some("Africa/Windhoek")),
    ("Nepal Standard Time", Some("Asia/Katmandu")),
    ("New Zealand Standard Time", Some("Pacific/Auckland")),
    ("Newfoundland Standard Time", Some("America/St_Johns")),
    ("Norfolk Standard Time", Some("Pacific/Norfolk")),
    ("North Asia East Standard Time", Some("Asia/Irkutsk")),
    ("North Asia Standard Time", Some("Asia/Krasnoyarsk")),
    ("North Korea Standard Time", Some("Asia/Pyongyang")),
    ("Omsk Standard Time", Some("Asia/Omsk")),
    ("Pacific SA Standard Time", Some("America/Santiago")),
    ("Pacific Standard Time", Some("America/Los_Angeles")),
    ("Pacific Standard Time (Mexico)", Some("America/Tijuana")),
    ("Pakistan Standard Time", Some("Asia/Karachi")),
    ("Paraguay Standard Time", Some("America/Asuncion")),
    ("Qyzylorda Standard Time", Some("Asia/Qyzylorda")),
    ("Romance Standard Time", Some("Europe/Paris")),
    ("Russia Time Zone 10", Some("Asia/Srednekolymsk")),
    ("Russia Time Zone 11", Some("Asia/Kamchatka")),
    ("Russia Time Zone 3", Some("Europe/Samara")),
    ("Russian Standard Time", Some("Europe/Moscow")),
    ("SA Eastern Standard Time", Some("America/Cayenne")),
    ("SA Pacific Standard Time", Some("America/Bogota")),
    ("SA Western Standard Time", Some("America/La_Paz")),
    ("Saint Pierre Standard Time", Some("America/Miquelon")),
    ("Sakhalin Standard Time", Some("Asia/Sakhalin")),
    ("Samoa Standard Time", Some("Pacific/Apia")),
    ("Sao Tome Standard Time", Some("Africa/Sao_Tome")),
    ("Saratov Standard Time", Some("Europe/Saratov")),
    ("SE Asia Standard Time", Some("Asia/Bangkok")),
    ("Singapore Standard Time", Some("Asia/Singapore")),
    ("South Africa Standard Time", Some("Africa/Johannesburg")),
    ("South Sudan Standard Time", Some("Africa/Juba")),
    ("Sri Lanka Standard Time", Some("Asia/Colombo")),
    ("Sudan Standard Time", Some("Africa/Khartoum")),
    ("Syria Standard Time", Some("Asia/Damascus")),
    ("Taipei Standard Time", Some("Asia/Taipei")),
    ("Tasmania Standard Time", Some("Australia/Hobart")),
    ("Tocantins Standard Time", Some("America/Araguaina")),
    ("Tokyo Standard Time", Some("Asia/Tokyo")),
    ("Tomsk Standard Time", Some("Asia/Tomsk")),
    ("Tonga Standard Time", Some("Pacific/Tongatapu")),
    ("Transbaikal Standard Time", Some("Asia/Chita")),
    ("Turkey Standard Time", Some("Europe/Istanbul")),
    ("Turks And Caicos Standard Time", Some("America/Grand_Turk")),
    ("Ulaanbaatar Standard Time", Some("Asia/Ulaanbaatar")),
    ("US Eastern Standard Time", Some("America/Indianapolis")),
    ("US Mountain Standard Time", Some("America/Phoenix")),
    ("UTC", Some("Etc/UTC")),
    ("UTC+12", Some("Etc/GMT-12")),
    ("UTC+13", Some("Etc/GMT-13")),
    ("UTC-02", Some("Etc/GMT+2")),
    ("UTC-08", Some("Etc/GMT+8")),
    ("UTC-09", Some("Etc/GMT+9")),
    ("UTC-11", Some("Etc/GMT+11")),
    ("Venezuela Standard Time", Some("America/Caracas")),
    ("Vladivostok Standard Time", Some("Asia/Vladivostok")),
    ("Volgograd Standard Time", Some("Europe/Volgograd")),
    ("W. Australia Standard Time", Some("Australia/Perth")),
    ("W. Central Africa Standard Time", Some("Africa/Lagos")),
    ("W. Europe Standard Time", Some("Europe/Berlin")),
    ("W. Mongolia Standard Time", Some("Asia/Hovd")),
    ("West Asia Standard Time", Some("Asia/Tashkent")),
    ("West Bank Standard Time", Some("Asia/Hebron")),
    ("West Pacific Standard Time", Some("Pacific/Port_Moresby")),
    ("Yakutsk Standard Time", Some("Asia/Yakutsk")),
    ("Yukon Standard Time", Some("America/Whitehorse")),
    ("Kamchatka Standard Time", None),
    ("Mid-Atlantic Standard Time", None),
];

/// The zone Windows means by one of its ids (CLDR's): what Graph reads a
/// time named by it in. None for an id CLDR doesn't map.
pub fn windows_zone(id: &str) -> Option<jiff::tz::TimeZone> {
    WINDOWS_IDS
        .iter()
        .find(|w| w.0 == id)
        .and_then(|w| w.1)
        .and_then(iana_zone)
}

/// Whether two zones keep the same offsets on the 15th of every third
/// month, this year and next.
fn same_offsets(a: &jiff::tz::TimeZone, b: &jiff::tz::TimeZone) -> bool {
    let year = crate::clock::local_now().year();
    (0..8i16).all(|q| {
        jiff::civil::date(year + q / 4, (q % 4) as i8 * 3 + 1, 15)
            .at(12, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .is_ok_and(|t| a.to_offset(t.timestamp()) == b.to_offset(t.timestamp()))
    })
}

/// The Windows id Graph takes for a zone named any way [`zone_named`]
/// reads (IANA, Windows or Teams' key), checked against the zone Windows
/// means by it ([`windows_zone`]), never against Teams' list. A Windows
/// id is itself. Otherwise: the id of that zone in Teams' list when its
/// Windows zone keeps the same time; else, of the ids in Teams' list,
/// one whose Windows zone is that very zone, else one of the same country
/// ("(Mexico)"), else the first that keeps the same time. None for a name
/// nothing knows or a zone no such id keeps the time of, never UTC in its
/// place. (Teams' list maps
/// "Mountain Standard Time (Mexico)" to America/Chihuahua, UTC-6 since
/// 2022, where Windows means America/Mazatlan, UTC-7; Kamchatka's and
/// Mid-Atlantic's ids aren't Windows' any more. Codex on #882.)
pub fn windows_id(name: &str) -> Option<&'static str> {
    let name = name.trim();
    let bare = name.strip_prefix("tzone://Microsoft/").unwrap_or(name);
    if let Some(w) = WINDOWS_IDS
        .iter()
        .find(|w| w.1.is_some() && w.0.eq_ignore_ascii_case(bare))
    {
        return windows_zone(w.0).map(|_| w.0);
    }
    let tz = zone_named(name)?;
    // (Any other name zone_named reads is a Teams key or an IANA name,
    // with a slash or without: "Asia/Tokyo", "Japan", "CET", "GMT".)
    let key = key_for_windows(name).unwrap_or_else(|| key_for_iana(name));
    // (Only ids of Teams' list: the ones Teams itself sends Exchange.)
    let keeps = |w: &&(&'static str, Option<&'static str>)| {
        key_for_windows(w.0).is_some() && windows_zone(w.0).is_some_and(|z| same_offsets(&tz, &z))
    };
    let own = WINDOWS_IDS
        .iter()
        .find(|w| key_for_windows(w.0) == Some(key));
    let named = tz.iana_name().map(str::to_owned);
    let itself = |w: &&(&'static str, Option<&'static str>)| {
        named.is_some()
            && w.1
                .and_then(iana_zone)
                .is_some_and(|z| z.iana_name().map(str::to_owned) == named)
    };
    let country = own.and_then(|o| o.0.rfind(" (").map(|i| &o.0[i..]));
    own.filter(keeps)
        .or_else(|| WINDOWS_IDS.iter().filter(keeps).find(itself))
        .or_else(|| {
            country.and_then(|c| WINDOWS_IDS.iter().filter(keeps).find(|w| w.0.ends_with(c)))
        })
        .or_else(|| WINDOWS_IDS.iter().find(keeps))
        .map(|w| w.0)
}

/// Teams' key for a zone named any way [`zone_named`] reads, when the zone
/// Teams' list gives that key keeps the same time: the middle tier's name
/// for it.
pub fn teams_key(name: &str) -> Option<&'static str> {
    // (Teams' own key for the zone, by Teams' own list, as before: which
    // zone the middle tier reads for "MountainStMexico", Teams' list's or
    // Windows', is untried, so its key isn't moved to a neighbour's.)
    let tz = zone_named(name.trim())?;
    let key = key_for_windows(name.trim()).unwrap_or_else(|| key_for_iana(name.trim()));
    zone_for_key(key)
        .filter(|z| same_offsets(&tz, z))
        .map(|_| key)
}

/// The Teams key whose zone keeps `tz`'s offsets on every day from `from` to
/// `until`, for a zone without a key of its own (America/Vancouver and
/// America/Edmonton since 2026's changes, which no longer keep Pacific's or
/// Mountain's time): `prefer` (the mailbox's key) when it does, else one
/// of the same country (tzdata's zone.tab), else the first in Teams' list.
/// None when no key keeps it (tz4, TASK-1011).
pub fn key_keeping(
    tz: &jiff::tz::TimeZone,
    from: jiff::Timestamp,
    until: jiff::Timestamp,
    prefer: &str,
) -> Option<&'static str> {
    let keeps = |z: &jiff::tz::TimeZone| {
        let mut t = from;
        loop {
            if z.to_offset(t) != tz.to_offset(t) {
                return false;
            }
            if t >= until {
                return true;
            }
            match t.checked_add(jiff::SignedDuration::from_hours(24)) {
                Ok(next) => t = next.min(until),
                Err(_) => return true,
            }
        }
    };
    let keeping: Vec<&'static str> = listed()
        .iter()
        .filter(|(_, z)| keeps(z))
        .map(|(k, _)| *k)
        .collect();
    if let Some(k) = keeping.iter().find(|k| **k == prefer) {
        return Some(k);
    }
    let country = tz.iana_name().and_then(country_of);
    let country_of_key = |key: &str| {
        WINDOWS_IDS
            .iter()
            .filter(|w| key_for_windows(w.0) == Some(key))
            .find_map(|w| w.1.and_then(country_of))
    };
    country
        .and_then(|c| keeping.iter().find(|k| country_of_key(k) == Some(c)))
        .or_else(|| keeping.first())
        .copied()
}

/// The country tzdata's zone.tab files an IANA zone under ("CA" for
/// America/Vancouver); none without that file.
fn country_of(iana: &str) -> Option<&'static str> {
    static TAB: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    let tab = TAB.get_or_init(|| {
        let dir = std::env::var("TZDIR").unwrap_or_else(|_| "/usr/share/zoneinfo".into());
        let text = std::fs::read_to_string(format!("{dir}/zone.tab")).unwrap_or_default();
        text.lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let mut f = l.split('\t');
                let cc = f.next()?;
                let zone = f.nth(1)?;
                Some((cc.to_string(), zone.trim().to_string()))
            })
            .collect()
    });
    tab.iter().find(|(_, z)| z == iana).map(|(c, _)| c.as_str())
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
/// years), preferring a "Coordinated Universal Time" one; else, preferring
/// the same, the first with this year's winter and summer offsets; else the
/// first with the same standard (lower) offset this year.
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
    // (A zone whose rules changed last year or change soon, as Alberta's in
    // 2026: this year's winter and summer offsets, an "Etc/" zone first here
    // too. In 2027 the first one is MountainStMexico, which is UTC-7 to
    // Windows: TASK-1463.)
    let alike: Vec<&'static str> = listed()
        .iter()
        .filter(|(_, z)| probe(z) == mine)
        .map(|(k, _)| *k)
        .collect();
    if let Some(k) = alike.iter().find(etc).or(alike.first()) {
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
            let got = key_for_iana(iana);
            if got == key {
                continue;
            }
            // (As on main.) Another key only where this system's tzdata has
            // the zone keep another time than the listed key's zone does
            // (Alberta from tzdata 2026d, Manitoba from 2026e), and then one
            // whose zone keeps its time.
            let zone = iana_zone(iana).unwrap();
            assert!(
                !same_offsets(&zone, &zone_for_key(key).unwrap()),
                "{iana}: {got}, not {key}"
            );
            assert!(
                same_offsets(&zone, &zone_for_key(got).unwrap()),
                "{iana} -> {got}"
            );
        }
        // (Chihuahua, UTC-6, to Teams' list; Mazatlan, UTC-7, to Windows.)
        assert_ne!(key_for_iana("America/Edmonton"), "MountainStMexico");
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
        // Every key, checked against the zone Windows means by its id
        // (CLDR's), not against Teams' own list: three keys' own ids mean
        // another time, or nothing Windows still has (Codex on #882).
        let mut not_their_own = vec![];
        for z in ZONES.iter().filter(|z| zone_for_key(z.0).is_some()) {
            let id = windows_id(z.0).unwrap_or_else(|| panic!("{} has no Windows id", z.0));
            let theirs = windows_zone(id).unwrap_or_else(|| panic!("{id}: no Windows zone"));
            assert!(
                same_offsets(&zone_for_key(z.0).unwrap(), &theirs),
                "{} -> {id}",
                z.0
            );
            assert!(key_for_windows(id).is_some(), "{id}");
            if key_for_windows(id) != Some(z.0) {
                not_their_own.push((z.0, id));
            }
        }
        assert_eq!(
            not_their_own,
            [
                ("MountainStMexico", "Central Standard Time (Mexico)"),
                ("MidAtlanticSt", "UTC-02"),
                ("KamchatkaSt", "Russia Time Zone 11"),
            ]
        );
        // A Windows id is the zone Windows means by it.
        assert_eq!(
            windows_id("Mountain Standard Time (Mexico)"),
            Some("Mountain Standard Time (Mexico)")
        );
        let mazatlan = windows_zone("Mountain Standard Time (Mexico)").unwrap();
        let jan = jiff::Timestamp::from_second(1_800_000_000).unwrap();
        assert_eq!(mazatlan.to_offset(jan).seconds(), -7 * 3600);
        assert_eq!(
            windows_id("America/Chihuahua"),
            Some("Central Standard Time (Mexico)")
        );
        assert_eq!(windows_id("Asia/Kamchatka"), Some("Russia Time Zone 11"));
        assert_eq!(
            windows_id("Kamchatka Standard Time"),
            Some("Russia Time Zone 11")
        );
        assert_eq!(windows_zone("Kamchatka Standard Time"), None);
        // Teams' key stays Teams' own: which zone the middle tier reads for
        // it is untried.
        assert_eq!(teams_key("MountainStMexico"), Some("MountainStMexico"));
        assert_eq!(teams_key("America/Chihuahua"), Some("MountainStMexico"));
        assert_eq!(teams_key("Asia/Kamchatka"), Some("KamchatkaSt"));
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

    /// TASK-1121: whatever Windows id windows_zone knows, zone_named knows
    /// too, as the same zone, so the two lists can't drift apart; British
    /// Columbia's and Alberta's new ids among them.
    #[test]
    fn every_windows_id_is_a_zone_ost_reads() {
        let at = |month| {
            jiff::civil::date(2027, month, 15)
                .at(12, 0, 0, 0)
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .unwrap()
                .timestamp()
        };
        for (id, _) in WINDOWS_IDS.iter().filter(|w| w.1.is_some()) {
            let Some(theirs) = windows_zone(id) else {
                continue;
            };
            let ours = zone_named(id).unwrap_or_else(|| panic!("{id}: zone_named doesn't know it"));
            // (An id of Teams' list reads as Teams' list's zone, as before:
            // "Mountain Standard Time (Mexico)" is Chihuahua there, Mazatlan
            // in Windows. The others as Windows means them.)
            if key_for_windows(id).is_some() {
                continue;
            }
            for month in [1, 7] {
                assert_eq!(
                    ours.to_offset(at(month)),
                    theirs.to_offset(at(month)),
                    "{id}"
                );
            }
        }
        for (id, iana) in [
            ("British Columbia Standard Time", "America/Vancouver"),
            ("Alberta Standard Time", "America/Edmonton"),
        ] {
            let ours = zone_named(id).unwrap_or_else(|| panic!("{id}: unknown"));
            let want = jiff::tz::TimeZone::get(iana).unwrap();
            for month in [1, 7] {
                assert_eq!(ours.to_offset(at(month)), want.to_offset(at(month)), "{id}");
            }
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
            let (ours, theirs) = (zone_named(name).unwrap(), windows_zone(id).unwrap());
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
                assert!(
                    same_offsets(&tz, &windows_zone(id).unwrap()),
                    "{old} -> {id}"
                );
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
