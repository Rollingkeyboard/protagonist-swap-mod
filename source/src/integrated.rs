use std::ffi::{c_char,CStr};
extern "C" {
    fn startBodyMix(request: extern "system" fn(u32)->u64, logger: extern "C" fn(*const c_char))->i32;
}
extern "C" fn line(s:*const c_char) {
    if !s.is_null(){crate::log(&unsafe{CStr::from_ptr(s)}.to_string_lossy());}
}
pub fn start(){
    for _ in 0..120 {
        match unsafe{startBodyMix(crate::live_swap::request_event,line)} {
            0 => std::thread::sleep(std::time::Duration::from_millis(500)),
            1 => return crate::log("BodyMix Integrated 1: native pickup and live swap registered"),
            -2 => return crate::log("BodyMix Integrated: old ASI detected, worker disabled"),
            _ => return crate::log("BodyMix Integrated: ViceHook SDK exports missing"),
        }
    }
    crate::log("BodyMix Integrated: ViceHook offline");
}
