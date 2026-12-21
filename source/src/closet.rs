// Per-session wardrobe. Only carry item+variant pairs observed on the local player.
use super::*;
const HAIR: u32 = 0x864b03ae;
const UPPER: u32 = 0x3817131d;
const LOWER: u32 = 0x44925bfd;
const TOP: u32 = 0x34596ce1;
const BOTTOM: u32 = 0x4e347dc1;
const NAMES: [&str; 7] = [
    "Barber",
    "Default",
    "Keep Current",
    "Mandy",
    "Vicki",
    "Bae-Luxe",
    "Roxy",
];
const IDS: [&str; 4] = ["mandy", "vicki", "baelux", "roxy"];
static KEEP: AtomicBool = AtomicBool::new(false);
static MODE: AtomicUsize = AtomicUsize::new(0);
static REV: AtomicUsize = AtomicUsize::new(0);
static STORE: Mutex<Option<Store>> = Mutex::new(None);
static DRESS: Lead = Lead::new(0, "Wardrobe", 0);
type Outfit = Vec<(Part, u32)>;
#[derive(Default)]
struct Store {
    actor: Option<(u64, u64)>,
    native: [Option<Part>; 4],
    core: Pieces,
    current: Outfit,
    pending: Pieces,
    carry: Outfit,
    due: Option<Instant>,
    revision: usize,
    retry: u8,
    scheduled: bool,
    expected: Pieces,
    next: Option<Instant>,
    result: [u8; 16],
}
pub(crate) fn keep() -> bool {
    KEEP.load(Relaxed)
}
pub(crate) fn toggle() {
    let prev = KEEP.fetch_xor(true, Relaxed);
    say(format_args!("BodyMix2.5: Keep Outfit {}", !prev));
}
pub(crate) fn hair_label() -> &'static str {
    NAMES[MODE.load(Relaxed)]
}
pub(crate) fn cycle(step: i32) {
    MODE.store(
        (MODE.load(Relaxed) as i32 + step).rem_euclid(NAMES.len() as i32) as usize,
        Relaxed,
    );
    REV.fetch_add(1, Relaxed);
    say(format_args!("BodyMix2.5: Hair {}", hair_label()));
}
pub(super) fn reset() {
    DRESS.skin_stale.store(true, Relaxed);
    if let Ok(mut store) = STORE.lock() {
        *store = None
    }
}
fn group(cat: u32) -> u32 {
    // Never transfer unknown items, body pieces, tattoo or skin layers.
    match cat {
        0x1b3e549c | 0xb7174333 | 0x3f50f104 | 0x690ffee0 | 0x70d4be6a => 1,
        0xb82d0dba | 0xe06d30ce | 0x485ee834 | 0xac641c9a => 2,
        0x1d4c528a | 0x917311a8 | 0xa0e3ab7f => 3,
        0xd7c6badd | 0x777ec6ef => 4,
        0x7b420f92 | 0x9925c067 | 0xd49a5421 | 0x83258230 | HAIR => cat,
        _ => 0,
    }
}
fn tagged(parts: &[Part], items: &[(u32, u32)]) -> Outfit {
    parts
        .iter()
        .filter_map(|p| items.iter().find(|x| x.0 == p.0).map(|x| (*p, x.1)))
        .collect()
}
fn core_of(parts: &Outfit) -> Pieces {
    let get = |cat| {
        let mut matching = parts.iter().filter(|x| x.1 == cat);
        let p = matching.next()?.0;
        matching.next().is_none().then_some(p)
    };
    for cats in [
        [HEAD_CAT, EYE_CAT, UPPER, LOWER],
        [HEAD_CAT, EYE_CAT, TOP, BOTTOM],
    ] {
        if let Some(v) = cats.iter().map(|&cat| get(cat)).collect::<Option<Pieces>>() {
            return v;
        }
    }
    vec![]
}
fn accepts(id: &str, core: &[Part], parts: &[Part]) -> bool {
    IDS.contains(&id)
        && !lucias_body(parts)
        && ((id == "mandy" && mandy_complete(parts))
            || (core.len() == 4 && parts.len() >= 8 && core.iter().all(|p| parts.contains(p))))
}
pub(crate) fn allow(id: &str, parts: &[Part], player: bool) -> bool {
    let Ok(mut guard) = STORE.lock() else {
        return false;
    };
    let s = guard.get_or_insert_with(Store::default);
    let core = if s.actor.map(|a| a.0) == Some(settings::character(0).key) {
        s.core.as_slice()
    } else {
        &[]
    };
    let ok = accepts(id, core, parts);
    if ok && player {
        s.pending = parts.to_vec();
        s.next = Some(Instant::now() + Duration::from_millis(250))
    }
    ok
}
fn transfer(base: &Outfit, from: &Outfit, clothes: bool, hair: Option<Part>) -> Pieces {
    let mut result = base.clone();
    if clothes {
        for &(part, cat) in from {
            let g = group(cat);
            if g == 0 || g == HAIR {
                continue;
            }
            if from.iter().filter(|x| group(x.1) == g).count() != 1 {
                continue;
            }
            result.retain(|x| group(x.1) != g);
            result.push((part, cat));
        }
    }
    if let Some(h) = hair {
        result.retain(|x| x.1 != HAIR);
        result.push((h, HAIR));
    }
    result.into_iter().map(|x| x.0).collect()
}
fn hair(s: &Store, from: &Outfit) -> Option<Part> {
    match MODE.load(Relaxed) {
        0 => None,
        1 => IDS
            .iter()
            .position(|x| *x == settings::character(0).id)
            .and_then(|i| s.native[i]),
        2 => from.iter().find(|x| x.1 == HAIR).map(|x| x.0),
        n => s.native[n - 3],
    }
}
pub(crate) fn before_change() {
    let Ok(mut guard) = STORE.lock() else { return };
    let s = guard.get_or_insert_with(Store::default);
    if !settings::supports_mix(0) || settings::restore() {
        *s = Store::default();
        return;
    }
    let face = settings::character(0).key;
    let body = if settings::body_theirs(0) {
        settings::donor(0).map_or(face, |c| c.key)
    } else {
        LUCIA_KEY
    };
    let actor = (face, body);
    let now = Instant::now();
    let change = s.actor != Some(actor);
    let hair_change = s.revision != REV.load(Relaxed);
    if !change && !hair_change {
        return;
    }
    let carry = (s.actor.is_some() && change && keep()) || (change && MODE.load(Relaxed) == 2);
    if !s.current.is_empty() {
        s.carry = s.current.clone();
    }
    if change {
        s.core.clear();
        s.pending.clear();
        s.current.clear();
        s.expected.clear();
        s.actor = Some(actor);
        LIVE_REPORTS.store(0, Relaxed);
    }
    s.revision = REV.load(Relaxed);
    s.scheduled = carry || (MODE.load(Relaxed) > 0 && (change || hair_change));
    s.due = Some(now + Duration::from_millis(if change { 1050 } else { 450 }));
    s.retry = 0;
    s.next = Some(now + Duration::from_millis(200));
}
pub(super) fn mix(parts: &mut Pieces, worn: &[(u32, u32)]) {
    let Ok(mut guard) = STORE.lock() else { return };
    let Some(s) = guard.as_mut() else { return };
    if !s.scheduled {
        return;
    }
    let base: Outfit = parts
        .iter()
        .map(|p| (*p, worn.iter().find(|x| x.0 == p.0).map_or(0, |x| x.1)))
        .collect();
    // Never combine clothing from two unidentified sets.
    if base.iter().filter(|x| x.1 == 0).count() > 2 {
        return;
    }
    if MODE.load(Relaxed) > 0 && hair(s, &s.carry).is_none() {
        return;
    }
    *parts = transfer(&base, &s.carry, keep(), hair(s, &s.carry));
    s.scheduled = false;
}
pub(crate) fn poll(lead: &Lead) {
    if !settings::supports_mix(0) || settings::restore() {
        return;
    }
    let now = Instant::now();
    let ped = local_player();
    let Some(n) = retained(ped, mem::u64(ped as usize + 0x20).unwrap_or(0) as usize) else {
        return;
    };
    {
        let Ok(mut guard) = STORE.lock() else { return };
        let Some(s) = guard.as_mut() else { return };
        if s.next.is_some_and(|due| now < due) {
            return;
        }
        s.next = Some(now + Duration::from_millis(650));
    }
    if SLOT
        .try_lock()
        .map_or(true, |p| p.as_ref().is_some_and(|v| v.stage != Stage::Done))
    {
        return;
    }
    let Some(worn) = equipped(ped) else { return };
    let preset = lead
        .wearing_pieces
        .lock()
        .map(|v| v.clone())
        .unwrap_or_default();
    let mut guard = match STORE.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    let Some(s) = guard.as_mut() else { return };
    if s.actor.map(|a| a.0) != Some(settings::character(0).key) {
        return;
    }
    let native = native_selected(0);
    if native && s.core.is_empty() {
        let tagged_preset = tagged(&preset, &worn);
        let core = core_of(&tagged_preset);
        if core.len() == 4 {
            say(format_args!(
                "BodyMix2.5: {} protected head/eyes/upper/lower {}",
                settings::character(0).id,
                shown(&core)
            ));
            s.core = core;
        }
    }
    if native {
        if let Some(i) = IDS.iter().position(|x| *x == settings::character(0).id) {
            if let Some((p, _)) = tagged(&preset, &worn).iter().find(|x| x.1 == HAIR) {
                s.native[i] = Some(*p)
            }
        }
    }
    let mut pool = s.pending.clone();
    pool.extend(s.expected.iter().copied());
    pool.extend(s.current.iter().map(|x| x.0));
    pool.extend(preset.iter().copied());
    if let Ok(preview) = SLOT.try_lock() {
        if let Some(p) = preview.as_ref() {
            pool.extend(p.expected.iter().copied())
        }
    }
    let current: Outfit = worn
        .iter()
        .filter_map(|(id, c)| pool.iter().find(|p| p.0 == *id).map(|p| (*p, *c)))
        .collect();
    if !s.expected.is_empty() && s.expected.iter().all(|p| current.iter().any(|x| x.0 == *p)) {
        say(format_args!(
            "BodyMix2.5: clothing/hair readback confirmed {} items",
            s.expected.len()
        ));
        s.expected.clear();
    }
    if current.len() >= 8 && current.iter().any(|x| x.1 == HEAD_CAT) {
        s.current = current.clone();
    }
    if !s.scheduled || s.due.is_some_and(|d| now < d) {
        return;
    }
    s.retry += 1;
    if s.retry >= 6 {
        s.scheduled = false;
        say(format_args!(
            "BodyMix2.5: carry skipped, unknown worn variants or hair"
        ));
        return;
    }
    if current.len() != worn.len() || current.len() < 8 || core_of(&current).is_empty() {
        return;
    }
    let h = hair(s, &s.carry);
    if MODE.load(Relaxed) > 0 && h.is_none() {
        return;
    }
    let parts = transfer(&current, &s.carry, keep(), h);
    s.scheduled = false;
    if parts.len() == current.len() && parts.iter().all(|p| current.iter().any(|x| x.0 == *p)) {
        return;
    }
    let session = SESSION.load(Relaxed);
    drop(guard);
    if let Some(result) = DRESS.compose_custom(&parts, lead.filed.load(Relaxed) as u32 ^ 0x00250000)
    {
        let ptr = {
            let Ok(mut g) = STORE.lock() else { return };
            let Some(s) = g.as_mut() else { return };
            s.result = result;
            s.result.as_ptr() as usize
        };
        let Some(check) = look_pieces(ptr as u64) else {
            return;
        };
        if check.len() != parts.len()
            || !parts.iter().all(|p| check.contains(p))
            || local_player() != ped
            || SESSION.load(Relaxed) != session
        {
            say(format_args!(
                "BodyMix2.5: carry rejected, composition mismatch"
            ));
            return;
        }
        ask_files(n, ptr);
        begin(ptr);
        let accepted = lead.dress_player(ptr, "BodyMix2.5 clothing/hair");
        end();
        if accepted {
            if let Ok(mut g) = STORE.lock() {
                if let Some(s) = g.as_mut() {
                    s.expected = parts;
                    s.pending.clear();
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn outfit() -> Outfit {
        [
            HEAD_CAT, EYE_CAT, UPPER, LOWER, HAIR, 0x1b3e549c, 0x917311a8, 0xd7c6badd,
        ]
        .iter()
        .enumerate()
        .map(|(i, c)| ((i as u32 + 1, 42), *c))
        .collect()
    }
    #[test]
    fn alternate_and_ambiguous_bodies() {
        let mut base = outfit();
        base[2].1 = TOP;
        base[3].1 = BOTTOM;
        assert_eq!(core_of(&base).len(), 4);
        base.push(base[0]);
        assert!(core_of(&base).is_empty());
        assert!(!accepts("vicki", &[], &[]));
    }
    #[test]
    fn roster_and_identity() {
        let base = outfit();
        let core = core_of(&base);
        for who in IDS {
            let mut parts = transfer(&base, &vec![], false, Some((23, 42)));
            assert!(accepts(who, &core, &parts));
            for i in 0..4 {
                let old = parts[i];
                parts[i] = (999, 1);
                assert!(!accepts(who, &core, &parts));
                parts[i] = old
            }
            parts.push((LUCIA_BODY[0], 42));
            assert!(!accepts(who, &core, &parts));
        }
        assert!(!accepts(
            "other",
            &core,
            &base.iter().map(|x| x.0).collect::<Pieces>()
        ));
    }
    #[test]
    fn outfit_hair_and_accessories_are_independent() {
        let b = outfit();
        let from = vec![
            ((66, 1), 0x3f50f104),
            ((67, 2), 0x9925c067),
            ((68, 3), 0xd49a5421),
            ((70, 4), HEAD_CAT),
        ];
        let p = transfer(&b, &from, true, Some((69, 5)));
        assert!(p.contains(&(1, 42)) && !p.contains(&(70, 4)));
        for i in [(66, 1), (67, 2), (68, 3), (69, 5)] {
            assert!(p.contains(&i))
        }
        assert!(!p.contains(&(5, 42)) && !p.contains(&(6, 42)));
    }
}
