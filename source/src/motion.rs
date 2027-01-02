//! BodyMix 2.7.7: per-player locomotion overlay.
//! Adapted from the GPL-3.0-or-later animation-group approach of Chaneklaus/Mandys-ReLove,
//! src/anim.rs (main), https://github.com/Chaneklaus/Mandys-ReLove.
//! No game assets included. All resources read from the player's game, no shared group tables modified.
//! Keep the original Lucia action/interaction/weapon slots; only verified locomotion slots are copied.

use crate::{hook::{self, Patch, Regs},mem};
use std::sync::{Mutex,atomic::{AtomicBool,AtomicU32,AtomicU64,AtomicUsize,Ordering::{Acquire,Relaxed,Release}}};
use std::time::{Duration,Instant};
use windows_sys::Win32::System::Memory::{VirtualAlloc,MEM_COMMIT,MEM_RESERVE,PAGE_READWRITE};
const SITE:usize=0x0087_b145;
const TARGET:usize=0x0087_b1a0;
const SITE_BYTES:[u8;5]=[0xe8,0x56,0,0,0];
const GROUPS:usize=0x09dc_5d28;
const SLOT_COUNT:usize=0x0800_a26c;
const SLOT_BUCKETS:usize=0x0800_a268;
const SLOT_MAP:usize=0x0800_a270;
const SET_COUNT:usize=0x0800_a25c;
const SETS:usize=0x0800_a260;
const GROUP_SIZE:usize=0x220;
const NAME:usize=8;
const TABLE_CAPACITY:usize=0x48;
const TABLE_COUNT:usize=0x4c;
const TABLE:usize=0x50;
const DEFAULT_SET:usize=0x58;
const DEFAULT_MOTION:usize=0x68;
const RESOLVED:usize=0x218;
const OBJ_NAME:usize=0x150;
const OBJ_GROUP:usize=0x158;
const LOCAL_PLAYER:usize=0x0ab5_6e38;
const LUCIA:u32=0x2fe5_af54;
pub(crate) const MANDY_KEY:u64=0x9546_0bfd_b390_7738;
pub(crate) const VICKI_KEY:u64=0x6307_3d1e_e4a0_783a;
// Ambient female is a weighted draw, not itself a movement group. From the same
// author's GPL ReCast src/donors.rs and src/anim.rs (https://github.com/Chaneklaus/ReCast).
const WOMEN:u32=0x4847_b903;
const WOMEN_STYLES:[(u32,u32);14]=[
 (0x3c5c_31c6,2),(0x513b_5bac,2),(0x62f5_ff21,2),(0x2ca0_9277,2),(0x4062_b9fb,2),(0x0861_c9fa,2),(0x1a20_6d77,2),(0xe3b5_00a1,2),
 (0x7d00_4694,1),(0xcf99_ebc6,1),(0x99df_8052,1),(0x43a5_45a3,1),(0x8f29_dccb,1),(0x9a67_f347,1)];
fn female_draw(seed:u16)->u32{
 let mut roll=u32::from(seed)%WOMEN_STYLES.iter().map(|s|s.1).sum::<u32>();
 for (group,weight) in WOMEN_STYLES{if roll<weight{return group}roll-=weight;}
 WOMEN_STYLES[0].0
}
pub(crate) const COMBAT_EXTRA:[usize;5]=[0x10c,0x110,0x114,0x118,0x11c];
// ReLove's normal, stairs, heels, moods, wading and stealth slots. Conversation,
// interaction_strafe, weapon, combat, vault and injured/cautious slots deliberately omitted.
const NORMAL:u32=0x4f48_5502;
const DAILY:[u32;17]=[NORMAL,0x12d8_587e,0xe4e4_3922,0xf4e1_cc96,0xfca8_b763,0x2be8_2a5d,0x691f_7b59,
    0x2006_b873,0x545d_703e,0x41bc_6015,0xc05c_5dbc,0xd430_5617,0x3e0c_1907,0xbe0a_92b3,0xccb2_1c4e,0xfaa5_5ba1,0x74a0_bcb7];

fn index(key:u64)->Option<usize>{match key{MANDY_KEY=>Some(0),VICKI_KEY=>Some(1),_=>None}}
pub(crate) fn supported(key:u64)->bool{index(key).is_some()}
pub(crate) fn combat_fields(mut fields:Vec<usize>,enabled:bool)->Vec<usize>{
    if enabled{for off in COMBAT_EXTRA{if !fields.contains(&off){fields.push(off);}}}
    fields
}
trait Peek{
    fn bytes(&self,at:usize,out:&mut[u8])->bool;
    fn u8(&self,at:usize)->Option<u8>{let mut b=[0;1];self.bytes(at,&mut b).then_some(b[0])}
    fn u16(&self,at:usize)->Option<u16>{let mut b=[0;2];self.bytes(at,&mut b).then(||u16::from_le_bytes(b))}
    fn u32(&self,at:usize)->Option<u32>{let mut b=[0;4];self.bytes(at,&mut b).then(||u32::from_le_bytes(b))}
    fn u64(&self,at:usize)->Option<u64>{let mut b=[0;8];self.bytes(at,&mut b).then(||u64::from_le_bytes(b))}
}
struct Game;
impl Peek for Game{fn bytes(&self,at:usize,out:&mut[u8])->bool{mem::bytes(at,out)}}

/// Why no copy is made: not yet (try again), or never (nothing is installed).
#[derive(Debug, PartialEq)]
pub enum NoCopy {
    NotYet(String),
    Wrong(String),
}

/// Looks a key up in one of the game's hash maps.
fn find_in_map(m: &impl Peek, buckets: u32, table: u64, bucket: usize, entry: usize, key: u32) -> Result<Option<usize>, String> {
    if buckets == 0 || buckets > 4096 || table < 0x1_0000 {
        return Err(format!("a map of {buckets} buckets at {table:#x}"));
    }
    let mut all = vec![0u8; buckets as usize * bucket];
    if !m.bytes(table as usize, &mut all) {
        return Err(format!("a map at {table:#x} that cannot be read"));
    }
    for b in 0..buckets as usize {
        let k = &all[b * bucket..][..bucket];
        for i in 0..16 {
            let at = 16 + entry * i;
            if k[i] & 0x80 == 0 && u32::from_le_bytes([k[at], k[at + 1], k[at + 2], k[at + 3]]) == key {
                return Ok(Some(table as usize + b * bucket + at));
            }
        }
    }
    Ok(None)
}

/// A group's record by its name.
fn group(m: &impl Peek, base: usize, name: u32) -> Result<usize, NoCopy> {
    let manager = m.u64(base + GROUPS).unwrap_or(0);
    if manager < 0x1_0000 {
        return Err(NoCopy::NotYet("the game's groups are not there yet".into()));
    }
    let manager = manager as usize;
    let (Some(buckets), Some(table)) = (m.u32(manager + 0x640), m.u64(manager + 0x648)) else {
        return Err(NoCopy::NotYet("the groups' map cannot be read yet".into()));
    };
    if buckets == 0 {
        return Err(NoCopy::NotYet("the groups' map is empty yet".into()));
    }
    let at = find_in_map(m, buckets, table, 0x110, 16, name).map_err(|e| NoCopy::Wrong(format!("groups: {e}")))?;
    let Some(at) = at else { return Err(NoCopy::NotYet(format!("no group {name:08x} yet"))) };
    let record = m.u64(at + 8).unwrap_or(0) as usize;
    if record < 0x1_0000 || m.u32(record + NAME) != Some(name) {
        return Err(NoCopy::Wrong(format!("the group {name:08x} is at {record:#x} and does not hold its name")));
    }
    if m.u8(record + RESOLVED) != Some(1) {
        return Err(NoCopy::NotYet(format!("the group {name:08x} is not made yet")));
    }
    Ok(record)
}

/// A slot's index in the groups' tables.
fn slot_index(m: &impl Peek, base: usize, slots: usize, name: u32) -> Result<u16, NoCopy> {
    let (Some(buckets), Some(table)) = (m.u32(base + SLOT_BUCKETS), m.u64(base + SLOT_MAP)) else {
        return Err(NoCopy::Wrong("the slots' map cannot be read".into()));
    };
    let at = find_in_map(m, buckets, table, 0x90, 8, name).map_err(|e| NoCopy::Wrong(format!("slots: {e}")))?;
    let Some(at) = at else { return Err(NoCopy::Wrong(format!("no slot {name:08x}"))) };
    match m.u16(at + 4) {
        Some(i) if (i as usize) < slots => Ok(i),
        i => Err(NoCopy::Wrong(format!("the slot {name:08x} has the index {i:?} of {slots}"))),
    }
}

/// A group's table, checked against the number of slots.
fn table_of(m: &impl Peek, record: usize, slots: usize) -> Result<usize, NoCopy> {
    let (count, capacity, table) = (m.u32(record + TABLE_COUNT), m.u32(record + TABLE_CAPACITY), m.u64(record + TABLE).unwrap_or(0));
    if count != Some(slots as u32) || capacity.is_none_or(|c| (c as usize) < slots) || table < 0x1_0000 {
        return Err(NoCopy::Wrong(format!("the group at {record:#x} has a table of {count:?} of {capacity:?} at {table:#x}, not of {slots}")));
    }
    Ok(table as usize)
}

/// The set a group gives a slot, checked to belong to that slot.
fn set_of(m: &impl Peek, sets: (usize, u32), table: usize, slot: (u32, u16)) -> Result<(u16, usize), String> {
    let (name, index) = slot;
    let value = m.u16(table + 2 * index as usize).ok_or("a table that cannot be read")?;
    if value == 0xffff || value as u32 >= sets.1 {
        return Err(format!("the slot {name:08x} gives the set {value:#x} of {}", sets.1));
    }
    let set = m.u64(sets.0 + 8 * value as usize).unwrap_or(0) as usize;
    if set < 0x1_0000 || m.u32(set + NAME) != Some(name) {
        return Err(format!("the set {value:#x} of the slot {name:08x} is not of it"));
    }
    Ok((value, set))
}

/// A group's walking sets and its default set and motion.
#[derive(Debug)]
struct Plan{source:u32,record:[u8;GROUP_SIZE],table:Vec<u8>,changed:usize}
fn plan(m:&impl Peek,base:usize,donor:u32)->Result<Plan,NoCopy>{
    if donor==0||donor==LUCIA{return Err(NoCopy::Wrong("no distinct native movement group".into()))}
    let lucia=group(m,base,LUCIA)?;
    let native=group(m,base,donor)?;
    let slots=m.u32(base+SLOT_COUNT).unwrap_or(0) as usize;
    if slots==0||slots>4096{return Err(NoCopy::Wrong(format!("bad slot count {slots}")))}
    let sets=(m.u64(base+SETS).unwrap_or(0) as usize,m.u32(base+SET_COUNT).unwrap_or(0));
    if sets.0<0x10000||sets.1==0||sets.1>0x10000{return Err(NoCopy::Wrong("invalid movement set table".into()))}
    let lt=table_of(m,lucia,slots)?;
    let nt=table_of(m,native,slots)?;
    let mut record=[0;GROUP_SIZE];
    let mut table=vec![0;slots*2];
    if !m.bytes(lucia,&mut record)||!m.bytes(lt,&mut table){return Err(NoCopy::NotYet("Lucia movement group unavailable".into()))}
    let normal=slot_index(m,base,slots,NORMAL)?;
    let (_,lucia_set)=set_of(m,sets,lt,(NORMAL,normal)).map_err(NoCopy::Wrong)?;
    let (normal_val,donor_set)=set_of(m,sets,nt,(NORMAL,normal)).map_err(NoCopy::Wrong)?;
    if m.u64(lucia+DEFAULT_SET)!=Some(lucia_set as u64)||m.u64(native+DEFAULT_SET)!=Some(donor_set as u64){
        return Err(NoCopy::Wrong("native default motion is not the validated normal set".into()))
    }
    let motion=m.u64(native+DEFAULT_MOTION).filter(|p|*p!=0).ok_or_else(||NoCopy::Wrong("native default motion missing".into()))?;
    record[DEFAULT_SET..DEFAULT_SET+8].copy_from_slice(&(donor_set as u64).to_le_bytes());
    record[DEFAULT_MOTION..DEFAULT_MOTION+8].copy_from_slice(&motion.to_le_bytes());
    let mut changed=0;
    for name in DAILY{
        let Ok(at)=slot_index(m,base,slots,name)else{continue};
        // A slot may lack a compatible native animation; leave Lucia's intact.
        let Ok((lv,_))=set_of(m,sets,lt,(name,at))else{continue};
        let Ok((nv,_))=set_of(m,sets,nt,(name,at))else{continue};
        if lv!=nv{
            table[at as usize*2..at as usize*2+2].copy_from_slice(&nv.to_le_bytes());changed+=1;
        }
    }
    if u16::from_le_bytes(table[normal as usize*2..normal as usize*2+2].try_into().unwrap())!=normal_val||changed==0{
        return Err(NoCopy::Wrong("no independently validated daily movement slots".into()))
    }
    Ok(Plan{source:donor,record,table,changed})
}
// Immutable private copy per character: never free a pointer still held by an engine object.
fn allocate(p:&Plan)->Option<usize>{
    let size=(GROUP_SIZE+p.table.len()+0xfff)&!0xfff;
    let at=unsafe{VirtualAlloc(std::ptr::null(),size,MEM_RESERVE|MEM_COMMIT,PAGE_READWRITE)}as usize;
    if at==0{return None}
    let table=at+GROUP_SIZE;
    unsafe{
        std::ptr::copy_nonoverlapping(p.record.as_ptr(),at as *mut u8,GROUP_SIZE);
        std::ptr::copy_nonoverlapping(p.table.as_ptr(),table as *mut u8,p.table.len());
        ((at+TABLE)as *mut u64).write(table as u64);
        ((at+TABLE_CAPACITY)as *mut u32).write((p.table.len()/2)as u32);
        ((at+TABLE_COUNT)as *mut u32).write((p.table.len()/2)as u32);
    }
    Some(at)
}
static BASE:AtomicUsize=AtomicUsize::new(0);
static RECORD:[AtomicU64;2]=[const{AtomicU64::new(0)};2];
static DONORS:[AtomicU64;2]=[const{AtomicU64::new(0)};2];
static COPY:[AtomicU64;2]=[const{AtomicU64::new(0)};2];
// 0 disabled; 1 Mandy; 2 Vicki.
static ACTIVE:AtomicU32=AtomicU32::new(0);
// The game-thread activity guard overrides the slower worker immediately.
// With no ViceHook callback, the original worker-only fallback is unchanged.
static STORY_BLOCK:AtomicBool=AtomicBool::new(false);
const FREE_STABLE:Duration=Duration::from_secs(2);
#[derive(Default)]
struct StoryGate { free_since:Option<Instant> }
impl StoryGate {
    // 0 unknown, 1 settling after activity, 2 scripted, 3 stable free roam.
    fn sample(&mut self,activity:Option<bool>,now:Instant)->u64 {
        match activity {
            None=>{self.free_since=None;0},
            Some(true)=>{self.free_since=None;2},
            Some(false)=>{
                let start=*self.free_since.get_or_insert(now);
                if now.saturating_duration_since(start)>=FREE_STABLE {3}else{1}
            }
        }
    }
}
static STORY_GATE:Mutex<StoryGate>=Mutex::new(StoryGate{free_since:None});
pub(crate) fn story_gate()->u64 {
    let status=STORY_GATE.try_lock().map(|mut g|g.sample(crate::wears::scripted_activity(),Instant::now())).unwrap_or(0);
    STORY_BLOCK.store(status!=3,Release);
    status
}
pub(crate) fn story_diagnostic()->(bool,u32,u64,u64,u64) {
    (STORY_BLOCK.load(Acquire),ACTIVE.load(Acquire),APPLIED[0].load(Relaxed),APPLIED[1].load(Relaxed),RESTORED.load(Relaxed))
}
fn effective_active(active:u32,blocked:bool)->u32 { if blocked {0}else{active} }
static APPLIED:[AtomicU64;2]=[const{AtomicU64::new(0)};2];
static RESTORED:AtomicU64=AtomicU64::new(0);
struct Attempt{last:Option<Instant>,group:u32,said:String,reported:u64}
static ATTEMPT:Mutex<[Attempt;2]>=Mutex::new([const{Attempt{last:None,group:0,said:String::new(),reported:0}};2]);

pub(crate) fn capture(key:u64,record:usize,first:u32,second:u32){
    if let Some(i)=index(key){
        DONORS[i].store((u64::from(second)<<32)|u64::from(first),Release);
        RECORD[i].store(record as u64,Release);
    }
}
fn candidates(i:usize,pair:u64,seed:u16)->Vec<u32>{
    // Mandy's model is known to use the ambient-female draw. Vicki's group is
    // resolved from her unmodified +0x1fc; +0x218 is a card identifier, logged only.
    let group=if i==0{WOMEN}else{pair as u32};
    match group{0|LUCIA=>vec![],WOMEN=>vec![female_draw(seed)],g=>vec![g]}
}
fn plausible(p:u64)->bool{(0x10000..0x8000_0000_0000).contains(&p)&&p&7==0}
fn decision(name:u32,current:u64,ours:[u64;2],desired:u64)->Option<u64>{
    let ours_now=current!=0&&ours.contains(&current);
    if name==LUCIA&&desired!=0{(current!=desired).then_some(desired)}
    else if ours_now{Some(0)}else{None}
}
// Worker callback: no allocations, mutex, logging, or game calls. Keep other NPCs
// and all other player models on the original movement system.
unsafe extern "C" fn walk_group(regs:*mut Regs){
    let copies=[COPY[0].load(Acquire),COPY[1].load(Acquire)];
    if copies==[0,0]{return}
    let obj=unsafe{(*regs).rcx};
    if !plausible(obj){return}
    let obj=obj as usize;
    let (name,current)=unsafe{(std::ptr::read_volatile((obj+OBJ_NAME)as *const u32),std::ptr::read_volatile((obj+OBJ_GROUP)as *const u64))};
    let active=effective_active(ACTIVE.load(Acquire),STORY_BLOCK.load(Acquire));
    let mut desired=0;
    if (1..=2).contains(&active)&&name==LUCIA{
        let i=(active-1)as usize;
        let base=BASE.load(Acquire);
        let ped=unsafe{std::ptr::read_volatile(obj as *const u64)};
        let local=if base==0{0}else{unsafe{std::ptr::read_volatile((base+LOCAL_PLAYER)as *const u64)}};
        if plausible(ped)&&ped==local&&copies[i]!=0&&unsafe{std::ptr::read_volatile((ped as usize+0x20)as *const u64)}==RECORD[i].load(Acquire){
            desired=copies[i];
        }
    }
    if let Some(new)=decision(name,current,copies,desired){
        unsafe{std::ptr::write_volatile((obj+OBJ_GROUP)as *mut u64,new)};
        if new==0{RESTORED.fetch_add(1,Relaxed);}else if active>0&&active<=2{APPLIED[(active-1)as usize].fetch_add(1,Relaxed);}
    }
}
pub(crate) fn prepare_hook(base:usize)->Result<Patch,String>{
    let mut found=[0;5];
    if !mem::bytes(base+SITE,&mut found)||found!=SITE_BYTES{return Err(format!("motion signature mismatch: {found:02x?}"))}
    hook::redirect_call(base+SITE,base+TARGET,walk_group,false,"BodyMix 2.7.7 daily locomotion")
}
pub(crate) fn enable(base:usize){BASE.store(base,Release);crate::log("BodyMix Lite 2.7.7: daily locomotion hook installed; private movement tables pending")}
pub(crate) fn step(){
    let base=BASE.load(Acquire);
    if base==0{return}
    let key=crate::wears::motion_target();
    let Some(i)=index(key)else{ACTIVE.store(0,Release);return};
    let captured=RECORD[i].load(Acquire);
    if captured==0{ACTIVE.store(0,Release);return}
    let pair=DONORS[i].load(Acquire);
    let player=mem::u64(base+LOCAL_PLAYER).unwrap_or(0);
    if !plausible(player)||mem::u64(player as usize+0x20)!=Some(captured){ACTIVE.store(0,Release);return}
    // ReCast: ordinary cast members draw from their model key; Mandy uses the player's seed.
    let seed=if i==0{Game.u16(player as usize+0xf8).unwrap_or(key as u16)}else{key as u16};
    let Ok(mut a)=ATTEMPT.try_lock()else{return};
    let a=&mut a[i];
    let who=if i==0{"Mandy"}else{"Vicki"};
    if COPY[i].load(Acquire)==0 && a.last.is_none_or(|t|t.elapsed()>=Duration::from_secs(2)){
        a.last=Some(Instant::now());
        let mut failures=Vec::new();
        for candidate in candidates(i,pair,seed){
            match plan(&Game,base,candidate){
                Ok(p)=>match allocate(&p){
                    Some(copy)=>{
                        COPY[i].store(copy as u64,Release);
                        a.group=p.source;
                        a.said.clear();
                        crate::log(&format!("BodyMix 2.7.7 motion: {who} donor={:08x} native_record_groups={:08x}/{:08x} validated daily slots={} private copy={copy:#x}; combat and interaction slots unchanged",p.source,pair as u32,(pair>>32)as u32,p.changed));
                        break
                    }
                    None=>{failures.push("private allocation failed".to_string());break}
                },
                Err(e)=>failures.push(format!("{candidate:08x}: {e:?}"))
            }
        }
        if COPY[i].load(Acquire)==0{
            let message=format!("BodyMix 2.7.7 motion: {who} waiting/fallback to Lucia; original groups={:08x}/{:08x}; {}",pair as u32,(pair>>32)as u32,failures.join("; "));
            if a.said!=message{crate::log(&message);a.said=message;}
        }
    }
    ACTIVE.store(if COPY[i].load(Acquire)!=0{(i+1)as u32}else{0},Release);
    let n=APPLIED[i].load(Relaxed);
    if n!=a.reported{a.reported=n;crate::log(&format!("BodyMix 2.7.7 motion: {who} applied={n} donor={:08x} restored={}",a.group,RESTORED.load(Relaxed)));}
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn story_guard_blocks_unknown_mission_and_brief_free_roam(){
  let mut guard=StoryGate::default();let now=Instant::now();
  let at=|ms|now+Duration::from_millis(ms);
  assert_eq!(guard.sample(None,now),0);
  assert_eq!(guard.sample(Some(false),at(1)),1);
  assert_eq!(guard.sample(Some(false),at(2001)),3);
  assert_eq!(guard.sample(Some(true),at(2050)),2);
  assert_eq!(guard.sample(Some(false),at(2100)),1);
  assert_eq!(guard.sample(Some(true),at(3000)),2);
  assert_eq!(guard.sample(Some(false),at(3100)),1);
  assert_eq!(guard.sample(None,at(5100)),0);
  assert_eq!(guard.sample(Some(false),at(5200)),1);
  assert_eq!(guard.sample(Some(false),at(7200)),3);
 }
 #[test]fn story_guard_overrides_worker_and_restores_only_private_group(){
  assert_eq!(effective_active(1,true),0);
  assert_eq!(effective_active(2,true),0);
  assert_eq!(effective_active(1,false),1);
  assert_eq!(decision(LUCIA,100,[100,200],u64::from(effective_active(1,true))),Some(0));
  assert_eq!(decision(LUCIA,77,[100,200],0),None);
 }
 #[test]fn combat_fields_are_opt_in_and_deduplicated(){
  assert_eq!(combat_fields(vec![0x170,0x110],false),vec![0x170,0x110]);
  let v=combat_fields(vec![0x170,0x110],true);assert_eq!(v.len(),6);assert!(COMBAT_EXTRA.iter().all(|off|v.contains(off)));
 }
 #[test]fn donor_is_per_character(){
  assert_eq!(candidates(0,0x3333333322222222,0),vec![WOMEN_STYLES[0].0]);
  assert_eq!(candidates(1,0x3333333322222222,0),vec![0x22222222]);
  assert_eq!(candidates(1,WOMEN as u64,VICKI_KEY as u16),vec![0x3c5c_31c6]);
  assert_eq!(candidates(0,WOMEN as u64,2),vec![0x513b_5bac]);
  assert!(candidates(1,LUCIA as u64,0).is_empty());
  assert_eq!(index(MANDY_KEY),Some(0));assert_eq!(index(VICKI_KEY),Some(1));assert_eq!(index(0),None);
 }
 #[test]fn only_selected_player_changes_and_restore_old_copy(){
  let copies=[100,200];
  assert_eq!(decision(LUCIA,77,copies,100),Some(100));
  assert_eq!(decision(LUCIA,100,copies,200),Some(200));
  assert_eq!(decision(LUCIA,100,copies,0),Some(0));
  assert_eq!(decision(LUCIA,77,copies,0),None);
  assert_eq!(decision(0xdead,100,copies,200),Some(0));
  assert_eq!(decision(0xdead,77,copies,200),None);
 }
 #[test]fn no_interaction_slots_or_duplicate_slots(){
  let mut a=DAILY.to_vec();a.sort_unstable();a.dedup();assert_eq!(a.len(),DAILY.len());
  for h in [0x4ac0_e569,0x79e7_c4cd,0x6f1d_af39,0xb47b_0bcb,0x483b_a5c8,0x391d_e9e0]{assert!(!DAILY.contains(&h));}
  assert!(DAILY.contains(&NORMAL));
 }

 // Sparse memory fixture of the game's group, slot and set registries.
 #[derive(Default)]struct Fake(std::collections::BTreeMap<usize,u8>);
 impl Fake{
  fn put(&mut self,at:usize,b:&[u8]){for(i,x)in b.iter().enumerate(){self.0.insert(at+i,*x);}}
  fn d(&mut self,at:usize,v:u32){self.put(at,&v.to_le_bytes());}
  fn q(&mut self,at:usize,v:u64){self.put(at,&v.to_le_bytes());}
  fn map(&mut self,at:usize,size:usize,entry:usize,values:&[(u32,u64)]){
   self.put(at,&vec![0x80;size]);
   for(i,(k,v))in values.iter().copied().enumerate(){self.put(at+i,&[0]);let a=at+16+entry*i;self.d(a,k);
    if entry==16{self.q(a+8,v)}else{self.put(a+4,&(v as u16).to_le_bytes())}
   }
  }
 }
 impl Peek for Fake{fn bytes(&self,at:usize,out:&mut[u8])->bool{
  for(i,x)in out.iter_mut().enumerate(){let Some(v)=self.0.get(&(at+i))else{return false};*x=*v;}true
 }}
 fn fixture()->(Fake,usize,u32,usize){
  let mut m=Fake::default();let base=0x1000_0000;let manager=0x2000_0000;let groups=0x2100_0000;
  let slots=0x2200_0000;let sets=0x2300_0000;let lucia=0x2400_0000;let native=0x2500_0000;
  let lt=0x2600_0000;let nt=0x2700_0000;let donor=0x1234_5678;let talk=0x4ac0_e569;
  m.q(base+GROUPS,manager as u64);m.d(manager+0x640,1);m.q(manager+0x648,groups as u64);
  m.map(groups,0x110,16,&[(LUCIA,lucia as u64),(donor,native as u64)]);
  m.d(base+SLOT_COUNT,3);m.d(base+SLOT_BUCKETS,1);m.q(base+SLOT_MAP,slots as u64);
  m.map(slots,0x90,8,&[(NORMAL,0),(0x12d8_587e,1),(talk,2)]);
  m.d(base+SET_COUNT,6);m.q(base+SETS,sets as u64);
  for(i,name)in [NORMAL,0x12d8_587e,talk,NORMAL,0x12d8_587e,talk].into_iter().enumerate(){
   let p=0x2800_0000+i*0x100;m.q(sets+8*i,p as u64);m.d(p+NAME,name);
  }
  for (record,name,table,start) in [(lucia,LUCIA,lt,0usize),(native,donor,nt,3usize)]{
   m.put(record,&[0;GROUP_SIZE]);m.d(record+NAME,name);m.put(record+RESOLVED,&[1]);
   m.d(record+TABLE_CAPACITY,3);m.d(record+TABLE_COUNT,3);m.q(record+TABLE,table as u64);
   m.q(record+DEFAULT_SET,(0x2800_0000+start*0x100)as u64);m.q(record+DEFAULT_MOTION,0x2900_0000+start as u64);
   for slot in 0..3{m.put(table+2*slot,&((start+slot)as u16).to_le_bytes());}
  }
  (m,base,donor,native)
 }
 #[test]fn private_plan_keeps_interaction_and_original_tables(){
  let(m,base,donor,_)=fixture();
  let p=plan(&m,base,donor).unwrap();
  assert_eq!(p.changed,2);assert_eq!(p.table,vec![3,0,4,0,2,0]);
  assert_eq!(m.u16(0x2600_0000),Some(0));assert_eq!(m.u16(0x2700_0000),Some(3));
 }
 #[test]fn invalid_native_group_fails_closed(){
  let(mut m,base,donor,native)=fixture();
  assert!(plan(&m,base,LUCIA).is_err());
  assert!(plan(&m,base,0x1234_3333).is_err());
  m.q(native+DEFAULT_SET,0xDEADBEEF);assert!(plan(&m,base,donor).is_err());
 }
}
