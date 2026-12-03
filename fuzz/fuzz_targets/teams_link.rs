#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| ost_fuzz::teams_link(data));
