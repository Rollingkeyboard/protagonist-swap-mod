//! The Protagonist Swap mod, a standalone DLL (grown out of the Vicky mod): it loads into the
//! runtime (Darner, larp/CNF or VODKA), finds the game's image in memory, places its hooks ("a lead
//! wears", `wears`), reads its settings from `protagonist-swap.ini` (`settings`), and has a
//! menu on the configured key (`ui`, with `iat` hiding its keys from the game while it is open, `grid` for the
//! picker's layout, and `pics`, `ttdb` and `bc7` for the characters' pictures). `datapatch`
//! (the Vicky mod's two outfit-data changes in memory) is kept but not used.
//!
//! Two ways in:
//! - as `winmm.dll` beside the runtime's exe (both darner.exe and larp.exe import winmm.dll):
//!   every winmm export is passed on to Windows' own winmm.dll (`exports`);
//! - from Darner's or VODKA's `mods` folder (any name): the exports are then unused.
//!
//! The log is `protagonist-swap.log` beside this DLL.

#![allow(non_snake_case, static_mut_refs, clippy::missing_safety_doc)]

mod bc7;
mod copies;
#[allow(dead_code)]
mod datapatch;
mod exports;
mod grid;
mod hook;
#[cfg(feature="bodymix")]
mod identity;
#[cfg(feature="bodymix")]
mod identity_data;
mod iat;
mod mem;
mod pics;
mod profile;
mod registry;
mod roster;
mod settings;
mod ttdb;
mod live_swap;
mod motion;
#[cfg(all(feature="bodymix",not(test)))]
mod integrated;
mod ui;
/// PRIVATE build: vicki-voice built in (Vicki's own voice on Lucia's lines while she plays as Vicki).
mod voice;
mod watch;
mod wears;

/// Pictures of the menu for looking at, made by its own drawing code (tests only).
#[cfg(test)]
mod shots;

use std::ffi::c_void;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{HMODULE, SYSTEMTIME, TRUE};
use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::LibraryLoader::{
    DisableThreadLibraryCalls, GetModuleFileNameW, GetProcAddress, LoadLibraryW,
};
use windows_sys::Win32::System::Memory::{
    MEMORY_BASIC_INFORMATION, MEM_COMMIT, MEM_IMAGE, MEM_MAPPED, MEM_PRIVATE, PAGE_EXECUTE,
    PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS,
    VirtualQuery,
};
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemDirectoryW};
use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows_sys::Win32::System::Threading::{CreateThread, GetCurrentProcess, GetCurrentProcessId};


/// The mod's version. It is written in the log's "loaded" line and in the menu's title.
pub(crate) const VERSION: &str = "3.1.1";

/// The hosts the built-in voice starts on. The installer (install.ps1) looks for this exact text
/// in the DLL's bytes before it installs on a host other than VODKA; it is written into the
/// voice's start line below, so it stays in the binary.
const VOICE_HOSTS: &str = "vicki voice hosts: vodka larp darner hustler";

/// The runtime this DLL runs in, by the host exe's file name: `vodka.exe`, `larp*.exe` (CNF /
/// LarpCity, larp-more-better incl. larp-znver5 / larp-alderlake) or `darner*.exe`.
fn host_kind(host: &std::path::Path) -> Option<&'static str> {
    let name = host.file_name()?.to_string_lossy().to_ascii_lowercase();
    if !name.ends_with(".exe") {
        None
    } else if name == "vodka.exe" {
        Some("vodka")
    } else if name.starts_with("larp") {
        Some("larp")
    } else if name.starts_with("darner") {
        Some("darner")
    } else if name.starts_with("hustler") {
        // Hustler (CoinTosser): the game itself is the exe, made into a PC program.
        Some("hustler")
    } else {
        None
    }
}

/// The module whose imports stand for the console's system: the host exe on VODKA, larp and
/// Darner; under Hustler the game itself is the exe and its system is hustler_game.dll, which
/// imports NtReadFile, GetAsyncKeyState, XInputGetState and GetRawInputData as those hosts do.
pub(crate) fn import_host() -> usize {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    let name: Vec<u16> = "hustler_game.dll\0".encode_utf16().collect();
    let hustler = unsafe { GetModuleHandleW(name.as_ptr()) } as usize;
    if hustler != 0 {
        hustler
    } else {
        unsafe { GetModuleHandleW(std::ptr::null()) as usize }
    }
}

/// The game this is for: game_scarlett_master.exe of the Xbox version 1.0.2.1, by its PE header.
const GAME_MACHINE: u16 = 0x8664;
const GAME_TIMESTAMP: u32 = 0x6AF7_83D4;
const GAME_SIZE_OF_IMAGE: u32 = 0x0B06_D000;
/// The same game as Hustler's builder makes it into a PC program (hustler.exe): its own code, two
/// sections added at the end, so the image is a little larger.
const HUSTLER_SIZE_OF_IMAGE: u32 = 0x0B07_3000;

/// This DLL's own path, and how it came in.
pub(crate) static SELF_PATH: OnceLock<PathBuf> = OnceLock::new();
static mut AS_PROXY: bool = false;

#[no_mangle]
pub unsafe extern "system" fn DllMain(module: HMODULE, reason: u32, _reserved: *mut c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        DisableThreadLibraryCalls(module);
        copies::SELF_MODULE.store(module as usize, Relaxed);
        let path = module_path(module);
        let as_proxy = path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("winmm.dll"));
        let _ = SELF_PATH.set(path);
        AS_PROXY = as_proxy;
        if as_proxy {
            // The host calls winmm (timeBeginPeriod) before any thread of ours runs: the real
            // functions must be in place now. Windows' winmm.dll needs nothing unusual to load.
            bind_real();
        }
        // The thread starts once the loader lock is released.
        CreateThread(std::ptr::null(), 0, Some(worker), std::ptr::null(), 0, std::ptr::null_mut());
    }
    TRUE
}

/// Fills `VS_SLOTS` from Windows' own winmm.dll, by full path (so not this DLL again).
unsafe fn bind_real() {
    let mut dir = [0u16; 260];
    let n = GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as u32) as usize;
    if n == 0 || n >= dir.len() {
        return;
    }
    let mut path: Vec<u16> = dir[..n].to_vec();
    path.extend("\\winmm.dll".encode_utf16());
    path.push(0);
    let real = LoadLibraryW(path.as_ptr());
    if real.is_null() {
        return;
    }
    for (i, (name, ordinal)) in exports::EXPORTS.iter().enumerate() {
        let proc = if name.is_empty() {
            GetProcAddress(real, *ordinal as usize as *const u8)
        } else {
            let mut z = name.as_bytes().to_vec();
            z.push(0);
            GetProcAddress(real, z.as_ptr())
        };
        exports::VS_SLOTS[i] = proc.map_or(0, |f| f as usize);
    }
}

fn module_path(module: HMODULE) -> PathBuf {
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    PathBuf::from(String::from_utf16_lossy(&buf[..n.min(buf.len())]))
}

/// One line at a time: the game's thread and the menu's both write.
static LOG_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(crate) fn log(line: &str) {
    let Some(path) = SELF_PATH.get() else { return };
    let file = path.with_file_name("protagonist-swap.log");
    let _held = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
        let _ = writeln!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}  {line}",
            t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds
        );
    }
}

unsafe extern "system" fn worker(_: *mut c_void) -> u32 {
    let host = module_path(std::ptr::null_mut());
    // Darner Native reads archives through its linked runtime.
    let kind = host_kind(&host);
    let has_ntreadfile = kind.is_some_and(voice::select_reader);
    let voice_why_not: Option<String> = match kind {
        None => Some(format!("host exe {} is not vodka.exe, larp*.exe, darner*.exe or hustler*.exe", host.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()))),
        Some("vodka") if AS_PROXY => Some("vodka.exe with this DLL as winmm.dll (VODKA: use its mods folder)".to_string()),
        Some(_) if !has_ntreadfile => Some("no supported voice reader imports ntdll!NtReadFile".to_string()),
        Some(_) => None,
    };
    let voice_host = voice_why_not.is_none();
    // The claim against other copies in this process (`copies`): made here, before the voice
    // starts, so that the first copy loaded owns the voice and the hooks, and any copy loaded
    // with it or after it starts nothing at all (no second voice, pack or log).
    let guard_failed = copies::open();
    let claimed_by = match copies::claim() {
        copies::Claim::Theirs(path) => Some(path),
        copies::Claim::Ours | copies::Claim::NoGuard => None,
    };
    if voice_host && claimed_by.is_none() && voice::separate_files().is_empty() {
        if let Some(path) = SELF_PATH.get() {
            voice::start(path.clone());
        }
    }
    let how = if AS_PROXY {
        let bound = exports::VS_SLOTS.iter().filter(|&&s| s != 0).count();
        format!("as winmm.dll ({bound} of {} winmm functions passed on)", exports::COUNT)
    } else {
        "from a mods folder".to_string()
    };
    // The log starts anew once it has grown past 4 MB.
    if let Some(path) = SELF_PATH.get() {
        let file = path.with_file_name("protagonist-swap.log");
        if std::fs::metadata(&file).is_ok_and(|m| m.len() > 4 * 1024 * 1024) {
            let _ = std::fs::remove_file(&file);
        }
    }
    log(&format!(
        "Protagonist Swap {VERSION} loaded {how}; host {} (pid {})",
        host.display(),
        GetCurrentProcessId()
    ));
    #[cfg(feature="bodymix")]
    log("BodyMix Lite 2.7.8.10 Native Wardrobe + Clean Body + Live Preset + early native scene handoff (PageDown default)");
    // One line that says where this runs and which game folder the voice will use.
    let (game_dir, game_dir_from) = voice::game_dir_for_log();
    log(&format!(
        "host: {} ({}, {}); game dir: {} ({game_dir_from}){}",
        kind.unwrap_or("unknown"),
        host.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()),
        if AS_PROXY { "as winmm.dll" } else { "from a mods folder" },
        game_dir.as_ref().map_or("not known yet".to_string(), |d| d.display().to_string()),
        voice::host_env_note()
    ));
    // This copy, and every copy lying where the host loads mods from (by folder listing only).
    for line in copies::report(&host) {
        log(&line);
    }
    if let Some(line) = guard_failed {
        log(&line);
    }
    if let Some(path) = claimed_by {
        log(&format!("standing down: another Protagonist Swap copy was loaded first and owns the voice and the hooks: {path}"));
        return 0;
    }
    if voice_host && !voice::separate_files().is_empty() {
        log(&format!(
            "vicki voice: built in but OFF on {}: a separate voice mod is in this DLL's folder ({})",
            kind.unwrap_or("?"),
            voice::separate_files().join(", ")
        ));
    } else if voice_host {
        log(&format!(
            "vicki voice: built in and started on {} ({VOICE_HOSTS}; vicki-voice.ini/.pack/.log beside this DLL); gate OFF until the swap's hooks are in and the settings are read{}",
            kind.unwrap_or("?"),
            match voice::separate_dll() {
                Some(name) => format!("; a separate {name} is loaded: the built-in voice will place NO hooks"),
                None => String::new(),
            }
        ));
    } else {
        log(&format!(
            "vicki voice: not started: {} ({VOICE_HOSTS})",
            voice_why_not.unwrap_or_default()
        ));
    }

    // The game's image: looked for every 0.25 s for up to five minutes (the runtime maps it
    // some time after the start). A copy that fails (its code never steadies, or the hooks do not
    // go in) is put on `tried` and the next one is looked for, until the five minutes are up.
    let deadline = Instant::now() + Duration::from_secs(300);
    let mut tried: Vec<usize> = Vec::new();
    let mut skipped: Vec<usize> = Vec::new();
    let mut found_any = false;
    let mut installed = false;
    loop {
        let Some((game, ty, protect, same_alloc)) = find_game(&tried, &mut skipped) else {
            if Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
            continue;
        };
        found_any = true;
        log(&format!(
            "game found at 0x{game:X} (game_scarlett_master.exe 1.0.2.1; {}, code page protection 0x{protect:X}, code in {} allocation as the header)",
            mem_type_name(ty),
            if same_alloc { "the same" } else { "another" }
        ));
        if let Some(line) = settings::reload() {
            log(&line);
        }

        // The hooks: once the code at every hook's place has been as this build has it for 3 s
        // (the runtime may still be setting the code up right after the image appears), and its
        // code page is still live, executable code.
        let mut steady = 0;
        while Instant::now() < deadline {
            steady = if wears::code_ready(game) && game_copy_check(game, wears::APPLY_OUTFIT).2.is_none() {
                steady + 1
            } else {
                0
            };
            if steady >= 12 {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        if steady < 12 {
            log(&format!("the game's code at 0x{game:X} never looked as this build has it: looking for another copy"));
        } else {
            // Only one copy of the mod in a process may place the hooks: the first to claim.
            if let copies::Claim::Theirs(path) = copies::claim() {
                log(&format!("standing down: another Protagonist Swap copy already placed its hooks: {path}"));
                return 0;
            }
            match wears::install(game) {
                Ok(()) => {
                    installed = true;
                    CHOSEN_GAME.store(game, Relaxed);
                    // Only now may the voice's gate open (the swap is really in).
                    settings::set_swap_active();
                    #[cfg(feature="bodymix")]
                    identity::install(game);
                    break;
                }
                // Some hooks are already live in this copy: moving on to another one would leave
                // them calling into a mod set up for a different base.
                Err(e) if hook::wrote_any() => {
                    log(&format!("the hooks were NOT placed, the mod stays off (some were written, so no other copy is tried): {e}"));
                    break;
                }
                Err(e) => log(&format!("the hooks were NOT placed at 0x{game:X}: {e}; looking for another copy")),
            }
        }
        tried.push(game);
        if Instant::now() >= deadline {
            break;
        }
    }
    if !installed {
        if !found_any {
            log("game NOT found within five minutes (another game version?): the mod stays off");
        } else if !hook::wrote_any() {
            log("no copy of the game took the hooks within five minutes: the mod stays off");
        }
        settings::set_swap_failed();
        if !found_any {
            return 0;
        }
    }

    // Vicki's outfit data in memory (`datapatch`): off in this release. Searching the game's
    // memory took over a minute and changed only copies the game does not dress her from (seen
    // on 2026-12-05); look 14's plain skin comes as its own look 15, by the game's composer, in
    // a later version.
    // The menu (configured key), with the menu's keys hidden from the game while it is open.
    if installed {
        log(&iat::install());
        #[cfg(all(feature="bodymix",not(test)))]
        std::thread::spawn(integrated::start);
        std::thread::spawn(ui::run);
    }

    // From now on: the settings file, read again every second.
    loop {
        if let Some(line) = settings::reload() {
            log(&line);
        }
        // Test 22: what "body: theirs" lent to a character's record goes back after a few seconds.
        wears::body_give_back(None, true);
        // Alpha 2.4 test: the wardrobe profiles are read in once and written here, off the game's thread.
        profile::worker_tick();
        if installed { motion::step(); }
        std::thread::sleep(Duration::from_secs(1));
    }
}
/// Walks this process's memory for the start of a mapped image whose PE header is the game's,
/// and returns its base, the header region's type and the code page's protection. Bases in
/// `tried` are passed over. A copy whose code is not live, executable code (a read-only view of
/// the file, say) is passed over too, and logged once (its base is kept in `skipped`). Also
/// returned: whether the code page is in the same allocation as the header, for the log. Headers
/// are read with ReadProcessMemory, so a page that goes away meanwhile is only a failed read.
unsafe fn find_game(tried: &[usize], skipped: &mut Vec<usize>) -> Option<(usize, u32, u32, bool)> {
    let process = GetCurrentProcess();
    let mut addr = 0x10000usize;
    let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
    while addr < 0x7FFF_FFFF_0000 {
        if VirtualQuery(addr as *const c_void, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) == 0 {
            break;
        }
        let base = info.BaseAddress as usize;
        let size = info.RegionSize;
        // Not only allocation starts: a runtime may map the image inside a larger reservation.
        if info.State == MEM_COMMIT
            && info.Protect & (PAGE_NOACCESS | PAGE_GUARD) == 0
            && size >= 0x1000
            && !tried.contains(&base)
            && is_game_header(process, base)
        {
            let (ty, protect, fault, same_alloc) = game_copy_check(base, wears::APPLY_OUTFIT);
            match fault {
                Some(why) => {
                    if !skipped.contains(&base) {
                        skipped.push(base);
                        log(&format!(
                            "passed over a copy of the game at 0x{base:X} ({}, code page protection 0x{protect:X}): {why}",
                            mem_type_name(ty)
                        ));
                    }
                }
                // A copy of the file (Darner keeps one) has the same header: only the mapped
                // image has this build's code at the hooks' places.
                None if wears::code_ready(base) => return Some((base, ty, protect, same_alloc)),
                None => {}
            }
        }
        let next = base.saturating_add(size);
        if next <= addr {
            break;
        }
        addr = next;
    }
    None
}

// The locally verified LMB v0.9.1 conversion preserves title timestamp and RVAs,
// but extends SizeOfImage. Accept only the direct executable, never arbitrary
// memory views, and keep the normal executable/prologue/call checks.
const LMB_NATIVE_SIZE: u32 = 0x0B54_5000;
fn verified_lmb_header(h: &[u8]) -> bool {
    let u16_at = |o: usize| -> Option<u16> { Some(u16::from_le_bytes(h.get(o..o+2)?.try_into().ok()?)) };
    let u32_at = |o: usize| -> Option<u32> { Some(u32::from_le_bytes(h.get(o..o+4)?.try_into().ok()?)) };
    let Some(pe) = u32_at(0x3c).filter(|&p|p < 0x800).map(|p|p as usize) else {return false};
    if h.get(..2)!=Some(b"MZ") || h.get(pe..pe+4)!=Some(b"PE\0\0")
        || u16_at(pe+4)!=Some(GAME_MACHINE) || u32_at(pe+8)!=Some(GAME_TIMESTAMP)
        || u16_at(pe+24)!=Some(0x20b) || u32_at(pe+24+56)!=Some(LMB_NATIVE_SIZE) {return false;}
    let Some(count)=u16_at(pe+6).filter(|&n|n == 15) else{return false};
    let Some(opt)=u16_at(pe+20) else{return false};
    let start=pe+24+usize::from(opt);
    let has=|name:&[u8],rva:u32,exec:bool| (0..usize::from(count)).any(|i|{
        let o=start+i*40;
        h.get(o..o+8)==Some(name) && u32_at(o+12)==Some(rva)
        && u32_at(o+36).is_some_and(|c|(c&0x2000_0000!=0)==exec)
    });
    has(b".nvi\0\0\0\0",0x0B0F6000,true) && has(b".nvid\0\0\0",0x0B0EE000,false)
}
pub(crate) fn lmb_native_image(base: usize) -> bool {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    if base==0 || base!=unsafe{GetModuleHandleW(std::ptr::null())} as usize {return false;}
    let hal:Vec<u16>="larp_hal.dll".encode_utf16().chain([0]).collect();
    if unsafe{GetModuleHandleW(hal.as_ptr())}.is_null(){return false;}
    let mut h=[0u8;4096];
    mem::bytes(base,&mut h)&&verified_lmb_header(&h)
}

/// The base the swap's hooks went in at (0 until then). The voice takes it, so both halves use
/// the same copy of the game.
pub(crate) static CHOSEN_GAME: AtomicUsize = AtomicUsize::new(0);

/// Any of the execute rights a code page may have.
const EXECUTABLE: u32 = PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY;

/// Why a copy's code page is no use, from what VirtualQuery says of it, or `None` when it is
/// live, executable code. Whether the code is in the same allocation as the header is not asked
/// here: a runtime that maps the image section by section gives each section its own allocation,
/// and a read-only view of the file is already turned away as not executable. It is only logged.
fn code_page_fault(state: u32, protect: u32) -> Option<&'static str> {
    if state != MEM_COMMIT {
        Some("its code page is not committed")
    } else if protect & (PAGE_GUARD | PAGE_NOACCESS) != 0 {
        Some("its code page is guarded or not accessible")
    } else if protect & EXECUTABLE == 0 {
        Some("its code is not executable")
    } else {
        None
    }
}

/// The header region's type, the code page's protection, why the copy of the game at `base` is
/// no use (`None` when its code at `base + code_rva` is live, executable code), and whether that
/// code page is in the same allocation as the header (for the log only). Used by the voice's own
/// search as well.
pub(crate) unsafe fn game_copy_check(base: usize, code_rva: usize) -> (u32, u32, Option<&'static str>, bool) {
    let size = std::mem::size_of::<MEMORY_BASIC_INFORMATION>();
    let mut header: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
    let mut code: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
    if VirtualQuery(base as *const c_void, &mut header, size) == 0 {
        return (0, 0, Some("its header is gone"), false);
    }
    if VirtualQuery(base.saturating_add(code_rva) as *const c_void, &mut code, size) == 0 {
        return (header.Type, 0, Some("its code page cannot be queried"), false);
    }
    let fault = code_page_fault(code.State, code.Protect);
    (header.Type, code.Protect, fault, code.AllocationBase == header.AllocationBase)
}

/// The name of a region's type, as the log writes it.
fn mem_type_name(ty: u32) -> &'static str {
    match ty {
        MEM_IMAGE => "IMAGE",
        MEM_MAPPED => "MAPPED",
        MEM_PRIVATE => "PRIVATE",
        _ => "type unknown",
    }
}

unsafe fn is_game_header(process: *mut c_void, base: usize) -> bool {
    if lmb_native_image(base) {return true;}
    let mut h = [0u8; 0x400];
    let mut read = 0usize;
    if ReadProcessMemory(process, base as *const c_void, h.as_mut_ptr().cast(), h.len(), &mut read) == 0
        || read != h.len()
    {
        return false;
    }
    if &h[..2] != b"MZ" {
        return false;
    }
    let pe = u32::from_le_bytes([h[0x3c], h[0x3d], h[0x3e], h[0x3f]]) as usize;
    if pe + 24 + 60 > h.len() || &h[pe..pe + 4] != b"PE\0\0" {
        return false;
    }
    let u16_at = |o: usize| u16::from_le_bytes([h[o], h[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([h[o], h[o + 1], h[o + 2], h[o + 3]]);
    let size = u32_at(pe + 24 + 56);
    u16_at(pe + 4) == GAME_MACHINE
        && u32_at(pe + 8) == GAME_TIMESTAMP
        && (size == GAME_SIZE_OF_IMAGE || size == HUSTLER_SIZE_OF_IMAGE)
}

#[cfg(test)]
mod gamefind_tests {
    use super::*;
    use windows_sys::Win32::System::Memory::{MEM_RESERVE, PAGE_READONLY, PAGE_READWRITE};

    #[test]
    fn code_page_fault_takes_only_live_code() {
        assert_eq!(code_page_fault(MEM_COMMIT, PAGE_EXECUTE_READ), None);
        assert_eq!(code_page_fault(MEM_COMMIT, PAGE_EXECUTE_WRITECOPY), None);
        // A read-only view of the file (#38): readable, the same bytes, but not code.
        assert!(code_page_fault(MEM_COMMIT, PAGE_READONLY).is_some());
        assert!(code_page_fault(MEM_COMMIT, PAGE_READWRITE).is_some());
        assert!(code_page_fault(MEM_RESERVE, 0).is_some());
        assert!(code_page_fault(MEM_COMMIT, PAGE_EXECUTE_READ | PAGE_GUARD).is_some());
    }

    #[test]
    fn game_copy_check_on_this_test_exe() {
        // This test's own code is live code of its exe's image; a heap buffer is not code.
        let here = game_copy_check_on_this_test_exe as *const () as usize;
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        unsafe { VirtualQuery(here as *const c_void, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) };
        let image = info.AllocationBase as usize;
        let (ty, _, fault, same_alloc) = unsafe { game_copy_check(image, here - image) };
        assert_eq!((mem_type_name(ty), fault, same_alloc), ("IMAGE", None, true));
        let data = vec![0u8; 0x10000];
        let at = data.as_ptr() as usize;
        assert!(unsafe { game_copy_check(at, 0) }.2.is_some());
    }
}


fn runnable(state: u32, protection: u32) -> bool {
    use windows_sys::Win32::System::Memory::{
        PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY,
    };
    state == MEM_COMMIT && protection & PAGE_GUARD == 0
        && matches!(protection & 0xff, PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY)
}

fn executable_game(base: usize) -> bool {
    let Some(address) = base.checked_add(wears::APPLY_OUTFIT) else { return false };
    // SAFETY: read metadata only. Never change permissions to qualify a candidate.
    unsafe {
        let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
        let size = std::mem::size_of_val(&info);
        VirtualQuery(address as *const c_void, &mut info, size) == size
            && runnable(info.State, info.Protect)
    }
}

#[cfg(test)]
mod mapping_tests {
    use super::*;
    use windows_sys::Win32::System::Memory::*;
    #[test]
    fn lmb_native_header_requires_exact_layout() {
        let mut h=[0u8;4096];
        let pe=0x80usize;
        h[..2].copy_from_slice(b"MZ");
        h[0x3c..0x40].copy_from_slice(&(pe as u32).to_le_bytes());
        h[pe..pe+4].copy_from_slice(b"PE\0\0");
        h[pe+4..pe+6].copy_from_slice(&GAME_MACHINE.to_le_bytes());
        h[pe+6..pe+8].copy_from_slice(&15u16.to_le_bytes());
        h[pe+8..pe+12].copy_from_slice(&GAME_TIMESTAMP.to_le_bytes());
        h[pe+20..pe+22].copy_from_slice(&240u16.to_le_bytes());
        h[pe+24..pe+26].copy_from_slice(&0x20bu16.to_le_bytes());
        h[pe+80..pe+84].copy_from_slice(&LMB_NATIVE_SIZE.to_le_bytes());
        let first=pe+24+240;
        h[first..first+8].copy_from_slice(b".nvi\0\0\0\0");
        h[first+12..first+16].copy_from_slice(&0x0b0f6000u32.to_le_bytes());
        h[first+36..first+40].copy_from_slice(&0x20000000u32.to_le_bytes());
        let second=first+40;
        h[second..second+8].copy_from_slice(b".nvid\0\0\0");
        h[second+12..second+16].copy_from_slice(&0x0b0ee000u32.to_le_bytes());
        assert!(verified_lmb_header(&h));
        h[second+12]^=1;
        assert!(!verified_lmb_header(&h));
        h[second+12]^=1;
        h[pe+80]^=1;
        assert!(!verified_lmb_header(&h));
        if let Ok(path)=std::env::var("BODYMIX_LMB_NATIVE_EXE") {
            use std::io::Read;
            std::fs::File::open(path).unwrap().read_exact(&mut h).unwrap();
            assert!(verified_lmb_header(&h),"locally converted Native executable");
        }
    }
    #[test]
    fn skip_data_views_and_inaccessible_pages() {
        for mode in [PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY, PAGE_NOACCESS,
                     PAGE_EXECUTE_READ | PAGE_GUARD] {
            assert!(!runnable(MEM_COMMIT, mode));
        }
        assert!(!runnable(MEM_RESERVE, PAGE_EXECUTE_READ));
        for mode in [PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY] {
            assert!(runnable(MEM_COMMIT, mode));
        }
    }

    #[test]
    fn windows_distinguishes_code_and_data() {
        static DATA: u8 = 1;
        let offset = wears::APPLY_OUTFIT;
        assert!(!executable_game((&DATA as *const u8 as usize) - offset));
        assert!(executable_game((runnable as *const () as usize) - offset));
        assert!(!executable_game(usize::MAX));
    }
}
