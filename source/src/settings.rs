//! The mod's settings: `protagonist-swap.ini` beside the DLL, read again every second while the game
//! runs, and set from the menu (which writes the file). For each of the two leads: which
//! character's look they wear, and which of that character's looks.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::Relaxed};

use windows_sys::Win32::Globalization::{CP_ACP, MultiByteToWideChar};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wardrobe {
    Off,
    On,
    Auto,
}

/// A character a lead can wear the look of: the name in the file, the name in the menu, and the
/// game's 64-bit key of the character's model (0: the lead as the game has them). The keys are
/// those of Menyoo DX12 3.1.0's names.json (MIT), whose keys for cs_vicki and the two leads are
/// the ones this mod had already.
pub struct Character {
    pub id: &'static str,
    pub name: &'static str,
    pub key: u64,
    /// b'f' a woman, b'm' a man, b'?' not told by the name; 0 for the lead.
    pub kind: u8,
}

/// The leads: 0 Lucia, 1 Jason.
pub const LEADS: usize = 2;

/// The characters seen working for each lead (by id), in the order the menu has had them: the
/// "main cast", first in the lead's list. Everyone else of `roster::ALL` follows, for both leads
/// alike (asked for on Discord, 2026-12-06 and 07: Mia, Kat, "Mathias" = cs_mattia, and a man for
/// Lucia or a woman for Jason): the lead's own kind by name, then those whose name does not tell,
/// then the other kind. The other kind is experimental: a man's look on Lucia's own skeleton has
/// stretched hands (the user, 2026-12-07); women on Lucia and men on Jason looked right. One
/// that cannot be worn is said so in the menu.
const TESTED: [&[&str]; LEADS] = [&["vicki", "mandy", "baelux", "roxy"], &["cal", "boobie", "drequan", "raul", "brian"]];
const OWN_KIND: [u8; LEADS] = [b'f', b'm'];
/// The leads' own models (player_story000_00 and _01). Each lead is offered the other one, at
/// the end of the main cast (asked for on 2026-12-07: "why can't Lucy be Jason and Jason Lucia"):
/// in Lucia's list "jason" is Jason the character, in Jason's "lucia" is Lucia.
pub const LEAD_KEYS: [u64; LEADS] = [0x6b13_b6b4_3f95_9856, 0xfbf1_dae4_1545_b75d];
static ROSTERS: [OnceLock<Vec<Character>>; LEADS] = [OnceLock::new(), OnceLock::new()];

/// The groups of a lead's list, in the list's order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Group {
    Own,
    Main,
    Same,
    Unknown,
    Other,
}

/// The characters offered for a lead: the lead, the main cast, then all the others by group.
pub fn roster(lead: usize) -> &'static [Character] {
    ROSTERS[lead].get_or_init(|| {
        let all = crate::roster::ALL;
        let make = |c: &(&'static str, &'static str, u64, u8)| Character { id: c.0, name: c.1, key: c.2, kind: c.3 };
        let mut list = vec![Character { id: ["lucia", "jason"][lead], name: ["Lucia (herself)", "Jason (himself)"][lead], key: 0, kind: 0 }];
        list.extend(TESTED[lead].iter().filter_map(|id| all.iter().find(|c| c.0 == *id)).map(make));
        list.push(Character { id: ["jason", "lucia"][lead], name: ["Jason", "Lucia"][lead], key: LEAD_KEYS[1 - lead], kind: OWN_KIND[1 - lead] });
        let rest = |kind: u8| all.iter().filter(move |c| c.3 == kind && !TESTED[lead].contains(&c.0));
        let other = if lead == 0 { b'm' } else { b'f' };
        list.extend(rest(OWN_KIND[lead]).map(make));
        list.extend(rest(b'?').map(make));
        list.extend(rest(other).map(make));
        list
    })
}

/// The group of the character at `index` of a lead's list.
pub fn group(lead: usize, index: usize) -> Group {
    let list = roster(lead);
    let kind = list[index.min(list.len() - 1)].kind;
    if index == 0 {
        Group::Own
    } else if index <= TESTED[lead].len() + 1 {
        Group::Main
    } else if kind == OWN_KIND[lead] {
        Group::Same
    } else if kind == b'?' {
        Group::Unknown
    } else {
        Group::Other
    }
}

/// How many of a lead's list Left and Right step through on the "plays as" row: the lead and
/// the main cast. Everyone else is reached through the picker.
pub fn quick(lead: usize) -> usize {
    2 + TESTED[lead].len()
}

/// Whether the character at `index` of a lead's list is of the other kind than the lead (a man
/// for Lucia, a woman for Jason), as far as the names tell: experimental on the lead's skeleton.
pub fn other_kind(lead: usize, index: usize) -> bool {
    let list = roster(lead);
    let kind = list[index.min(list.len() - 1)].kind;
    index != 0 && kind != b'?' && kind != OWN_KIND[lead]
}

/// The characters a lead was last given in the picker (ids, newest first, five at most), kept
/// in the file: the picker shows them first.
static RECENT: Mutex<[Vec<&'static str>; LEADS]> = Mutex::new([Vec::new(), Vec::new()]);
/// VERY EXPERIMENTAL: a lead is built from the character's own model, skeleton and all, where
/// otherwise the lead keeps their own model and wears the character's look. One switch for both
/// leads, at the bottom of the menu (until alpha 2.3 it was a lead's "Body" row). Off unless the
/// file's `characters_own_body` or the menu says so. The old `lucia_body` and `jason_body` lines
/// are not read any more, so an update starts with it off. See `wears::build_entered`.
static OWN_BODY: AtomicBool = AtomicBool::new(false);
static NATIVE_WARDROBE: AtomicBool=AtomicBool::new(true);
pub fn native_wardrobe()->bool{NATIVE_WARDROBE.load(Relaxed)}
static NATIVE_LOCOMOTION: AtomicBool=AtomicBool::new(true);
pub fn native_locomotion()->bool{NATIVE_LOCOMOTION.load(Relaxed)}
/// TEST 22: whose moves (the brawling style) a lead built from a character's model gets:
/// 0 the lead's own, 1 the other lead's, 2 the character's own. See `wears::body_lend`.
static MOVES: [AtomicU8; LEADS] = [AtomicU8::new(0), AtomicU8::new(0)];

/// Alpha 2.2: the key that opens and closes the menu (`menu_key` in the file: F1 to F12, or a
/// Windows virtual-key code like 0x77). Page Up unless the file says otherwise.
static MENU_KEY: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(DEFAULT_MENU_KEY);

/// 3.1.1: the menu key when the file names none. It was F5 up to 3.1, but F5 is also the on-foot
/// key of VODKA and Hustler, so one press did both. Page Up is free in both (Insert is ViceHook's plugin reload and OptiScaler's overlay key).
#[cfg(not(feature = "bodymix"))]
pub const DEFAULT_MENU_KEY: u16 = 0x21; // PageUp
#[cfg(feature = "bodymix")]
pub const DEFAULT_MENU_KEY: u16 = 0x22; // PageDown (BodyMix)

/// The old default. A file that says "menu_key = F5" and has no `menu_key_migrated` line was
/// written by 3.1 or earlier, where F5 was only ever the default, so it is moved to the new
/// default once, and the file is written again with the line. After that F5 is a key like any
/// other: a user who wants it back can pick it or write it in.
const OLD_MENU_KEY: u16 = 0x74;

/// Whether the file has been written by 3.1.1 or later (its `menu_key_migrated = yes` line, read
/// or written), so that F5 in it was the user's own choice.
static MENU_KEY_MIGRATED: AtomicBool = AtomicBool::new(false);

/// Whether "menu_key = F5" has been read as Page Up and said in the log (once while the game runs).
static MENU_KEY_MOVED_SAID: AtomicBool = AtomicBool::new(false);

/// Whether the menu should still say that its key moved from F5 to Page Up (until it is closed).
static MENU_KEY_NOTICE: AtomicBool = AtomicBool::new(false);

pub fn menu_key() -> u16 {
    MENU_KEY.load(Relaxed)
}

/// Whether the menu should still say that its key moved from F5 to Page Up.
pub fn menu_key_notice() -> bool {
    MENU_KEY_NOTICE.load(Relaxed)
}

/// The notice has been shown in a menu that was then closed, or a key was picked: no more of it.
pub fn menu_key_notice_seen() {
    MENU_KEY_NOTICE.store(false, Relaxed);
}

/// The menu key from the file's `menu_key` line, and whether it was moved from F5 just now (the
/// file must then be written again). F5 in a file not yet `migrated` (the old default) becomes
/// Page Up, with one line in the log and the menu's notice; a key it does not know is the default.
fn menu_key_from_file(v: &str, migrated: bool) -> (u16, bool) {
    match parse_menu_key(v) {
        Some(OLD_MENU_KEY) if !migrated => {
            if !MENU_KEY_MOVED_SAID.swap(true, Relaxed) {
                MENU_KEY_NOTICE.store(true, Relaxed);
                crate::log(&format!("settings: the menu key is now {} (F5 is also the on-foot key on VODKA and Hustler); press it to open the menu and change it under Menu key", key_name(DEFAULT_MENU_KEY)));
            }
            (DEFAULT_MENU_KEY, true)
        }
        Some(k) => (k, false),
        None => (DEFAULT_MENU_KEY, false),
    }
}

/// Named keys besides F1-F12, A-Z, 0-9 and Numpad0-9.
const KEY_NAMES: [(u16, &str); 13] = [
    (0x2D, "Insert"), (0x2E, "Delete"), (0x24, "Home"), (0x23, "End"), (0x21, "PageUp"), (0x22, "PageDown"),
    (0x13, "Pause"), (0x91, "ScrollLock"), (0x09, "Tab"), (0x08, "Backspace"), (0xC0, "Tilde"), (0x6A, "NumpadMultiply"), (0x6D, "NumpadMinus"),
];

/// A key's name for the menu and the file: "F8", "Insert", "M", "Numpad5", or the code as "0x77".
pub fn key_name(k: u16) -> String {
    match k {
        0x70..=0x7B => format!("F{}", k - 0x6F),
        0x41..=0x5A | 0x30..=0x39 => (k as u8 as char).to_string(),
        0x60..=0x69 => format!("Numpad{}", k - 0x60),
        _ => KEY_NAMES.iter().find(|n| n.0 == k).map_or_else(|| format!("{k:#04x}"), |n| n.1.to_string()),
    }
}

pub fn menu_key_name() -> String {
    key_name(menu_key())
}

/// Whether a key may open the menu: not the keys the menu itself uses (arrows, Enter, Escape),
/// not mouse buttons, Shift, Ctrl, Alt or the Windows keys.
pub fn key_allowed(k: u16) -> bool {
    (0x08..=0xFE).contains(&k) && !matches!(k, 0x0D | 0x1B | 0x25..=0x28 | 0x10..=0x12 | 0xA0..=0xA5 | 0x5B | 0x5C)
}

/// Whether a key may be picked in the menu as its key: an allowed key, but not F5 until the file
/// has its `menu_key_migrated` line, as it would be read back as Page Up (see [`OLD_MENU_KEY`]).
pub fn key_choosable(k: u16) -> bool {
    key_allowed(k) && (k != OLD_MENU_KEY || MENU_KEY_MIGRATED.load(Relaxed))
}

/// The game's folder, from the file's `game_dir` line: where the characters' pictures are read
/// from (`pics`) when the runtime does not say where the game is. Empty: not given.
static GAME_DIR: Mutex<String> = Mutex::new(String::new());

pub fn game_dir() -> String {
    GAME_DIR.lock().map(|d| d.clone()).unwrap_or_default()
}

fn parse_menu_key(v: &str) -> Option<u16> {
    let v = v.trim();
    let k = if let Some(hex) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        u16::from_str_radix(hex, 16).ok()?
    } else {
        (0x08..=0xFEu16).find(|k| key_name(*k).eq_ignore_ascii_case(v))?
    };
    key_allowed(k).then_some(k)
}

/// Sets the menu key (from the menu's "Menu key" row) and writes the file.
pub fn set_menu_key(k: u16) {
    if !key_choosable(k) {
        return;
    }
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    MENU_KEY.store(k, Relaxed);
    menu_key_notice_seen();
    save();
}

pub fn moves(lead: usize) -> u8 {
    MOVES[lead].load(Relaxed).min(2)
}

fn moves_text(lead: usize) -> &'static str {
    ["own", "other", "theirs"][moves(lead) as usize]
}

/// TEST 25: further words of a lead's model record (offsets) lent with Body: Theirs, from the ini
/// line `lend_extra` (hex offsets, comma separated): to find the one behind the health bar.
static LEND_EXTRA: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Test 28: the full spoof found on 2026-12-09 (every word of the lead's record that loads safely
/// on a character's body; 1c0 among them cures the red health bar). Used when the ini names none.
const LEND_DEFAULT: [usize; 19] = [0x170, 0x17c, 0x1fc, 0x218, 0x228, 0x240, 0x244, 0x19c, 0x1c0, 0x1cc, 0x1d4, 0x1d8, 0x204, 0x208, 0x234, 0x268, 0x26c, 0x288, 0x294];

pub fn lend_extra() -> Vec<usize> {
    let v = LEND_EXTRA.lock().map(|v| v.clone()).unwrap_or_default();
    if v.is_empty() { LEND_DEFAULT.to_vec() } else { v }
}

fn lend_extra_text() -> String {
    lend_extra().iter().map(|o| format!("{o:x}")).collect::<Vec<_>>().join(", ")
}

pub fn set_moves(lead: usize, moves: u8) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    MOVES[lead].store(moves.min(2), Relaxed);
    save();
}

/// Instant wardrobe (alpha 2.4 test): what the mod does to the game's outfit registry right after
/// a character switch in the menu, so that the wardrobe, the shops and body armour work without a save
/// and load. See `wears::Lead::switched`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Instant {
    /// Nothing (as alpha 2.4).
    Off,
    /// Only the registry writes: the new look's body into the lead's BASE, its clothes into the
    /// current outfit (and, with profiles on, a profile given back).
    Store,
    /// Only the mod's own per-session resets for that lead, as at a load.
    Reset,
    /// Both (the default).
    On,
}

impl Instant {
    pub fn stores(self) -> bool {
        matches!(self, Instant::Store | Instant::On)
    }
    pub fn resets(self) -> bool {
        matches!(self, Instant::Reset | Instant::On)
    }
}

/// Wardrobe profiles per character: on (kept and given back at a switch), capture (only written
/// to files, nothing given back) or off.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Profiles {
    Off,
    Capture,
    On,
}

static INSTANT: AtomicU8 = AtomicU8::new(3);
/// Capture by default until giving profiles back has been run in the game (review of test 1:
/// `on` empties the lead's saved outfits at a switch).
static PROFILES: AtomicU8 = AtomicU8::new(2);
/// After a profile is given back: 0 the player is dressed in the look again (as the plan had it),
/// 1 the game dresses the lead from its own registry (`0x27718b0`, head-gear byte 0), the
/// default: with the look, the scripts' repeated STORE of the ped's outfit would write the look
/// over the current outfit just given back (INFERRED from test 25's 58 STOREs in 30 s).
static PROFILE_DRESS: AtomicU8 = AtomicU8::new(1);

/// `instant_wardrobe` as written in the file; `None` for a word it does not know.
pub fn parse_instant(v: &str) -> Option<Instant> {
    match v.trim().to_ascii_lowercase().as_str() {
        "on" | "1" | "yes" => Some(Instant::On),
        "store" => Some(Instant::Store),
        "reset" => Some(Instant::Reset),
        "off" | "0" | "no" => Some(Instant::Off),
        _ => None,
    }
}

/// `wardrobe_profiles` as written in the file; `None` for a word it does not know.
pub fn parse_profiles(v: &str) -> Option<Profiles> {
    match v.trim().to_ascii_lowercase().as_str() {
        "on" | "1" | "yes" => Some(Profiles::On),
        "capture" => Some(Profiles::Capture),
        "off" | "0" | "no" => Some(Profiles::Off),
        _ => None,
    }
}

pub fn instant() -> Instant {
    [Instant::Off, Instant::Store, Instant::Reset, Instant::On][INSTANT.load(Relaxed).min(3) as usize]
}

pub fn profiles() -> Profiles {
    [Profiles::Off, Profiles::Capture, Profiles::On][PROFILES.load(Relaxed).min(2) as usize]
}

/// Whether a profile given back is put on by the game's own dress from its registry.
pub fn profile_dress_registry() -> bool {
    PROFILE_DRESS.load(Relaxed) == 1
}

fn instant_text() -> &'static str {
    ["off", "store", "reset", "on"][INSTANT.load(Relaxed).min(3) as usize]
}

fn profiles_text() -> &'static str {
    ["off", "capture", "on"][PROFILES.load(Relaxed).min(2) as usize]
}

fn profile_dress_text() -> &'static str {
    if profile_dress_registry() { "registry" } else { "look" }
}

/// The places in a lead's list of the characters last picked for them.
pub fn recent(lead: usize) -> Vec<usize> {
    let ids = RECENT.lock().map(|r| r[lead].clone()).unwrap_or_default();
    ids.iter().filter_map(|id| roster(lead).iter().position(|c| c.id == *id)).collect()
}

fn recent_text(lead: usize) -> String {
    RECENT.lock().map(|r| r[lead].join(", ")).unwrap_or_default()
}

/// Whether the experimental switch is on, whoever the leads play as.
pub fn own_body() -> bool {
    OWN_BODY.load(Relaxed)
}

/// Whether the lead is to be built from the character's own model: the switch is on, and the lead
/// plays as a character who is neither themselves nor the other lead.
pub fn body_theirs(lead: usize) -> bool {
    let key = character(lead).key;
    own_body() && key != 0 && !LEAD_KEYS.contains(&key)
}

/// Live wardrobe is limited to supported Lucia replacements.
pub fn supports_live(index: usize) -> bool {
    index == 0 && body_theirs(0) && matches!(character(0).id, "mandy" | "vicki")
}
/// Both leads start as themselves; a character is chosen in the menu.
static CHARACTER: [AtomicUsize; LEADS] = [AtomicUsize::new(0), AtomicUsize::new(0)];
static LOOK: [AtomicUsize; LEADS] = [AtomicUsize::new(0), AtomicUsize::new(0)];
/// On unless the file says off: Lucia's 2 (the wardrobe's things go on, an outfit made for
/// Lucia herself does not), Jason's 1.
static WARDROBE: [AtomicU8; LEADS] = [AtomicU8::new(2), AtomicU8::new(1)];
static RESTORE: AtomicBool = AtomicBool::new(false);
/// "Swap places" (alpha 1.3): the character a lead plays as is shown as that lead wherever the
/// game has them, so that no scene shows the same character twice (off unless the file or the
/// menu says on).
static PLACES: AtomicBool = AtomicBool::new(false);
/// Whether Lucia has ever played as another character with this settings file. Only then does
/// the mod give her her own look back when she is herself again (`wears::Lead::worn`, "the way
/// back"). Before alpha 1.3.1 that ran for everyone, also with nothing chosen yet: a report of
/// 2026-12-06 (alpha 1.2 and 1.3, another build of the runtime, nobody chosen) crashed at every
/// load right after the mod had read an outfit of Lucia's own with only her head in it, which
/// that rule took for one made as another character.
static SWAPPED: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
/// Master switch for both voice packs. The legacy ini key is vicki_voice.
static VOICE: AtomicBool = AtomicBool::new(true);
/// The gate as last logged: 0 original, 2 Vicki, 3 Mandy, 255 not initialized.
static VOICE_LOGGED: AtomicU8 = AtomicU8::new(255);
/// Held while the file is read or written, so that a read never puts back what the menu has
/// just changed.
static FILE: Mutex<()> = Mutex::new(());

/// Whether vicki_voice is on in the file or the menu (the gate needs more, see [`voice_route`]).
pub fn voice() -> bool {
    VOICE.load(Relaxed)
}

/// Whether the swap's own hooks went in ([`set_swap_active`]). If they never do, Lucia is shown
/// as herself, so she must not speak as Vicki either.
static SWAP_ACTIVE: AtomicBool = AtomicBool::new(false);
/// Whether the swap gave up placing its hooks ([`set_swap_failed`]). Until then an OFF gate only
/// means the hooks are not in yet.
static SWAP_FAILED: AtomicBool = AtomicBool::new(false);

/// Works the gate out from the current settings, hands it to the voice's hooks (one atomic,
/// read on every read) and logs it when it changed (also in vicki-voice.log). Called after every
/// read of the file and every change from the menu.
fn update_voice_gate() {
    let swap = SWAP_ACTIVE.load(Relaxed);
    let route = voice_route(MODE.load(Relaxed), swap, voice(), restore(), character(0).id);
    crate::voice::GATE.store(route, std::sync::atomic::Ordering::Release);
    if VOICE_LOGGED.swap(route, Relaxed) != route {
        let line = format!(
            "Voice {} gate {}: swap hooks {}, enabled {}, mod {}, Lucia as {}", voice_label(),
            match route { 2 => "Vicki requested", 3 => "Mandy requested", _ => "OFF (Lucia)" },
            if swap { "in" } else if SWAP_FAILED.load(Relaxed) { "NOT in (placing them failed)" } else { "not in yet" },
            if voice() { "on" } else { "off" },
            if restore() { "off" } else { "on" },
            character(0).id
        );
        crate::log(&line);
        crate::voice::logring::text(format!("GATE {}", line.trim_start_matches("vicki voice gate ")));
    }
}

pub fn character_index(lead: usize) -> usize {
    CHARACTER[lead].load(Relaxed).min(roster(lead).len() - 1)
}

pub fn character(lead: usize) -> &'static Character {
    &roster(lead)[character_index(lead)]
}

pub fn look(lead: usize) -> usize {
    LOOK[lead].load(Relaxed)
}

/// Whether the game's own composed outfits (its wardrobe, barber, shops, a save's) go on a
/// lead who wears a character. AUTO is Lucia's only; for Jason it counts as ON.
pub fn wardrobe(lead: usize) -> Wardrobe {
    match WARDROBE[lead].load(Relaxed) {
        1 => Wardrobe::On,
        2 => Wardrobe::Auto,
        _ => Wardrobe::Off,
    }
}

/// The mod off: nobody is dressed in another look, and Lucia gets her own look back.
pub fn restore() -> bool {
    RESTORE.load(Relaxed)
}

/// Whether a lead has ever played as another character (see [`SWAPPED`]).
pub fn swapped(lead: usize) -> bool {
    SWAPPED[lead].load(Relaxed)
}

/// Whether the character a lead plays as is shown as that lead (the two swap places).
pub fn swap_places() -> bool {
    PLACES.load(Relaxed)
}

const HEAD: &str = "\
; The Protagonist Swap mod (standalone DLL). Read again while the game runs.
; The menu key in the game (menu_key below, PageUp by default, PageDown with BodyMix) opens the menu, where all of these are set; its changes are written here.
; mod: on, or off (both leads as the game has them).
; vicki_voice: on (the default) or off: master switch for voice packs; lines already loaded may keep the old voice until a load.
; lucia: lucia (herself), or a character's id as the menu lists them (vicki, mandy, baelux, roxy, raul, mia, kat, ...).   lucia_look: that character's outfit, from 0.
; wardrobe: off (always the look above) or on (the game's wardrobe, barber and shops on Lucia).
; jason_wardrobe: off or on, the same for Jason.
; jason: jason (himself), or a character's id (cal, boobie, drequan, raul, brian, vicki, mattia, ...).   jason_look: that character's outfit, from 0.
; swap_places: on, the character a lead plays as is shown as that lead (no doubles in scenes); off, as the game has them.
; voice_mode: auto, lucia, vicki, mandy (embedded or external packs, restart after installation)
; lucia_moves, jason_moves: whose fighting moves the lead gets: own (the lead's), other (the other lead's) or theirs (the character's own); shows after a load.
; native_wardrobe: on (default): native Lucia wardrobe/save authority for Mandy/Vicki; off uses legacy BodyMix automatic restores. Restart after changing.
; native_locomotion: on (default) or off; private native walking, moods, wading and stairs for Mandy/Vicki with Lucia moves. Off reverts to Lucia movement.
; menu_key: the key that opens and closes the menu (also set in the menu itself): F1 to F12, A to Z, 0 to 9, Numpad0 to Numpad9, Insert, Delete, Home, End, PageUp, PageDown, Pause, ScrollLock, Tab, or a Windows virtual-key code like 0x2D. PageUp by default, PageDown with BodyMix; legacy F5 migrates once.
; menu_key_migrated: kept by the mod (yes: F5 was explicitly chosen after migration).
; game_dir: the folder of your game (the one with game_scarlett_master.exe), only needed if the menu shows no pictures of the characters; read when the menu is first opened.
; characters_own_body: off, or on (VERY EXPERIMENTAL: Lucia and Jason are built from the character's own model; Mandy and Vicki support Live Wardrobe, swap places is not used, and scenes with the partner may break; shows after a load).
; lucia_recent, jason_recent: the characters last picked, kept by the mod for the picker.
; lucia_was_swapped, jason_was_swapped: kept by the mod (yes once that lead has played as someone else: only then is their own look given back).
; instant_wardrobe: on (default), store, reset or off: what the mod does right after a switch in the menu so the wardrobe, shops and body armour work without a save and load (a word it does not know counts as off).
; wardrobe_profiles: on (default), capture or off: each character keeps their own clothes, hair and saved outfits, in the folder protagonist-swap-wardrobe beside the mod, also through a save and load of the same playthrough (capture only writes the files; a word it does not know counts as off).
; profile_dress: registry (default) or look: how the lead is dressed after a profile is given back.
";

pub fn file() -> Option<PathBuf> {
    crate::SELF_PATH.get().map(|p| p.with_file_name("protagonist-swap.ini"))
}

fn text_now() -> String {
    let mode = voice_label().to_ascii_lowercase();
    let head: String = HEAD.lines().map(|l| format!("{l}\r\n")).collect();
    format!(
        "{head}mod = {}\r\nvicki_voice = {}\r\nlucia = {}\r\nlucia_look = {}\r\nwardrobe = {}\r\njason = {}\r\njason_look = {}\r\njason_wardrobe = {}\r\nswap_places = {}\r\nlucia_was_swapped = {}\r\njason_was_swapped = {}\r\nlucia_moves = {}\r\njason_moves = {}\r\nmenu_key = {}\r\nmenu_key_migrated = yes\r\ncharacters_own_body = {}\r\nnative_locomotion = {}\r\nnative_wardrobe = {}\r\ngame_dir = {}\r\nlend_extra = {}\r\nlucia_recent = {}\r\njason_recent = {}\r\ninstant_wardrobe = {}\r\nwardrobe_profiles = {}\r\nprofile_dress = {}\r\nvoice_mode = {mode}\r\n",
        if restore() { "off" } else { "on" },
        if voice() { "on" } else { "off" },
        character(0).id,
        look(0),
        if wardrobe(0) == Wardrobe::Off { "off" } else { "on" },
        character(1).id,
        look(1),
        if wardrobe(1) == Wardrobe::Off { "off" } else { "on" },
        if swap_places() { "on" } else { "off" },
        if swapped(0) { "yes" } else { "no" },
        if swapped(1) { "yes" } else { "no" },
        moves_text(0),
        moves_text(1),
        menu_key_name(),
        if own_body() { "on" } else { "off" },
        if native_locomotion() { "on" } else { "off" },
        if native_wardrobe() { "on" } else { "off" },
        game_dir(),
        lend_extra_text(),
        recent_text(0),
        recent_text(1),
        instant_text(),
        profiles_text(),
        profile_dress_text(),
    )
}

fn summary() -> String {
    format!(
        "settings: mod {}, vicki voice {}, Lucia as {} look {}, wardrobe {:?}, Jason as {} look {}, wardrobe {:?}, swap places {}, own body {}, instant wardrobe {}, wardrobe profiles {}, profile dress {}",
        if restore() { "OFF" } else { "ON" },
        if voice() { "ON" } else { "OFF" },
        character(0).name,
        look(0),
        wardrobe(0),
        character(1).name,
        look(1),
        wardrobe(1),
        if swap_places() { "ON" } else { "OFF" },
        if own_body() { "ON" } else { "OFF" },
        instant_text(),
        profiles_text(),
        profile_dress_text()
    )
}

/// Whether the file has been read since the start. Until then nothing is written over one that is
/// there: the choices in it are not known.
static KNOWN: AtomicBool = AtomicBool::new(false);

/// The file's text. It is written as UTF-8, but a folder's name typed into it may come from an
/// editor that saves in Windows' own code page or in UTF-16: the other lines must count all the same.
pub(crate) fn decode(bytes: &[u8]) -> String {
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.trim_start_matches('\u{feff}').to_string();
    }
    if let Some(wide) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let wide: Vec<u16> = wide.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        return String::from_utf16_lossy(&wide);
    }
    let size = bytes.len().min(1 << 20);
    let mut wide = vec![0u16; size];
    // SAFETY: both lengths are those of the two buffers; a code page never gives more than one
    // UTF-16 word for a byte.
    let n = unsafe { MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), size as i32, wide.as_mut_ptr(), size as i32) };
    match wide.get(..usize::try_from(n).unwrap_or(0)) {
        Some(w) if !w.is_empty() => String::from_utf16_lossy(w),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Reads the file (writing one if there is none). Returns a line for the log when something
/// changed, or the first time the file cannot be read.
pub fn reload() -> Option<String> {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let path = file()?;
    if !path.exists() {
        let _ = std::fs::write(&path, text_now());
    }
    let text = match std::fs::read(&path) {
        Ok(bytes) => decode(&bytes),
        Err(e) => {
            static SAID: AtomicBool = AtomicBool::new(false);
            return (!SAID.swap(true, Relaxed)).then(|| format!("settings: {} could not be read ({e}): what is in it does not count for now", path.display()));
        }
    };
    KNOWN.store(true, Relaxed);
    let before = summary();
    // F5 moved to Page Up (a file from 3.1 or earlier): written back at once, with the
    // menu_key_migrated line, so the move happens only once.
    if apply(&text) {
        save();
    }
    // A file of an earlier version, or one written by hand, with a character for Lucia: she has
    // played as someone else. Kept in the file from here on.
    for lead in 0..LEADS {
        if character(lead).key != 0 && !SWAPPED[lead].swap(true, Relaxed) {
            save();
        }
    }
    update_voice_gate();
    let after = summary();
    (after != before).then_some(after)
}

/// The file's keys into the settings (keys it does not know are left alone). Returns whether the
/// menu key was moved from F5 just now, so the file must be written again.
fn apply(text: &str) -> bool {
    // The menu key is worked out after every line is read, as menu_key_migrated may come later.
    let mut menu_key: Option<String> = None;
    let mut migrated = MENU_KEY_MIGRATED.load(Relaxed);
    for line in text.lines() {
        // A path is taken as it is written: a folder's name may hold a semicolon.
        if let Some((_, v)) = line.split_once('=').filter(|l| l.0.trim().eq_ignore_ascii_case("game_dir")) {
            if let Ok(mut d) = GAME_DIR.lock() {
                *d = v.trim().trim_matches('"').to_string();
            }
            continue;
        }
        let line = line.split(';').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase());
        let number = v.parse::<usize>().ok().filter(|n| *n < 64);
        let named = |lead: usize| roster(lead).iter().position(|c| c.id == v);
        match k.as_str() {
            "mod" => RESTORE.store(matches!(v.as_str(), "off" | "0"), Relaxed),
            "voice_mode" => MODE.store(parse_mode(&v), Relaxed),
            "vicki_voice" => VOICE.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "wardrobe" | "lucia_wardrobe" => WARDROBE[0].store(
                match v.as_str() {
                    // "on" is what "auto" was (and "auto" is still read): the menu has
                    // only OFF and ON for Lucia since 0.6.0.
                    "on" | "1" | "auto" => 2,
                    _ => 0,
                },
                Relaxed,
            ),
            "jason_wardrobe" => WARDROBE[1].store(if matches!(v.as_str(), "off" | "0") { 0 } else { 1 }, Relaxed),
            "swap_places" => PLACES.store(matches!(v.as_str(), "on" | "1"), Relaxed),
            "characters_own_body" => OWN_BODY.store(matches!(v.as_str(), "on" | "1"), Relaxed),
            "native_locomotion" => NATIVE_LOCOMOTION.store(!matches!(v.as_str(),"off"|"0"),Relaxed),
            "native_wardrobe" => NATIVE_WARDROBE.store(!matches!(v.as_str(),"off"|"0"),Relaxed),
            "lend_extra" => {
                let list: Vec<usize> = v.split(',').filter_map(|x| usize::from_str_radix(x.trim().trim_start_matches("0x").trim_start_matches('+'), 16).ok()).collect();
                if let Ok(mut e) = LEND_EXTRA.lock() {
                    *e = list;
                }
            }
            "menu_key" => menu_key = Some(v),
            "menu_key_migrated" => migrated |= matches!(v.as_str(), "yes" | "on" | "1"),
            "instant_wardrobe" => INSTANT.store(
                match parse_instant(&v).unwrap_or(Instant::Off) {
                    Instant::Off => 0,
                    Instant::Store => 1,
                    Instant::Reset => 2,
                    Instant::On => 3,
                },
                Relaxed,
            ),
            "wardrobe_profiles" => PROFILES.store(
                match parse_profiles(&v).unwrap_or(Profiles::Off) {
                    Profiles::Off => 0,
                    Profiles::Capture => 1,
                    Profiles::On => 2,
                },
                Relaxed,
            ),
            "profile_dress" => PROFILE_DRESS.store(u8::from(v != "look"), Relaxed),
            "lucia_moves" | "jason_moves" => MOVES[usize::from(k == "jason_moves")].store(
                match v.as_str() {
                    "other" => 1,
                    "theirs" => 2,
                    _ => 0,
                },
                Relaxed,
            ),
            "lucia_recent" | "jason_recent" => {
                let lead = usize::from(k == "jason_recent");
                let ids: Vec<&'static str> = v.split(',').filter_map(|id| roster(lead).iter().find(|c| c.key != 0 && c.id == id.trim()).map(|c| c.id)).take(5).collect();
                if let Ok(mut r) = RECENT.lock() {
                    r[lead] = ids;
                }
            }
            "lucia_was_swapped" => {
                // Never taken back by the file: once yes, yes.
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[0].store(true, Relaxed);
                }
            }
            "jason_was_swapped" => {
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[1].store(true, Relaxed);
                }
            }
            // `look` is alpha 4.0's name for Lucia's.
            "look" | "lucia_look" => {
                if let Some(n) = number {
                    LOOK[0].store(n, Relaxed);
                }
            }
            "jason_look" => {
                if let Some(n) = number {
                    LOOK[1].store(n, Relaxed);
                }
            }
            "lucia" => {
                if let Some(i) = named(0) {
                    CHARACTER[0].store(i, Relaxed);
                }
            }
            "jason" => {
                if let Some(i) = named(1) {
                    CHARACTER[1].store(i, Relaxed);
                }
            }
            _ => {}
        }
    }
    if migrated {
        MENU_KEY_MIGRATED.store(true, Relaxed);
    }
    let Some(v) = menu_key else { return false };
    let (k, moved) = menu_key_from_file(&v, migrated);
    MENU_KEY.store(k, Relaxed);
    moved
}

/// The menu's changes: applied at once and written to the file, so the next start keeps them.
///
/// A look picked in the menu is kept: the lead's wardrobe goes off with it, so that the game's
/// own outfit is not laid over the look the next time the game dresses the lead or a save is
/// loaded (2026-12-05: outfit 12 picked with the wardrobe on was back under the save's clothes
/// fifteen seconds later, and again after every load, while the menu still said 12). Turning
/// the wardrobe on in the menu gives the clothes back to the game. The last of the two wins.
pub fn set_look(lead: usize, n: usize) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    LOOK[lead].store(n.min(63), Relaxed);
    // An explicit numbered own-body preset in BodyMix is a one-shot dress,
    // not a switch away from the native wardrobe. Other modes keep upstream semantics.
    if !(cfg!(feature="bodymix") && native_wardrobe() && supports_live(lead)
        && wardrobe(lead)!=Wardrobe::Off && n<crate::wears::looks(lead)) {
        WARDROBE[lead].store(0, Relaxed);
    }
    save();
}

/// Another character for a lead: their looks are numbered anew, so the look goes back to 0.
pub fn set_character(lead: usize, index: usize) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    CHARACTER[lead].store(index.min(roster(lead).len() - 1), Relaxed);
    LOOK[lead].store(0, Relaxed);
    if character(lead).key != 0 {
        SWAPPED[lead].store(true, Relaxed);
        let id = character(lead).id;
        if let Ok(mut r) = RECENT.lock() {
            r[lead].retain(|x| *x != id);
            r[lead].insert(0, id);
            r[lead].truncate(5);
        }
    }
    save();
}

pub fn set_wardrobe(lead: usize, w: Wardrobe) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    WARDROBE[lead].store(
        match w {
            Wardrobe::Off => 0,
            Wardrobe::On => 1,
            Wardrobe::Auto => 2,
        },
        Relaxed,
    );
    save();
}

pub fn set_own_body(on: bool) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    OWN_BODY.store(on, Relaxed);
    save();
}

pub fn set_swap_places(on: bool) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    PLACES.store(on, Relaxed);
    save();
}

pub fn set_restore(off: bool) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    RESTORE.store(off, Relaxed);
    save();
}

/// PRIVATE build: the swap's own hooks are in (`wears::install` returned Ok). Until then the
/// voice's gate stays shut, whatever the file says.
pub fn set_swap_active() {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    SWAP_ACTIVE.store(true, Relaxed);
    update_voice_gate();
}

/// PRIVATE build: the swap gave up placing its hooks. The gate stays shut; its line is logged
/// once more so that it now says the hooks failed rather than "not in yet".
pub fn set_swap_failed() {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    SWAP_FAILED.store(true, Relaxed);
    VOICE_LOGGED.store(2, Relaxed);
    update_voice_gate();
}

/// PRIVATE build: Vicki's voice on or off.
pub fn set_voice(on: bool) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    VOICE.store(on, Relaxed);
    save();
}

/// Writes the file with the current values (to a new file, then put in place, so that a read
/// never sees half of it). Called with [`FILE`] held. Every change from the menu comes through
/// here, so the voice's gate is worked out again here too.
fn save() {
    update_voice_gate();
    let Some(path) = file() else { return };
    if !KNOWN.load(Relaxed) && path.exists() {
        return;
    }
    let tmp = path.with_extension("ini.new");
    // The file now has its menu_key_migrated line: F5 in it from here on is the user's own.
    if std::fs::write(&tmp, text_now()).is_ok() && std::fs::rename(&tmp, &path).is_ok() {
        MENU_KEY_MIGRATED.store(true, Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two tests that move F5 to Page Up share the "said once" flags: one at a time.
    static F5_TESTS: Mutex<()> = Mutex::new(());

    #[test]
    fn the_game_folder_is_read_as_written_and_kept() {
        let _one = F5_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(key_name(DEFAULT_MENU_KEY), if cfg!(feature="bodymix") { "PageDown" } else { "PageUp" });
        assert_eq!(parse_menu_key("F5"), Some(0x74));
        let dir = std::env::temp_dir().join(format!("pswap-test-{}-ini", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        crate::SELF_PATH.set(dir.join("protagonist-swap.dll")).unwrap();
        let ini = file().unwrap();
        // One that is there and cannot be read (here: a folder of its name) is said once, and
        // nothing is written over it.
        std::fs::create_dir(&ini).unwrap();
        assert!(reload().unwrap().contains("could not be read"));
        assert_eq!(reload(), None);
        set_menu_key(0x76);
        assert!(ini.is_dir() && !ini.with_extension("ini.new").exists());
        std::fs::remove_dir(&ini).unwrap();
        // A file of 3.1 with its default F5: read as Page Up, and written back at once with
        // menu_key_migrated, so the move is made only once. Before that, F5 cannot be picked.
        MENU_KEY_MIGRATED.store(false, Relaxed);
        MENU_KEY_MOVED_SAID.store(false, Relaxed);
        assert!(!key_choosable(0x74));
        std::fs::write(&ini, "mod = on\r\nmenu_key = F5 ; the old default\r\n").unwrap();
        reload();
        assert_eq!(menu_key_name(), key_name(DEFAULT_MENU_KEY));
        assert!(menu_key_notice());
        let written = std::fs::read_to_string(&ini).unwrap();
        assert!(written.contains(&format!("\r\nmenu_key = {}\r\nmenu_key_migrated = yes\r\n", key_name(DEFAULT_MENU_KEY))), "{written}");
        reload();
        assert_eq!(menu_key_name(), key_name(DEFAULT_MENU_KEY));
        // From then on F5 is a key like any other: picked in the menu, or written by hand.
        assert!(key_choosable(0x74));
        set_menu_key(0x74);
        assert_eq!(menu_key_name(), "F5");
        assert!(!menu_key_notice());
        std::fs::write(&ini, "menu_key = F5\r\nmenu_key_migrated = yes\r\n").unwrap();
        reload();
        assert_eq!(menu_key_name(), "F5");
        // A file of the version before, with the line added by hand.
        std::fs::write(&ini, "mod = on\r\n; game_dir = no\r\ngame_dir = \"C:\\My Games; Old\\GTA\"\r\nmenu_key = F8\r\n").unwrap();
        reload();
        assert_eq!(game_dir(), "C:\\My Games; Old\\GTA");
        assert_eq!(menu_key_name(), "F8");
        // The menu writes the file anew: the line stays.
        set_menu_key(DEFAULT_MENU_KEY);
        assert!(std::fs::read_to_string(&ini).unwrap().contains("\r\ngame_dir = C:\\My Games; Old\\GTA\r\n"));
        reload();
        assert_eq!(game_dir(), "C:\\My Games; Old\\GTA");
        // A name with an accent, saved in Windows' own code page: every line still counts.
        // Use actual local bytes on Chinese Windows. E9 6F is one double-byte
        // character in CP936, so a Western fixture cannot test that code page.
        let (name, expected): (&[u8], &str) = match unsafe { windows_sys::Win32::Globalization::GetACP() } {
            936 => (b"\xD3\xCE\xCF\xB7", "\u{6e38}\u{620f}"),
            1252 => (b"Jeux vid\xE9o", "Jeux vid\u{e9}o"),
            _ => ("Jeux vid\u{e9}o".as_bytes(), "Jeux vid\u{e9}o"),
        };
        let bytes = [b"menu_key = F9\r\ngame_dir = D:\\".as_slice(), name, b"\\GTA\r\nswap_places = on\r\n"].concat();
        std::fs::write(&ini, bytes).unwrap();
        reload();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(game_dir(), format!("D:\\{expected}\\GTA"));
        assert_eq!((menu_key_name().as_str(), swap_places()), ("F9", true));
        PLACES.store(false, Relaxed);
        MENU_KEY.store(DEFAULT_MENU_KEY, Relaxed);
    }

    #[test]
    fn the_old_default_f5_is_read_as_new_default() {
        let _one = F5_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        MENU_KEY_MOVED_SAID.store(false, Relaxed);
        assert_eq!(key_name(DEFAULT_MENU_KEY), if cfg!(feature="bodymix") { "PageDown" } else { "PageUp" });
        // F5 as 3.1 wrote it, in any case, or as its code: the new default, and moved now. The
        // notice is set by the first one only (said once while the game runs).
        assert_eq!(menu_key_from_file("f5", false), (DEFAULT_MENU_KEY, true));
        assert!(menu_key_notice());
        menu_key_notice_seen();
        assert_eq!(menu_key_from_file("F5", false), (DEFAULT_MENU_KEY, true));
        assert_eq!(menu_key_from_file("0x74", false), (DEFAULT_MENU_KEY, true));
        assert!(!menu_key_notice());
        // In a file written by 3.1.1 or later, F5 is the user's own choice.
        assert_eq!(menu_key_from_file("F5", true), (0x74, false));
        // Any other key is kept as chosen; a key it does not know is the default.
        assert_eq!(menu_key_from_file("f8", false), (0x77, false));
        assert_eq!(menu_key_from_file("F9", true), (0x78, false));
        assert_eq!(menu_key_from_file("nonsense", false), (DEFAULT_MENU_KEY, false));
        // PageUp as the file has it (written by key_name) reads back as PageUp.
        assert_eq!(menu_key_from_file(&key_name(DEFAULT_MENU_KEY), false), (DEFAULT_MENU_KEY, false));
        assert_eq!(menu_key_from_file("pageup", false), (0x21, false));
        assert_eq!(menu_key_from_file("pagedown", false), (0x22, false));
        assert_eq!(menu_key_from_file("insert", false), (0x2D, false));
        assert!(key_choosable(0x21) && key_choosable(0x2D) && key_choosable(0x77));
    }

    #[test]
    fn instant_and_profile_words() {
        assert_eq!(parse_instant("on"), Some(Instant::On));
        assert_eq!(parse_instant(" Store "), Some(Instant::Store));
        assert_eq!(parse_instant("reset"), Some(Instant::Reset));
        assert_eq!(parse_instant("off"), Some(Instant::Off));
        assert_eq!(parse_instant("maybe"), None);
        assert_eq!(parse_profiles("capture"), Some(Profiles::Capture));
        assert_eq!(parse_profiles("ON"), Some(Profiles::On));
        assert_eq!(parse_profiles("0"), Some(Profiles::Off));
        assert_eq!(parse_profiles("store"), None);
        assert!(Instant::On.stores() && Instant::On.resets());
        assert!(Instant::Store.stores() && !Instant::Store.resets());
        assert!(!Instant::Reset.stores() && Instant::Reset.resets());
        assert!(!Instant::Off.stores() && !Instant::Off.resets());
    }

    #[test]
    fn text_in_other_encodings() {
        assert_eq!(decode("a = \u{e9}".as_bytes()), "a = \u{e9}");
        assert_eq!(decode(b"\xEF\xBB\xBFmod = on"), "mod = on");
        let wide: Vec<u8> = [0xFF, 0xFE].into_iter().chain("mod = \u{e9}".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        assert_eq!(decode(&wide), "mod = \u{e9}");
        assert!(decode(b"mod = \xE9").starts_with("mod = "));
        assert_eq!(decode(b""), "");
    }

    /// PRIVATE build: the voice splices only with the swap's hooks in, vicki_voice on, the mod on
    /// and Lucia as Vicki.
    #[test]
    fn voice_gate_rules() {
        assert_eq!(voice_route(0, true, true, false, roster(0)[0].id), 0);
        assert_eq!(voice_route(0, true, true, false, "Vicki"), 0);

    }

    /// PRIVATE build: vicki_voice is read, written back and read again like the other keys
    /// (on by default, off|0 is off, anything else on; a file without the key leaves it be).
    #[test]
    fn vicki_voice_ini_round_trip() {
        assert!(HEAD.contains("; vicki_voice: on (the default) or off: "));
        apply("vicki_voice = off");
        assert!(!voice());
        let t = text_now();
        assert!(t.contains("\r\nvicki_voice = off\r\n"), "{t}");
        assert!(t.contains("\r\n; vicki_voice: on (the default) or off:"));
        assert_eq!(t.matches("vicki_voice = ").count(), 1);
        VOICE.store(true, Relaxed);
        apply(&t);
        assert!(!voice(), "the written file reads back as off");
        apply("  VICKI_VOICE = On   ; a comment");
        assert!(voice());
        let t = text_now();
        assert!(t.contains("\r\nvicki_voice = on\r\n"));
        VOICE.store(false, Relaxed);
        apply(&t);
        assert!(voice(), "the written file reads back as on");
        apply("vicki_voice=0");
        assert!(!voice());
        apply("vicki_voice = 1");
        assert!(voice());
        apply("vicki_voice = off\r\n");
        apply("swap_places = off");
        assert!(!voice(), "a file without the key leaves it as it was");
        VOICE.store(true, Relaxed);
    }
}

static MODE: AtomicU8 = AtomicU8::new(0);
fn parse_mode(s: &str) -> u8 {
    match s.trim().to_ascii_lowercase().as_str() {
        "lucia"=>1, "vicki"=>2, "mandy"=>3, _=>0
    }
}
pub fn voice_label() -> &'static str {
    ["Auto","Lucia","Vicki","Mandy"][MODE.load(Relaxed) as usize]
}
pub fn cycle_voice(step: i32) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let current = if voice() { MODE.load(Relaxed) } else { 1 };
    let n = (i32::from(current) + step).rem_euclid(4) as u8;
    MODE.store(n, Relaxed);
    VOICE.store(n != 1, Relaxed);
    save();
}
// 0 passes through the original dialogue. Manual choices override the model.
fn voice_route(mode: u8, active: bool, enabled: bool, off: bool, id: &str) -> u8 {
    if !active || !enabled || off { return 0; }
    match (mode, id) {
        (0, "vicki") | (2, _) => 2,
        (0, "mandy") | (3, _) => 3,
        _ => 0,
    }
}

#[test]
fn voice_selection_is_independent() {
    for (raw, expected) in [("auto", 0), ("Lucia", 1), ("VICKI", 2), (" mandy ", 3), ("unknown", 0)] {
        assert_eq!(parse_mode(raw), expected);
    }
    for (id, auto) in [("mandy",3), ("vicki",2), ("lucia",0), ("baelux",0), ("roxy",0)] {
        for (mode, expected) in [(0,auto), (1,0), (2,2), (3,3)] {
            assert_eq!(voice_route(mode,true,true,false,id),expected);
            assert_eq!(voice_route(mode,false,true,false,id),0);
            assert_eq!(voice_route(mode,true,false,false,id),0);
            assert_eq!(voice_route(mode,true,true,true,id),0);
        }
    }
}
