#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    ufc_fuzz_harness::run_vm_host_functions(data);
});
