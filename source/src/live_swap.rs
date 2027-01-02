use std::sync::{
    atomic::{AtomicU32, Ordering::Relaxed},
    Mutex,
};
use std::time::{Duration, Instant};
static STATE: AtomicU32 = AtomicU32::new(0);
static PENDING: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
static AUTO: Mutex<Option<(Instant,u64)>> = Mutex::new(None);
const AUTO_TTL:Duration=Duration::from_secs(120);
pub fn can_pick(lead:usize)->bool{lead!=0||!matches!(STATE.load(Relaxed),2|6|7)}
pub fn picked(lead:usize){
    if lead!=0||!can_pick(lead){return}
    if let Ok(mut manual)=PENDING.lock(){*manual=None;}
    let Ok(mut slot)=AUTO.lock()else{return};
    *slot=None;
    let key=desired();
    if key==0{STATE.store(0,Relaxed);return}
    *slot=Some((Instant::now(),key));STATE.store(1,Relaxed);
    crate::log(&format!("Live Model Swap: selection queued for {key:016x}; close menu and stand still on dry ground"));
}
fn desired()->u64{
    if crate::settings::restore()||crate::settings::swap_places()||!crate::settings::supports_live(0){0}
    else{crate::settings::character(0).key}
}
fn auto_eligible(key:u64,wanted:u64,ready:u64,age:Duration,menu_open:bool)->bool{
    key!=0&&key==wanted&&key==ready&&age<=AUTO_TTL&&!menu_open
}
fn auto_event(consume:bool)->u64{
    let Ok(mut slot)=AUTO.lock()else{return 0};
    let Some((at,key))=*slot else{return 0};
    let wanted=desired();
    if key!=wanted||at.elapsed()>AUTO_TTL{
        *slot=None;STATE.store(4,Relaxed);
        crate::log("Live Model Swap: selection expired or changed; no rebuild");return 0
    }
    if !online()||!auto_eligible(key,wanted,crate::wears::live_target(),at.elapsed(),crate::ui::is_open()){return 0}
    if consume{
        *slot=None;STATE.store(2,Relaxed);
        crate::log("Live Model Swap: automatic selection rebuild started");
    }
    key
}
static LAST: Mutex<Option<Instant>> = Mutex::new(None);
fn fresh(at: Instant) -> bool {
    at.elapsed() <= Duration::from_secs(3)
}
fn heartbeat_label(seen: bool, fresh: bool) -> &'static str {
    if fresh { "Ready" } else if seen { "Waiting for ticks" } else { "ViceHook offline" }
}
fn waiting_label() -> &'static str {
    let last = LAST.lock().ok().and_then(|t| *t);
    heartbeat_label(last.is_some(), last.is_some_and(fresh))
}
fn online() -> bool {
    LAST.lock().is_ok_and(|t| t.is_some_and(fresh))
}
pub fn label() -> &'static str {
    let state = STATE.load(Relaxed);
    if state == 2 {
        return "Rebuilding";
    }
    if !online() {
        return waiting_label();
    }
    match state {
        1 => "Queued",
        3 => "Confirmed",
        4 => "Blocked",
        5 => "Check log",
        6 => "Retry return",
        7 => "Check position",
        _ => "Ready",
    }
}
pub fn request(cancel: bool) {
    let Ok(mut slot) = PENDING.lock() else { return };
    if STATE.load(Relaxed) == 2 {
        return;
    }
    *slot = None;
    if let Ok(mut auto)=AUTO.lock(){*auto=None;}
    if cancel {
        STATE.store(0, Relaxed);
        return;
    }
    let key = crate::wears::live_target();
    if !online() || key == 0 {
        STATE.store(4, Relaxed);
        return;
    }
    *slot = Some((Instant::now(), key));
    STATE.store(1, Relaxed);
}
fn allowed(key: u64, selected: u64, age: Duration) -> bool {
    key != 0 && key == selected && age <= Duration::from_secs(2)
}
#[cfg(all(feature="bodymix",not(test)))]
pub(crate) fn set_look_ready(ready: bool) { LOOK_READY.store(u32::from(ready), Relaxed); }
static LOOK_READY: AtomicU32 = AtomicU32::new(0);
pub(crate) fn look_ready() -> bool { LOOK_READY.load(Relaxed) != 0 }
static COMPAT_LOOK: AtomicU32 = AtomicU32::new(0);
static COMPAT_STATUS: Mutex<(u32,Option<Instant>)> = Mutex::new((0,None));
pub(crate) fn set_compat_look(ready:bool){COMPAT_LOOK.store(u32::from(ready),Relaxed);}
pub(crate) fn compat_restore_status(state:u32){
    if let Ok(mut s)=COMPAT_STATUS.lock(){*s=(state,Some(Instant::now()));}
}
pub(crate) fn look_label()-> &'static str{
    if !look_ready(){return "Unavailable"}
    if COMPAT_LOOK.load(Relaxed)==0{return if online(){"Right"}else{waiting_label()}}
    // The independent appearance backend does not require a ViceHook heartbeat.
    match COMPAT_STATUS.lock().map(|s|s.0).unwrap_or(0){
        1=>"Queued",2=>"Restoring",3=>"Restored",4=>"Check log",_=>"Right",
    }
}
static RESTORE_LOOK: Mutex<Option<(Instant,u64,usize)>> = Mutex::new(None);
pub fn restore_look() {
    let key = crate::wears::live_target();
    if look_ready() && key != 0 && (online() || COMPAT_LOOK.load(Relaxed)!=0) {
        if let Ok(mut slot) = RESTORE_LOOK.lock() {
            if COMPAT_LOOK.load(Relaxed)!=0 {
                let Ok(mut status)=COMPAT_STATUS.lock()else{return};
                if matches!(status.0,1|2) || status.1.is_some_and(|at|at.elapsed()<Duration::from_secs(8)){return}
                *status=(1,Some(Instant::now()));
            }
            *slot = Some((Instant::now(),key,crate::settings::look(0)));
        }
    }
}
pub extern "system" fn request_event(op: u32) -> u64 {
    match op {
        17 => { crate::wears::compat_look_tick(); return 0; }
        16 => {
            if let Some((at,key,look))=RESTORE_LOOK.lock().ok().and_then(|mut s|s.take()) {
                if look==crate::settings::look(0)&&allowed(key,crate::wears::live_target(),at.elapsed()) {return key;}
                if COMPAT_LOOK.load(Relaxed)!=0 {compat_restore_status(4);}
            }
            return 0;
        }
        10 => return crate::wears::wardrobe_model(),
        11 => return crate::wears::live_target(),
        12 => return crate::wears::WARDROBE_BUILD.load(Relaxed) as u64,
        13 => return crate::settings::look(0) as u64,
        14 | 15 => return crate::wears::style_events(op == 15),
        18 => return crate::settings::native_wardrobe() as u64,
        19 => return auto_event(true),
        20 => return auto_event(false),
        21 => return crate::motion::story_gate(),
        22 => {crate::wears::story_interaction_diagnostic();return 0;}
        _ => {}
    }
    if op == 0 {
        if let Ok(mut t) = LAST.lock() {
            if t.is_none() { crate::log("BodyMix Lite 2.7.5: ViceHook callback heartbeat received"); }
            else if !t.is_some_and(fresh) { crate::log("BodyMix Lite 2.7.5: ViceHook callback heartbeat resumed"); }
            *t = Some(Instant::now())
        }
        let Ok(mut slot) = PENDING.lock() else {
            return 0;
        };
        if let Some((at, key)) = slot.take() {
            if allowed(key, crate::wears::live_target(), at.elapsed()) {
                STATE.store(2, Relaxed);
                return key;
            }
            STATE.store(4, Relaxed);
        }
    } else if op == 1 {
        return crate::wears::live_target();
    } else if (3..=7).contains(&op) {
        STATE.store(op, Relaxed);
        crate::log(&format!(
            "Live Model Swap: {}",
            match op {
                3 => "Lucia identity and model verified",
                4 => "blocked before rebuild",
                6 => "stand-in active, retry return",
                7 => "position not confirmed; do not save",
                _ => "model unconfirmed",
            }
        ));
    }
    0
}
#[test]
fn heartbeat_state_label() {
    assert_eq!(heartbeat_label(false,false), "ViceHook offline");
    assert_eq!(heartbeat_label(true,false), "Waiting for ticks");
    assert_eq!(heartbeat_label(true,true), "Ready");
}
#[test]
fn stale_or_changed_target_is_blocked() {
    assert!(allowed(1, 1, Duration::ZERO));
    assert!(!allowed(0, 0, Duration::ZERO));
    assert!(!allowed(2, 1, Duration::ZERO));
    assert!(!allowed(1, 1, Duration::from_secs(3)));
}

#[test]
fn auto_waits_for_closed_menu_and_verified_current_selection(){
    assert!(auto_eligible(2,2,2,Duration::ZERO,false));
    assert!(!auto_eligible(2,2,2,Duration::ZERO,true));
    assert!(!auto_eligible(2,1,2,Duration::ZERO,false));
    assert!(!auto_eligible(2,2,0,Duration::ZERO,false));
    assert!(!auto_eligible(2,2,2,AUTO_TTL+Duration::from_secs(1),false));
}
