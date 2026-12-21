// BodyMix 2.3: transient visual preview. Skeleton selection remains build-time.
use super::*;
use std::time::{Duration, Instant};
type Part = (u32, u32);
// Mandy's heads and eyes entries from the local outfit category table.
const HEAD: Part = (0xda41b1ae, 0x44e21c90);
const EYES: Part = (0x9342c964, 0x44e21c90);
static SESSION: AtomicUsize = AtomicUsize::new(0);
static STATUS: AtomicUsize = AtomicUsize::new(0);
static REQUEST: AtomicU64 = AtomicU64::new(0);
static SCRATCH: Lead = Lead::new(0, "Preview", 0);
static SLOT: Mutex<Option<Pending>> = Mutex::new(None);
#[derive(PartialEq, Eq, Clone, Copy)]
struct Choice {
    session: usize,
    ped: u64,
    record: usize,
    face: u64,
    body: u64,
    outfit: usize,
}
struct Pending {
    choice: Choice,
    due: Instant,
    tries: usize,
    done: bool,
    donor: Sixteen,
    result: Sixteen,
    prepared: bool,
}
pub(super) fn reset() {
    SCRATCH.skin_stale.store(true, Relaxed);
    SESSION.fetch_add(1, Relaxed);
    STATUS.store(0, Relaxed);
}
pub(crate) fn hint() -> &'static str {
    match STATUS.load(Relaxed) {
        1 => "Preparing preview. Skeleton changes on load.",
        2 => "Preview accepted. Load a save for the skeleton.",
        3 => "Face parts uncertain. Preview skipped.",
        4 => "Preview unavailable. Check the log.",
        5 => "Selected model active. Check appearance in game.",
        6 => "Preview accepted on selected model.",
        _ => "Body preview uses donor clothes. Skeleton on load.",
    }
}
pub(super) fn own_request(ped: u64, look: u64) -> bool {
    look != 0 && REQUEST.load(Relaxed) == look && ped == local_player()
}

// Identify a slot only if the game's composer displaced exactly one component.
fn displaced(before: &[Part], after: &[Part], probe: Part) -> Option<Part> {
    if before.contains(&probe) {
        return Some(probe);
    }
    if before.len() != after.len()
        || !after.contains(&probe)
        || after.iter().any(|p| *p != probe && !before.contains(p))
    {
        return None;
    }
    let mut lost = before.iter().filter(|p| !after.contains(p));
    let item = *lost.next()?;
    lost.next().is_none().then_some(item)
}
fn probe(parts: &Pieces, part: Part) -> Option<Part> {
    // Known alternate keys from the same heads / eyes categories in Lucia's restore point.
    let alt = if part == HEAD {
        (0x144e6ee3, HEAD.1)
    } else {
        (0x9b098d4e, EYES.1)
    };
    if parts.contains(&alt) {
        return (!parts.contains(&part)).then_some(alt);
    }
    if parts.contains(&part) {
        return Some(part);
    }
    let c = composer();
    let (mut id, mut reused) = (0u32, 0u8);
    let mut answer = None;
    // Same scratch-state lifetime and lock as look_pieces. Never edit the player's state.
    unsafe {
        (c.lock)(c.the_lock);
        (c.alloc)(&mut id, &mut reused, 1);
        if id != 0 && id != u32::MAX {
            for first in [false, true] {
                (c.clear)(id);
                for p in std::iter::once(&part)
                    .filter(|_| first)
                    .chain(parts.iter())
                    .chain(std::iter::once(&part).filter(|_| !first))
                {
                    (c.add)([p.0, p.1].as_ptr(), id, 0, 0);
                }
                let entry = (c.entry_of)(id) as usize;
                if entry >= 0x10000 {
                    answer = displaced(parts, &state_items(entry), part);
                    if answer.is_some() {
                        break;
                    }
                }
            }
            (c.clear)(id);
            (c.release)(id);
        }
        (c.unlock)(c.the_lock);
    }
    answer
}
fn swap_parts(body: &[Part], old: [Part; 2], face: [Part; 2]) -> Option<Pieces> {
    if old[0] == old[1] || face[0] == face[1] || !old.iter().all(|p| body.contains(p)) {
        return None;
    }
    let mut result = body.to_vec();
    for i in 0..2 {
        let at = body.iter().position(|p| *p == old[i])?;
        result[at] = face[i];
    }
    if result
        .iter()
        .enumerate()
        .any(|(i, p)| result[..i].contains(p))
    {
        return None;
    }
    Some(result)
}
fn prepare(p: &mut Pending, lead: &Lead, model: &Model) -> Result<(), &'static str> {
    let source = look_pieces(lead.look.load(Relaxed) as u64).ok_or("source unreadable")?;
    let ptr = p.donor.0.as_ptr() as usize;
    let body = look_pieces(ptr as u64).ok_or("donor unreadable")?;
    if !(8..=128).contains(&body.len()) || !(8..=128).contains(&source.len()) {
        return Err("incomplete preset");
    }
    let face = [
        probe(&source, HEAD).ok_or("face head")?,
        probe(&source, EYES).ok_or("face eyes")?,
    ];
    let old = [
        probe(&body, HEAD).ok_or("body head")?,
        probe(&body, EYES).ok_or("body eyes")?,
    ];
    let parts = swap_parts(&body, old, face).ok_or("ambiguous slots")?;
    let filed = mem::u32(model.record + RECORD_WARDROBE).ok_or("no wardrobe")?;
    p.result.0 = SCRATCH
        .compose_custom(&parts, filed ^ 0x00230000)
        .ok_or("compose failed")?;
    let result = p.result.0.as_ptr() as usize;
    let check = look_pieces(result as u64).ok_or("readback failed")?;
    if check.len() != parts.len() || !parts.iter().all(|x| check.contains(x)) {
        return Err("component mismatch");
    }
    say(format_args!("BodyMix2.3: verified composition head={:08x} eyes={:08x} donor_parts={} actual_skeleton_match={}",
        face[0].0,face[1].0,parts.len()-2,model.record==p.choice.record));
    let actual = if p.choice.record == lead.record.load(Relaxed) {
        lead.number.load(Relaxed)
    } else {
        lead.body_number()
    };
    ask_files(actual as u32, result);
    Ok(())
}

pub(super) fn tick(lead: &Lead) {
    let Ok(mut slot) = SLOT.try_lock() else {
        return;
    };
    if settings::restore()
        || !settings::supports_mix(0)
        || lead.status.load(Relaxed) != READY
        || lead.other.load(Relaxed) != settings::character(0).key
    {
        *slot = None;
        STATUS.store(0, Relaxed);
        return;
    }
    let ped = local_player();
    if ped < 0x10000 {
        return;
    }
    let Some(record) = mem::u64(ped as usize + 0x20).map(|r| r as usize) else {
        return;
    };
    if record == 0 || (record != lead.record.load(Relaxed) && record != lead.body_record()) {
        return;
    }
    let face = settings::character(0);
    let donor = settings::donor(0);
    let key = if settings::body_theirs(0) {
        donor.unwrap_or(face).key
    } else {
        LUCIA_KEY
    };
    let choice = Choice {
        session: SESSION.load(Relaxed),
        ped,
        record,
        face: face.key,
        body: key,
        outfit: settings::look(0),
    };
    let now = Instant::now();
    if slot.as_ref().map(|p| p.choice) != Some(choice) {
        let changed = slot
            .as_ref()
            .is_some_and(|p| p.choice.ped == ped && p.choice.body != key);
        if slot
            .as_ref()
            .is_some_and(|p| p.choice.session != choice.session)
        {
            SCRATCH.skin_stale.store(true, Relaxed)
        }
        let mixed = key != face.key;
        *slot = Some(Pending {
            choice,
            due: now + Duration::from_millis(350),
            tries: 0,
            done: !mixed && !changed,
            donor: Sixteen([0; 16]),
            result: Sixteen([0; 16]),
            prepared: false,
        });
        let active = record == lead.other_record.load(Relaxed);
        STATUS.store(
            if mixed || changed {
                1
            } else if active {
                5
            } else {
                0
            },
            Relaxed,
        );
        say(format_args!("BodyMix2.3: selected={} face={} player={ped:#x} record={record:#x} face_model_active={active}",
            donor.map_or(if key==LUCIA_KEY{"lucia"}else{face.id},|d|d.id),face.id));
        return;
    }
    let Some(p) = slot.as_mut() else { return };
    if p.done || now < p.due {
        return;
    }
    p.done = true;
    if key == face.key {
        lead.put_on();
        STATUS.store(
            if record == lead.other_record.load(Relaxed) {
                5
            } else {
                0
            },
            Relaxed,
        );
        return;
    }
    let Some(model) = lookup(key).filter(|m| m.number != NO_MODEL && m.record >= 0x10000) else {
        STATUS.store(4, Relaxed);
        say(format_args!("BodyMix2.3: donor unavailable"));
        return;
    };
    if p.tries == 0 {
        let (preset, filed) = look_of(model.number, 0);
        if filed == 0 || Some(filed) != mem::u32(model.record + RECORD_WARDROBE) {
            STATUS.store(4, Relaxed);
            say(format_args!("BodyMix2.3: invalid donor preset"));
            return;
        }
        p.donor.0 = preset;
        let number = if record == lead.record.load(Relaxed) {
            lead.number.load(Relaxed)
        } else {
            lead.body_number()
        };
        ask_files(number as u32, p.donor.0.as_ptr() as usize);
        p.tries = 1;
        p.done = false;
        p.due = now + Duration::from_millis(300);
        return;
    }
    if !p.prepared {
        if let Err(e) = prepare(p, lead, &model) {
            STATUS.store(3, Relaxed);
            say(format_args!("BodyMix2.3: preview skipped: {e}"));
            return;
        }
        p.prepared = true;
        p.done = false;
        p.due = now + Duration::from_millis(150);
        return;
    }
    if SESSION.load(Relaxed) != choice.session || local_player() != ped {
        return;
    }
    let ptr = p.result.0.as_ptr() as usize;
    REQUEST.store(ptr as u64, Relaxed);
    let taken = lead.dress_player(ptr, "BodyMix2.3 preview");
    REQUEST.store(0, Relaxed);
    if taken {
        STATUS.store(if record == model.record { 6 } else { 2 }, Relaxed);
    } else if p.tries < 4 {
        p.tries += 1;
        p.done = false;
        p.due = now + Duration::from_millis(300);
    } else {
        STATUS.store(4, Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lucia_to_mandy_preserves_garments() {
        let body = vec![
            (0x144e6ee3, HEAD.1),
            (0x9b098d4e, EYES.1),
            (0x18cd978d, HEAD.1),
            (0xdaf6ac13, HEAD.1),
        ];
        let old = [probe(&body, HEAD).unwrap(), probe(&body, EYES).unwrap()];
        let result = swap_parts(&body, old, [HEAD, EYES]).unwrap();
        assert_eq!(&result[..2], &[HEAD, EYES]);
        assert_eq!(&result[2..], &body[2..]);
        let mut bad = body.clone();
        bad.push(HEAD);
        assert_eq!(probe(&bad, HEAD), None);
    }
    #[test]
    fn only_unambiguous_displacement() {
        let a = [(1, 1), (2, 1), (3, 1)];
        assert_eq!(displaced(&a, &[HEAD, a[1], a[2]], HEAD), Some(a[0]));
        assert_eq!(displaced(&a, &[HEAD, a[1]], HEAD), None);
        assert_eq!(displaced(&a, &[HEAD, a[1], (5, 1)], HEAD), None);
        assert_eq!(displaced(&a, &a, HEAD), None);
    }
    #[test]
    fn preserve_donor_except_head_and_eyes() {
        let a = [(1, 1), (2, 1), (3, 1), (4, 1)];
        assert_eq!(
            swap_parts(&a, [a[1], a[3]], [HEAD, EYES]).unwrap(),
            vec![a[0], HEAD, a[2], EYES]
        );
        assert!(swap_parts(&a, [a[1], a[1]], [HEAD, EYES]).is_none());
        assert!(swap_parts(&a, [a[0], a[1]], [HEAD, a[2]]).is_none());
    }
}
