use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

#[unsafe(no_mangle)]
pub extern "C" fn process_cstring(input: *const c_char) -> *mut c_char {
    unsafe {
        let c_str = CStr::from_ptr(input);
        let processed_str = c_str.to_str().unwrap();
        println!("[ from RUST ]: {}", processed_str);
        CString::new(processed_str).unwrap().into_raw()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn free_cstring(ptr: *mut c_char) {
    unsafe {
        if ptr.is_null() {
            return;
        }
        let _ = CString::from_raw(ptr);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn cmultiply(a: c_int, b: c_int) -> c_int {
    (a as i32 * b as i32) as c_int
}