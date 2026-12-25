use std::ffi::{c_char,CStr};
extern "C" {
    fn startBodyMix(request: extern "system" fn(u32)->u64, logger: extern "C" fn(*const c_char))->i32;
}
extern "C" fn line(s:*const c_char) {
    if s.is_null(){return;}
    let text=unsafe{CStr::from_ptr(s)}.to_string_lossy();
    if text.starts_with("Dialogue:") {
        use crate::voice::{stats, GATE};
        use std::sync::atomic::Ordering::Relaxed;
        let voice=match GATE.load(Relaxed){3=>"Mandy",2=>"Vicki",_=>"original"};
        crate::log(&format!("{text} route={voice} storyReads={} audioReads={} splices={} missed={}",
            stats::H1.story_reads.load(Relaxed)+stats::H2.story_reads.load(Relaxed),
            stats::H1.audio_reads.load(Relaxed)+stats::H2.audio_reads.load(Relaxed),
            stats::SPLICES.load(Relaxed),stats::MISSED.load(Relaxed)));
    } else {crate::log(&text); }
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
