//! Header parser only (everything that runs before authentication). Must never panic or allocate beyond the header.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = myterm_vault_format::peek(data);
});
