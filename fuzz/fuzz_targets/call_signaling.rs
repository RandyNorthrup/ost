#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| ost_fuzz::call_signaling(data));
