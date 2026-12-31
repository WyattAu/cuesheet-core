#![no_main]

use cuesheet_core::Sheet;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Cue sheets are text: only valid UTF-8 reaches the parser.
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };

    // Arbitrary text must parse-or-Err (with line numbers), never panic:
    // command splitting, quoted strings, time formats, track contexts.
    if let Ok(sheet) = Sheet::parse(text) {
        std::hint::black_box(&sheet);
    }
});
