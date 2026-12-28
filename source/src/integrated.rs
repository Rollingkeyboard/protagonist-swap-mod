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
fn native_fallback() -> bool {
    if crate::wears::enable_native_frame_look(){
        crate::live_swap::set_compat_look(true);
        crate::live_swap::set_look_ready(true);
        crate::log("BodyMix Lite 2.7.5: independent Native frame appearance backend enabled; ViceHook-dependent actions unavailable");
        true
    }else{false}
}
pub fn start(){
    for _ in 0..120 {
        match unsafe{startBodyMix(crate::live_swap::request_event,line)} {
            0 => std::thread::sleep(std::time::Duration::from_millis(500)),
            1 => { crate::live_swap::set_look_ready(true); return crate::log("BodyMix Lite 2.7.5: native pickup, live swap and persistence registered"); }
            2 => {
                let larp=std::env::current_exe().ok().and_then(|p|p.file_name().map(|n|n.to_string_lossy().to_ascii_lowercase())).is_some_and(|n|n.starts_with("larp"));
                let ready=larp&&crate::wears::enable_compat_look();
                crate::live_swap::set_look_ready(ready);
                crate::live_swap::set_compat_look(ready);
                return crate::log(if ready{"BodyMix Lite 2.7.5: LMB independent appearance backend enabled"}else{"BodyMix Lite 2.7.5: compatibility mode; independent appearance backend unavailable"});
            },
            -2 => return crate::log("BodyMix Integrated: old ASI detected, worker disabled"),
            _ => {
                crate::log("BodyMix Integrated: ViceHook SDK exports missing");
                let _=native_fallback();
                return;
            }
        }
    }
    crate::log("BodyMix Integrated: ViceHook offline");
    if !native_fallback(){crate::log("BodyMix Lite 2.7.5: independent Native frame backend unavailable");}
}
