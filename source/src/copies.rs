//! Other copies of Protagonist Swap: the ones lying on disk where the host loads mods from, and a
//! claim per process so that two copies loaded at once never both place their hooks.
//!
//! The claim is a small named mapping, `Local\ProtagonistSwap-<pid>`, holding one owner word and
//! the owner's path. The first copy to set the word (from 0 to its own module base, atomically)
//! owns the hooks; any other copy stands down. A mapping that cannot be made means no guard at
//! all: the copy then goes on as 3.1 did. Copies older than this one know nothing of the
//! mapping, so only the list on disk and the menu's warning help against them.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::*};
use std::sync::OnceLock;
use std::time::{Duration, Instant, UNIX_EPOCH};

use windows_sys::Win32::Foundation::{GetLastError, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Memory::{CreateFileMappingW, MapViewOfFile, FILE_MAP_ALL_ACCESS, PAGE_READWRITE};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;

/// This DLL's module base, set by DllMain: the id a copy claims with (unique in the process).
pub(crate) static SELF_MODULE: AtomicUsize = AtomicUsize::new(0);

/// The longest owner path kept, in UTF-16 units.
const PATH_MAX: usize = 1024;

/// What the shared mapping holds. All copies see the same bytes, each through its own view.
#[repr(C)]
pub(crate) struct Shared {
    /// 0 while nobody has claimed; then the owner's module base.
    owner: AtomicU64,
    /// The owner's path length, set once the path is written (0 until then).
    path_len: AtomicU32,
    _pad: u32,
    /// Written once, by the copy that won the claim, before `path_len`.
    path: std::cell::UnsafeCell<[u16; PATH_MAX]>,
}

// SAFETY: `path` is written only by the claim's winner, before `path_len` is set (Release), and
// read only after `path_len` is seen set (Acquire).
unsafe impl Sync for Shared {}

/// The answer to a claim.
#[derive(Debug, PartialEq)]
pub(crate) enum Claim {
    /// This copy owns the hooks (it claimed now or earlier).
    Ours,
    /// Another copy claimed first; its path.
    Theirs(String),
    /// No mapping: no guard, so this copy goes on as 3.1 did.
    NoGuard,
}

/// The mapping's view, made once (`None` if it could not be made).
static VIEW: OnceLock<Option<usize>> = OnceLock::new();

/// Makes or opens this process's mapping. Returns a line for the log when it failed.
pub(crate) fn open() -> Option<String> {
    let mut why = None;
    VIEW.get_or_init(|| {
        let name: Vec<u16> = format!("Local\\ProtagonistSwap-{}\0", unsafe { GetCurrentProcessId() }).encode_utf16().collect();
        let size = std::mem::size_of::<Shared>() as u32;
        // SAFETY: a pagefile-backed mapping of our own; a new one starts zeroed. The handle is
        // kept open for the life of the process, so the name stays for later copies.
        let m = unsafe { CreateFileMappingW(INVALID_HANDLE_VALUE, std::ptr::null(), PAGE_READWRITE, 0, size, name.as_ptr()) };
        if m.is_null() {
            why = Some(format!("copy guard: CreateFileMapping error {}: going on without it, as 3.1 does", unsafe { GetLastError() }));
            return None;
        }
        let v = unsafe { MapViewOfFile(m, FILE_MAP_ALL_ACCESS, 0, 0, size as usize) };
        if v.Value.is_null() {
            why = Some(format!("copy guard: MapViewOfFile error {}: going on without it, as 3.1 does", unsafe { GetLastError() }));
            return None;
        }
        Some(v.Value as usize)
    });
    why
}

fn shared() -> Option<&'static Shared> {
    // SAFETY: the view is at least `Shared`'s size, page aligned, and never unmapped.
    VIEW.get().copied().flatten().map(|v| unsafe { &*(v as *const Shared) })
}

fn my_id() -> u64 {
    SELF_MODULE.load(Relaxed) as u64
}

fn my_path() -> String {
    crate::SELF_PATH.get().map_or(String::new(), |p| p.display().to_string())
}

/// Claims the hooks for this copy (see `Claim`). Called first by the worker as it starts (the
/// first copy loaded owns), then again by the voice before its hooks and by the worker before
/// the swap's; every later call by the same copy is `Ours` again.
pub(crate) fn claim() -> Claim {
    match shared() {
        Some(s) if my_id() != 0 => claim_in(s, my_id(), &my_path()),
        _ => Claim::NoGuard,
    }
}

fn claim_in(s: &Shared, me: u64, path: &str) -> Claim {
    match s.owner.compare_exchange(0, me, SeqCst, SeqCst) {
        Ok(_) => {
            let w: Vec<u16> = path.encode_utf16().take(PATH_MAX).collect();
            // SAFETY: only the copy that won the claim writes the path, once, before path_len.
            let at = s.path.get() as *mut u16;
            unsafe { std::ptr::copy_nonoverlapping(w.as_ptr(), at, w.len()) };
            s.path_len.store(w.len().max(1) as u32, Release);
            Claim::Ours
        }
        Err(owner) if owner == me => Claim::Ours,
        Err(_) => Claim::Theirs(owner_path(s)),
    }
}

/// The owner's path; it may still be on its way in, so this waits up to half a second for it.
fn owner_path(s: &Shared) -> String {
    let until = Instant::now() + Duration::from_millis(500);
    loop {
        let n = s.path_len.load(Acquire) as usize;
        if n != 0 {
            // SAFETY: the path is complete once path_len is set, and never written again.
            let path = unsafe { &*s.path.get() };
            return String::from_utf16_lossy(&path[..n.min(PATH_MAX)]);
        }
        if Instant::now() >= until {
            return "(its path is not known)".to_string();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

// ---- On disk ----------------------------------------------------------------------------------

/// The warning for the menu, once another copy has been seen on disk.
static WARNING: OnceLock<String> = OnceLock::new();

/// The menu's warning line, if another copy was found.
pub(crate) fn warning() -> Option<&'static str> {
    WARNING.get().map(|s| s.as_str())
}

/// Whether a file name looks like a copy of this mod: a .dll or .asi whose name has
/// "protagonist" or "pswap" in it, whatever the case. A bare "swap" is not enough: other mods
/// (PedSwap.asi, ModelSwap.dll) must never be called a copy of this one.
fn is_candidate(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    (n.ends_with(".dll") || n.ends_with(".asi")) && (n.contains("protagonist") || n.contains("pswap"))
}

/// One file found.
#[derive(Debug)]
struct Found {
    path: PathBuf,
    size: u64,
    modified: String,
    this: bool,
}

/// A path as the user knows it: without the "\\?\" that canonicalize puts in front.
fn plain(p: &Path) -> String {
    let s = p.display().to_string();
    s.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(s)
}

fn same_path(a: &Path, b: &Path) -> bool {
    plain(a).eq_ignore_ascii_case(&plain(b))
}

/// A file's size and when it was last changed (UTC), from its directory entry only: the DLL is
/// some 800 MB, so its bytes are never read.
fn size_and_time(p: &Path) -> (u64, String) {
    match std::fs::metadata(p) {
        Ok(m) => {
            let secs = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            (m.len(), format!("{} UTC", crate::voice::utc_text(secs)))
        }
        Err(_) => (0, "unknown".to_string()),
    }
}

/// The candidate files in `dirs` (each folder once), with `self_path` marked and always listed
/// when its folder is one of them, whatever its name (winmm.dll, say).
fn scan(dirs: &[PathBuf], self_path: &Path) -> Vec<Found> {
    let me = std::fs::canonicalize(self_path).unwrap_or_else(|_| self_path.to_path_buf());
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut found = Vec::new();
    for dir in dirs {
        let Ok(dir) = std::fs::canonicalize(dir) else { continue };
        if seen.iter().any(|d| same_path(d, &dir)) {
            continue;
        }
        seen.push(dir.clone());
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut here: Vec<Found> = entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter_map(|e| {
                let path = e.path();
                let this = same_path(&path, &me);
                if !this && !is_candidate(&e.file_name().to_string_lossy()) {
                    return None;
                }
                let (size, modified) = size_and_time(&path);
                Some(Found { path, size, modified, this })
            })
            .collect();
        here.sort_by_key(|f| plain(&f.path).to_ascii_lowercase());
        found.extend(here);
    }
    found
}

/// The folders the host may load this mod from: LARP_MODS_DIR, the host's mods folder, the
/// host's own folder (winmm.dll), the mods folder one up (larp and Larp More Better keep the exe
/// in bin), and this DLL's own folder.
fn mod_dirs(host: &Path, self_path: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(d) = std::env::var_os("LARP_MODS_DIR").filter(|d| !d.is_empty()) {
        dirs.push(PathBuf::from(d));
    }
    if let Some(exe_dir) = host.parent() {
        dirs.push(exe_dir.join("mods"));
        dirs.push(exe_dir.to_path_buf());
        dirs.push(exe_dir.join("..").join("mods"));
    }
    if let Some(own) = self_path.parent() {
        dirs.push(own.to_path_buf());
    }
    dirs
}

/// The warning shown in the menu for the other copies, or `None` when there are none.
fn warning_for(found: &[Found]) -> Option<String> {
    let others: Vec<String> = found.iter().filter(|f| !f.this).map(|f| plain(&f.path)).collect();
    (!others.is_empty()).then(|| format!("Another copy of Protagonist Swap was found: {}. Delete it and restart.", others.join(", ")))
}

/// The log's lines about this copy and every copy on disk; remembers the menu's warning.
pub(crate) fn report(host: &Path) -> Vec<String> {
    let Some(self_path) = crate::SELF_PATH.get() else { return Vec::new() };
    let (size, modified) = size_and_time(self_path);
    let mut lines = vec![format!("self: {} version {}, {size} bytes, modified {modified}", self_path.display(), crate::VERSION)];
    let found = scan(&mod_dirs(host, self_path), self_path);
    for f in &found {
        lines.push(format!(
            "copy on disk: {} {} {}{}",
            plain(&f.path),
            f.size,
            f.modified,
            if f.this { " (this one)" } else { "" }
        ));
    }
    if let Some(w) = warning_for(&found) {
        lines.push(format!("WARNING: {w}"));
        let _ = WARNING.set(w);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Box<Shared> {
        // SAFETY: all zero bytes are a valid, unclaimed `Shared`.
        unsafe { Box::new(std::mem::zeroed()) }
    }

    #[test]
    fn first_claim_wins_and_the_second_stands_down() {
        let s = fresh();
        assert_eq!(claim_in(&s, 0x1000, r"C:\a\protagonist-swap.dll"), Claim::Ours);
        // The same copy again: still ours.
        assert_eq!(claim_in(&s, 0x1000, r"C:\a\protagonist-swap.dll"), Claim::Ours);
        assert_eq!(claim_in(&s, 0x2000, r"C:\b\protagonist-swap (1).dll"), Claim::Theirs(r"C:\a\protagonist-swap.dll".to_string()));
        assert_eq!(s.owner.load(SeqCst), 0x1000);
    }

    #[test]
    fn claims_from_two_threads_have_one_winner() {
        for _ in 0..50 {
            let s: &'static Shared = Box::leak(fresh());
            let a = std::thread::spawn(move || claim_in(s, 0x1000, "a"));
            let b = std::thread::spawn(move || claim_in(s, 0x2000, "b"));
            let (a, b) = (a.join().unwrap(), b.join().unwrap());
            let ours = [&a, &b].iter().filter(|c| ***c == Claim::Ours).count();
            assert_eq!(ours, 1, "{a:?} {b:?}");
        }
    }

    #[test]
    fn candidate_names() {
        assert!(is_candidate("protagonist-swap.dll"));
        assert!(is_candidate("Protagonist-Swap (1).DLL"));
        assert!(is_candidate("pswap.asi"));
        assert!(!is_candidate("old_swap.dll"));
        assert!(!is_candidate("PedSwap.asi"));
        assert!(!is_candidate("ModelSwap.dll"));
        assert!(!is_candidate("protagonist-swap.dll.before-3.1"));
        assert!(!is_candidate("protagonist-swap.log"));
        assert!(!is_candidate("vicki-voice.dll"));
        assert!(!is_candidate("winmm.dll"));
    }

    #[test]
    fn scan_lists_copies_once_and_marks_this_one() {
        let dir = std::env::temp_dir().join(format!("pswap-copies-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["winmm.dll", "protagonist-swap.dll", "protagonist-swap.dll.before-3.1", "other.dll"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let me = dir.join("winmm.dll");
        // The same folder twice (once by another spelling): listed once.
        let found = scan(&[dir.clone(), dir.join(".").join("..").join(dir.file_name().unwrap()), dir.join("missing")], &me);
        let names: Vec<(String, bool)> =
            found.iter().map(|f| (f.path.file_name().unwrap().to_string_lossy().into_owned(), f.this)).collect();
        assert_eq!(names, [("protagonist-swap.dll".to_string(), false), ("winmm.dll".to_string(), true)]);
        assert_eq!(found[0].size, 1);
        assert!(found[0].modified.ends_with(" UTC"));
        let w = warning_for(&found).unwrap();
        assert!(w.starts_with("Another copy of Protagonist Swap was found: ") && w.ends_with("protagonist-swap.dll. Delete it and restart."), "{w}");
        assert!(warning_for(&found[1..]).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
