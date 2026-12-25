use std::sync::{
    atomic::{AtomicU32, Ordering::Relaxed},
    Mutex,
};
use std::time::{Duration, Instant};
static STATE: AtomicU32 = AtomicU32::new(0);
static PENDING: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
static LAST: Mutex<Option<Instant>> = Mutex::new(None);
fn fresh(at: Instant) -> bool {
    at.elapsed() <= Duration::from_secs(3)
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
        return "ViceHook offline";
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
static RESTORE_LOOK: Mutex<Option<(Instant,u64,usize)>> = Mutex::new(None);
pub fn restore_look() {
    let key = crate::wears::live_target();
    if key != 0 && online() {
        if let Ok(mut slot) = RESTORE_LOOK.lock() {
            *slot = Some((Instant::now(),key,crate::settings::look(0)));
        }
    }
}
pub extern "system" fn request_event(op: u32) -> u64 {
    match op {
        16 => {
            if let Some((at,key,look))=RESTORE_LOOK.lock().ok().and_then(|mut s|s.take()) {
                if look==crate::settings::look(0)&&allowed(key,crate::wears::live_target(),at.elapsed()) {return key;}
            }
            return 0;
        }
        10 => return crate::wears::wardrobe_model(),
        11 => return crate::wears::live_target(),
        12 => return crate::wears::WARDROBE_BUILD.load(Relaxed) as u64,
        13 => return crate::settings::look(0) as u64,
        14 | 15 => return crate::wears::style_events(op == 15),
        _ => {}
    }
    if op == 0 {
        if let Ok(mut t) = LAST.lock() {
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
fn stale_or_changed_target_is_blocked() {
    assert!(allowed(1, 1, Duration::ZERO));
    assert!(!allowed(0, 0, Duration::ZERO));
    assert!(!allowed(2, 1, Duration::ZERO));
    assert!(!allowed(1, 1, Duration::from_secs(3)));
}
