// Local visual switching on the existing player. Never recreate or transfer control of a ped.
use super::*;
#[path="closet.rs"]
pub(crate) mod closet;
use std::time::{Duration, Instant};
type Part = (u32, u32);
type Face = [Part; 2];
const HEAD: Part = (0xda41b1ae, 0x44e21c90);
const EYES: Part = (0x9342c964, 0x44e21c90);
const HEAD_CAT: u32 = 0x378ad10c;
const EYE_CAT: u32 = 0xea24b45e;
static SESSION: AtomicUsize = AtomicUsize::new(0);
static STATUS: AtomicUsize = AtomicUsize::new(0);
static REQUEST: AtomicU64 = AtomicU64::new(0);
static SCRATCH: Lead = Lead::new(0, "Preview", 0);
static PLAYER: Mutex<Option<(u64, usize, u32)>> = Mutex::new(None);
static SLOT: Mutex<Option<Pending>> = Mutex::new(None);
pub(super) fn reset() {
    closet::reset();
    SESSION.fetch_add(1, Relaxed);
    SCRATCH.skin_stale.store(true, Relaxed);
    if let Ok(mut p) = PLAYER.lock() {
        *p = None;
    }
    STATUS.store(0, Relaxed);
}
pub(super) fn retained(ped: u64, record: usize) -> Option<u32> {
    let (p, r, n) = (*PLAYER.lock().ok()?)?;
    (p == ped && r == record && r != 0 && p != 0).then_some(n)
}
pub(super) fn current_number(lead: &Lead) -> u32 {
    let p = local_player();
    retained(p, mem::u64(p as usize + 0x20).unwrap_or(0) as usize)
        .unwrap_or(lead.number.load(Relaxed) as u32)
}
pub(super) fn begin(ptr: usize) {
    REQUEST.store(ptr as u64, Relaxed)
}
pub(super) fn end() {
    REQUEST.store(0, Relaxed)
}
pub(super) fn own_request(ped: u64, look: u64) -> bool {
    look != 0 && REQUEST.load(Relaxed) == look && ped == local_player()
}
pub(crate) fn hint() -> &'static str {
    match STATUS.load(Relaxed) {
        1 => "Preparing look. Keep selection for a few seconds.",
        2 => "Look requested. Checking worn items.",
        3 => "Mix unavailable. Requested original look.",
        4 => "Look not confirmed. See BodyMix2.5 log.",
        5 => "Model active. Theirs follows the selected character.",
        6 => "Head and donor items confirmed. Skeleton on load.",
        7 => "Full look confirmed. Skeleton changes on load.",
        _ => "Theirs switches full looks. Named body mixes parts.",
    }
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

// MetaPed data layout for 1.0.2.1 documented in ACDevkit/Kerosene src/metaped.cpp.
// Read only the local player's equipped categories from the game thread.
fn equipped(ped: u64) -> Option<Vec<(u32, u32)>> {
    if ped < 0x10000 || ped != local_player() {
        return None;
    }
    let ecs = mem::u32(ped as usize + 0x9c)?;
    if ecs == 0 || ecs == u32::MAX {
        return None;
    }
    let addr = at(0x00fe83b0);
    let mut sig = [0u8; 12];
    if !mem::bytes(addr, &mut sig) || sig != [0x89, 0xc8, 0x25, 0, 0, 0x3e, 0, 0x3d, 0, 0, 6, 0] {
        return None;
    }
    // SAFETY: checked build signature; call game's ECS lookup for its own live local player.
    let meta = unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(u32) -> u64>(addr)(ecs) }
        as usize;
    let valid = |p: usize| (0x10000..0x7fff_ffff_f000).contains(&p);
    if !valid(meta) {
        return None;
    }
    let count = mem::u32(meta + 0x160)? as usize;
    if !(2..=128).contains(&count) {
        return None;
    }
    let mut items = Vec::with_capacity(count);
    for i in 0..count {
        let block = mem::u64(meta + 0x168 + (i / 3) * 8)? as usize;
        if !valid(block) {
            return None;
        }
        let def = mem::u64(block + (i % 3) * 0x28)? as usize;
        if !valid(def) {
            return None;
        }
        items.push((mem::u32(def + 0x50)?, mem::u32(def + 0x54)?));
    }
    (mem::u32(ped as usize + 0x9c) == Some(ecs)).then_some(items)
}

fn face_of(parts: &[Part], worn: &[(u32, u32)]) -> Option<Face> {
    let get = |cat| {
        let mut ids = worn.iter().filter(|x| x.1 == cat);
        let id = ids.next()?.0;
        if ids.next().is_some() {
            return None;
        }
        let mut found = parts.iter().filter(|x| x.0 == id);
        let p = *found.next()?;
        found.next().is_none().then_some(p)
    };
    let pair = [get(HEAD_CAT)?, get(EYE_CAT)?];
    (pair[0] != pair[1]).then_some(pair)
}
fn known(parts: &[Part]) -> Option<Face> {
    let choices = [[HEAD, EYES], [(0x144e6ee3, HEAD.1), (0x9b098d4e, EYES.1)]];
    let mut pairs = choices
        .into_iter()
        .filter(|pair| pair.iter().all(|p| parts.contains(p)));
    let first = pairs.next()?;
    pairs.next().is_none().then_some(first)
}
fn verify(parts: &[Part], face: Face, worn: &[(u32, u32)]) -> bool {
    face_of(parts, worn) == Some(face) && parts.iter().all(|p| worn.iter().any(|q| q.0 == p.0))
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Choice {
    session: usize,
    ped: u64,
    record: usize,
    face: u64,
    body: u64,
    outfit: usize,
}
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Start,
    Source,
    Donor,
    Apply,
    Confirm,
    Done,
}
struct Pending {
    choice: Choice,
    due: Instant,
    stage: Stage,
    attempt: u8,
    number: u32,
    donor: Sixteen,
    result: Sixteen,
    face: Option<Face>,
    expected: Pieces,
}
impl Pending {
    fn later(&mut self, stage: Stage, ms: u64) {
        if self.stage != stage {
            self.attempt = 0
        }
        self.stage = stage;
        self.due = Instant::now() + Duration::from_millis(ms)
    }
    fn dress(&self, lead: &Lead, ptr: usize, label: &str) -> bool {
        if self.choice.ped != local_player() || self.choice.session != SESSION.load(Relaxed) {
            return false;
        }
        begin(ptr);
        let ok = lead.dress_player(ptr, label);
        end();
        ok
    }
    fn step(&mut self, lead: &Lead) -> Result<(), &'static str> {
        let ch = self.choice;
        let original = lead.look.load(Relaxed);
        let full = ch.body == ch.face;
        match self.stage {
            Stage::Start => {
                if original < 0x10000 {
                    return Err("no source");
                }
                ask_files(self.number, original);
                self.later(Stage::Source, 180);
            }
            Stage::Source => {
                let parts = look_pieces(original as u64).ok_or("source parts")?;
                let worn = equipped(ch.ped).unwrap_or_default();
                let actual = face_of(&parts, &worn);
                self.face = actual.or_else(|| known(&parts));
                if full || self.face.is_none() {
                    if self.attempt == 0 || self.attempt == 5 {
                        self.dress(lead, original, "BodyMix2.5 full look");
                    }
                    if self.attempt > 0
                        && actual.is_some()
                        && (!full || verify(&parts, actual.unwrap(), &worn))
                    {
                        say(format_args!(
                            "BodyMix2.5: source confirmed head={:08x} eyes={:08x}",
                            actual.unwrap()[0].0,
                            actual.unwrap()[1].0
                        ));
                        if full {
                            STATUS.store(7, Relaxed);
                            self.stage = Stage::Done;
                            return Ok(());
                        }
                    } else {
                        if self.attempt >= 10 {
                            return Err("source readback");
                        }
                        self.attempt += 1;
                        self.later(Stage::Source, 175);
                        return Ok(());
                    }
                }
                let model = lookup(ch.body)
                    .filter(|m| m.number != NO_MODEL && m.record >= 0x10000)
                    .ok_or("donor")?;
                let (preset, filed) = look_of(model.number, 0);
                if filed == 0 || mem::u32(model.record + RECORD_WARDROBE) != Some(filed) {
                    return Err("donor preset");
                }
                self.donor.0 = preset;
                ask_files(self.number, self.donor.0.as_ptr() as usize);
                self.later(Stage::Donor, 300)
            }
            Stage::Donor => {
                let ptr = self.donor.0.as_ptr() as usize;
                let body = look_pieces(ptr as u64).ok_or("donor parts")?;
                if !(8..=128).contains(&body.len()) {
                    return Err("incomplete donor");
                }
                let worn = equipped(ch.ped).unwrap_or_default();
                let old = face_of(&body, &worn).or_else(|| if !closet::keep(){known(&body)}else{None});
                if old.is_none() {
                    if self.attempt >= 10 {
                        return Err("donor head or eyes");
                    }
                    if self.attempt == 0 || self.attempt == 5 {
                        self.dress(lead, ptr, "BodyMix2.5 donor fitting");
                    }
                    self.attempt += 1;
                    self.later(Stage::Donor, 175);
                    return Ok(());
                }
                let old = old.unwrap();
                let face = self.face.ok_or("face")?;
                let mut parts = swap_parts(&body, old, face).ok_or("duplicate slots")?;
                closet::mix(&mut parts,&worn);
                let filed = u32::from_le_bytes(self.donor.0[4..8].try_into().unwrap());
                self.result.0 = SCRATCH
                    .compose_custom(&parts, filed ^ 0x00240000)
                    .ok_or("compose")?;
                let result = self.result.0.as_ptr() as usize;
                let check = look_pieces(result as u64).ok_or("composition readback")?;
                if parts.len() != check.len() || !parts.iter().all(|p| check.contains(p)) {
                    return Err("composition mismatch");
                }
                say(format_args!("BodyMix2.5: mixed donor head={:08x} eyes={:08x} -> head={:08x} eyes={:08x}, {} other parts",old[0].0,old[1].0,face[0].0,face[1].0,parts.len()-2));
                self.expected = parts;
                ask_files(self.number, result);
                self.later(Stage::Apply, 200)
            }
            Stage::Apply => {
                if self.dress(
                    lead,
                    self.result.0.as_ptr() as usize,
                    "BodyMix2.5 mixed look",
                ) {
                    STATUS.store(2, Relaxed);
                    self.later(Stage::Confirm, 350)
                } else if self.attempt < 3 {
                    self.attempt += 1;
                    self.later(Stage::Apply, 200)
                } else {
                    return Err("dress refused");
                }
            }
            Stage::Confirm => {
                let worn = equipped(ch.ped).unwrap_or_default();
                let face = self.face.ok_or("face")?;
                if verify(&self.expected, face, &worn) {
                    STATUS.store(6, Relaxed);
                    self.stage = Stage::Done;
                    say(format_args!(
                        "BodyMix2.5: worn head, eyes and all {} donor items confirmed",
                        self.expected.len() - 2
                    ));
                } else if self.attempt < 5 {
                    self.attempt += 1;
                    self.later(Stage::Confirm, 200)
                } else {
                    say(format_args!(
                        "BodyMix2.5: unconfirmed, {} of {} items match",
                        self.expected
                            .iter()
                            .filter(|p| worn.iter().any(|q| q.0 == p.0))
                            .count(),
                        self.expected.len()
                    ));
                    if face_of(&self.expected, &worn) != Some(face) {
                        return Err("worn head mismatch");
                    }
                    STATUS.store(4, Relaxed);
                    self.stage = Stage::Done
                }
            }
            Stage::Done => {}
        }
        Ok(())
    }
}

fn needs_update(previous: Option<Choice>, choice: Choice, active: bool) -> bool {
    choice.body != choice.face
        || !active
        || previous.is_some_and(|p| {
            p.ped == choice.ped
                && p.session == choice.session
                && (p.body != choice.body || p.face != choice.face || p.outfit != choice.outfit)
        })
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
    if record == 0 {
        return;
    }
    let number = if record == lead.record.load(Relaxed) {
        lead.number.load(Relaxed) as u32
    } else if record == lead.body_record() {
        lead.body_number() as u32
    } else if let Some(n) = retained(ped, record) {
        n
    } else {
        return;
    };
    if number == NO_MODEL {
        return;
    }
    if let Ok(mut last) = PLAYER.lock() {
        *last = Some((ped, record, number))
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
    let prev = slot.as_ref().map(|p| p.choice);
    if prev != Some(choice) {
        let active = record == lead.other_record.load(Relaxed);
        let run = needs_update(prev, choice, active);
        *slot = Some(Pending {
            choice,
            number,
            due: Instant::now() + Duration::from_millis(350),
            stage: if run { Stage::Start } else { Stage::Done },
            attempt: 0,
            donor: Sixteen([0; 16]),
            result: Sixteen([0; 16]),
            face: None,
            expected: vec![],
        });
        STATUS.store(if run { 1 } else { 5 }, Relaxed);
        say(format_args!("BodyMix2.5: face={} body={} active_model={} face_model_active={active} live_change={run}",
            face.id,donor.map_or(if key==LUCIA_KEY{"lucia"}else{face.id},|c|c.id),number));
        return;
    }
    let Some(p) = slot.as_mut() else { return };
    if p.stage == Stage::Done || Instant::now() < p.due {
        return;
    }
    if let Err(reason) = p.step(lead) {
        p.stage = Stage::Done;
        if choice.body != choice.face {
            let ok = p.dress(lead, lead.look.load(Relaxed), "BodyMix2.5 restore source");
            STATUS.store(if ok { 3 } else { 4 }, Relaxed);
            say(format_args!(
                "BodyMix2.5: mix skipped: {reason}, restore requested={ok}"
            ));
        } else {
            STATUS.store(4, Relaxed);
            say(format_args!(
                "BodyMix2.5: full look not confirmed: {reason}"
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_or_mixed_switches_without_reload() {
        let start = Choice {
            session: 1,
            ped: 10,
            record: 20,
            face: 1,
            body: 1,
            outfit: 3,
        };
        assert!(!needs_update(None, start, true));
        let full = Choice {
            body: 2,
            face: 2,
            ..start
        };
        assert!(needs_update(Some(start), full, false));
        assert!(needs_update(Some(full), start, true));
        assert!(needs_update(Some(start), Choice { body: 2, ..start }, true));
    }
    #[test]
    fn reject_ambiguous_or_stale_readback() {
        let parts = [HEAD, EYES, (12, 4)];
        let worn = [(HEAD.0, HEAD_CAT), (EYES.0, EYE_CAT), (12, 33)];
        assert!(verify(&parts, [HEAD, EYES], &worn));
        assert!(!verify(&parts, [HEAD, EYES], &worn[..2]));
        assert!(face_of(&parts, &[worn[0], worn[1], worn[0]]).is_none());
        assert!(face_of(&parts, &[(22, HEAD_CAT), worn[1]]).is_none());
    }
    #[test]
    fn retained_only_for_same_player_and_model() {
        *PLAYER.lock().unwrap() = Some((10, 30, 55));
        assert_eq!(retained(10, 30), Some(55));
        assert_eq!(retained(11, 30), None);
        assert_eq!(retained(10, 31), None);
        reset();
        assert_eq!(retained(10, 30), None);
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
