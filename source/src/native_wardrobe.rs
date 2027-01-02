//! Native wardrobe policy: native selections take precedence over full-look replay.
//! Inspired by Mandy Love (Cosatal) and ReCast's native composition / passthrough.
//! Mandy tattoo IDs and catalogue tattoo slots: Mandy's ReLove 1.5.1 by Chaneklaus,
//! src/picked.rs and src/wears.rs, GPL-3.0-or-later. Live direct requests are
//! observed independently from the native BASE, which remains the save authority.
use super::*;
use std::time::{Duration,Instant};

static REPORTS:AtomicUsize=AtomicUsize::new(0);
pub(super) fn log(msg:std::fmt::Arguments){if REPORTS.fetch_add(1,Relaxed)<300{say(format_args!("BodyMix 2.7.8.7 Native Wardrobe: {msg}"));}}
pub(super) fn active(lead:&Lead)->bool{
    settings::native_wardrobe()&&scene_wardrobe::catalogue_ready()&&lead.index==0&&lead.live_wardrobe()&&lead.body_theirs()
        &&matches!(lead.other.load(Relaxed),MANDY_KEY|VICKI_KEY)
}
fn style(slot:u32)->bool{matches!(slot,0x864b03ae|0x83bc550a|0x7c50ad43|0xbc5d1108|0x83a664e7|
    0x9f7ce58f|0x83973cba|0x8cbffd53|0x53a1ec2c|0x424f80a0|0xb7f3eca1|0xc9469a2b)}
// ReLove's two original tattoos are optional cosmetics, not identity components.
const MANDY_TATTOOS:[u32;2]=[0xa28d_f068,0xbdee_046e];
// Independently verified against a checksum-valid native Vicki worn-key
// snapshot (preset 3) and all three readable native numbered presets 0,1,3.
// The actual live categories were 766ef65a and 312fa0f1. Neither ID occurs in
// the extracted retail catalogue. The SDK still requires live catalogue
// controls and excludes entries recognized at runtime, just as for Mandy.
const VICKI_TATTOOS:[u32;2]=[0x56c8_472f,0x9349_b1d7];
const VICKI_TATTOO_SLOTS:[u32;2]=[0x766e_f65a,0x312f_a0f1];
const MANDY_HEAD:u32=0xda41_b1ae;
pub(super) const TATTOOS_UNKNOWN:usize=4;
#[rustfmt::skip]
const TATTOOS: [u32; 164] = [
    0x006f_abe3, 0x012a_53de, 0x02a1_ff8c, 0x04d1_72f6, 0x082c_ae2b, 0x089b_9d09, 0x0c40_1bc2, 0x0d1f_1b4d,
    0x0d9b_4bc4, 0x0fe6_2d1b, 0x1292_6679, 0x1309_0c0c, 0x1509_eaff, 0x1527_e13c, 0x16af_092e, 0x17c0_9418,
    0x17ca_fac2, 0x18c9_3acd, 0x1f1e_163b, 0x1f58_90a9, 0x2423_5ca1, 0x24f9_02a2, 0x256a_3a62, 0x25c3_fbe2,
    0x25fb_1905, 0x2828_6d14, 0x2b32_474f, 0x2e3f_f261, 0x2eed_ce35, 0x2efc_9cdc, 0x302a_6ad5, 0x312f_a0f1,
    0x34e6_7252, 0x375c_d11a, 0x37ad_e687, 0x38e8_fa91, 0x399a_9c28, 0x399f_b475, 0x3a34_4dd0, 0x3c24_a7cb,
    0x3e31_b83c, 0x4052_0ccd, 0x413d_a039, 0x4196_01b4, 0x4214_a25d, 0x4226_6c96, 0x44dd_ca4a, 0x44eb_5200,
    0x47a5_d9db, 0x4a15_1301, 0x4ac1_b72a, 0x4c32_8051, 0x4f5c_ffdc, 0x5093_45d4, 0x50c9_6f0a, 0x51e0_0d73,
    0x533a_38d4, 0x5718_fedf, 0x5798_9f8a, 0x5939_ffe0, 0x5969_339c, 0x5a52_cdb7, 0x5c4a_dac3, 0x5cfb_929b,
    0x60b5_31c3, 0x60db_1bb0, 0x61cb_f41f, 0x63e6_86b7, 0x6594_d21d, 0x65cd_c12b, 0x66df_db06, 0x675a_069f,
    0x67c2_24c3, 0x68a2_bd50, 0x6905_7228, 0x69da_bb8b, 0x6b39_70a2, 0x7054_a1bb, 0x70c9_9fc5, 0x75eb_5122,
    0x764d_8a26, 0x766e_f65a, 0x76a6_da77, 0x7892_5e45, 0x7bb4_3cd5, 0x7fea_21f5, 0x8111_acbd, 0x8145_4a90,
    0x822a_4d8c, 0x86cc_072b, 0x87cc_5b32, 0x8827_6b28, 0x8cf6_10fc, 0x8ec4_f0aa, 0x9410_e79c, 0x97d5_8b97,
    0x980c_20e1, 0x99ad_9136, 0x9ab1_c4de, 0x9b5a_9421, 0x9d7f_c81c, 0x9f28_e232, 0xa34e_73fa, 0xa478_2c36,
    0xa87a_2e0f, 0xaa69_96b4, 0xab86_a011, 0xabb2_213b, 0xacbd_21c8, 0xad66_6f11, 0xaef4_908b, 0xb0ea_2a38,
    0xb249_c93b, 0xb28d_1f1a, 0xb302_4c9f, 0xb3a9_19f8, 0xb7e3_3546, 0xb933_9a05, 0xb9aa_0034, 0xba50_9595,
    0xbba3_35b4, 0xbef4_a1e0, 0xbefe_c37c, 0xc14b_d9a6, 0xc671_acaf, 0xc795_0f0f, 0xcdd2_0c03, 0xd094_f77e,
    0xd249_82fd, 0xd37f_7931, 0xd53a_cc89, 0xd5b7_625f, 0xd5cf_893b, 0xd75a_045f, 0xd775_abe6, 0xd9be_bef6,
    0xdb28_20cb, 0xdbd8_d6c2, 0xe0bb_7418, 0xe125_1173, 0xe232_c2d2, 0xe3a1_7fe7, 0xe534_fd0f, 0xe85f_0996,
    0xe8e4_417b, 0xe9e4_a2eb, 0xeb0b_acee, 0xeb40_99ee, 0xeb63_6bb7, 0xebd5_70e3, 0xec45_046e, 0xed13_b364,
    0xeda1_1c9a, 0xf13c_c158, 0xf1ba_7686, 0xf3a5_6b84, 0xf4a6_aca1, 0xf969_c61b, 0xf97f_a983, 0xfc7d_53d9,
    0xfcc0_c531, 0xfd51_ee81, 0xfd86_6d63, 0xfde1_c3b3,
];
fn tattoo_slot(s:u32)->bool{TATTOOS.binary_search(&s).is_ok()}
// Clean Body: only exact original preset items that the native item catalogue
// does not recognize. A purchased item in the same slot is never removed.
const CLEAN_LIMIT:usize=32;
static VICKI_WORN_REPORTED:AtomicBool=AtomicBool::new(false);
static MANDY_CLEAN:std::sync::OnceLock<Vec<u32>>=std::sync::OnceLock::new();
static VICKI_CLEAN:std::sync::OnceLock<Vec<u32>>=std::sync::OnceLock::new();
fn cleaned_ids(key:u64)->Option<&'static [u32]>{
    match key {MANDY_KEY=>MANDY_CLEAN.get(),VICKI_KEY=>VICKI_CLEAN.get(),_=>None}.map(Vec::as_slice)
}
pub(super) fn clean_enabled(key:u64)->bool{cleaned_ids(key).is_some_and(|ids|!ids.is_empty())}
fn strip_ids(parts:&mut Pieces,ids:&[u32])->usize{let n=parts.len();parts.retain(|p|!ids.contains(&p.0));n-parts.len()}
pub(super) fn strip_originals(parts:&mut Pieces,key:u64)->usize{cleaned_ids(key).map_or(0,|ids|strip_ids(parts,ids))}
pub(super) fn contains_originals(key:u64,parts:&Pieces)->bool{cleaned_ids(key).is_some_and(|ids|parts.iter().any(|p|ids.contains(&p.0)))}
pub(super) fn record_vicki_presets(looks:&[Pieces],core:&Pieces)->bool{
    if looks.len()!=15||core.len()<16||looks.iter().any(|p|p.len()<20){return false}
    let counts:Vec<_>=VICKI_TATTOOS.iter().map(|id|looks.iter().filter(|p|p.iter().any(|x|x.0==*id)).count()).collect();
    say(format_args!("BodyMix 2.7.8.7 Clean Body: Vicki known original tattoo IDs={VICKI_TATTOOS:08x?}; present in {counts:?}/15 native presets"));
    true
}
fn raw_clean_candidates(key:u64)->Option<&'static [u32]>{match key{
    MANDY_KEY=>Some(&MANDY_TATTOOS),VICKI_KEY=>Some(&VICKI_TATTOOS),_=>None}}
// A numbered preset changes style, not tattoo ownership. Retain exact current
// catalogue tattoo variants, and strip only the originals independently approved
// by Clean Body. Never infer removal merely from the tattoo category.
fn preset_tattoos(preset:&Pieces,current:&Pieces,approved:&[u32],slot:impl Fn(u32)->Option<u32>)->Pieces{
    let is_tattoo=|id|slot(id).is_some_and(tattoo_slot);
    let mut out:Pieces=preset.iter().filter(|p|!approved.contains(&p.0)&&!is_tattoo(p.0)).copied().collect();
    for &p in current{
        if !approved.contains(&p.0)&&is_tattoo(p.0)&&!out.contains(&p){out.push(p);}
    }
    out
}
pub(super) fn preset_with_tattoos(key:u64,preset:&Pieces,current:&Pieces)->Option<Pieces>{
    // Wait for the existing runtime catalogue proof. An unclassified original
    // must not be silently restored or removed by an unverified preset dress.
    let approved=cleaned_ids(key)?;
    let mut out=preset_tattoos(preset,current,approved,scene_wardrobe::slot_of);
    // Preserve exact presence/absence for any known original not approved for
    // automatic removal, including non-catalogue originals.
    for &id in raw_clean_candidates(key)?{
        out.retain(|p|p.0!=id);
        if !approved.contains(&id){out.extend(current.iter().filter(|p|p.0==id).copied());}
    }
    if !valid(key,&out){return None}
    Some(out)
}
#[test]
fn preset_tattoo_selection_preserves_purchased_variants_not_originals(){
    let preset=vec![(1,7),(2,8),(3,9),(4,1)];
    let worn=vec![(1,7),(2,10),(5,11),(6,12)];
    let slot=|id|match id{1|2|3|5=>Some(0x312f_a0f1),_=>None};
    assert_eq!(preset_tattoos(&preset,&worn,&[1],slot),vec![(4,1),(2,10),(5,11)]);
}
fn clean_allowed(key:u64)->bool{
    let lead=&LEADS[0];let ped=local_player();
    active(lead)&&(live_target()==key||scene_wardrobe::native_scene_cleanup(key))&&ped>=0x10000&&matches!(key,MANDY_KEY|VICKI_KEY)
        && mem::u64(ped as usize+0x20)==Some(lead.other_record.load(Relaxed)as u64)
}
// Only the two independently identified Vicki items are eligible. Unknown
// worn tattoos, even in known categories, are never added to the removal list.
fn known_vicki_categories(worn:&[(u32,u32)])->bool{
    worn.iter().all(|&(id,cat)|VICKI_TATTOOS.iter().position(|x|*x==id).is_none_or(|i|cat==VICKI_TATTOO_SLOTS[i]))
}
#[no_mangle]
extern "C" fn bodymix_clean_observe(key:u64,pairs:*const u32,count:u32)->i32{
    if key!=VICKI_KEY||!clean_allowed(key)||pairs.is_null()||!(16..=512).contains(&count){return 0}
    let worn:Vec<(u32,u32)>=unsafe{std::slice::from_raw_parts(pairs,count as usize*2)}.chunks_exact(2).map(|p|(p[0],p[1])).collect();
    let valid=known_vicki_categories(&worn);
    if !VICKI_WORN_REPORTED.swap(true,Relaxed){
        let audit:Vec<_>=worn.iter().filter(|p|tattoo_slot(p.1)).copied().collect();
        say(format_args!("BodyMix 2.7.8.7 Clean Body: Vicki native worn tattoo slots={audit:08x?}; fixed original IDs={VICKI_TATTOOS:08x?}; categories match={valid}"));
    }
    i32::from(valid)
}
// Externs only talk to our integrated SDK fiber. The C++ side validates
// catalogue support using known native tattoo items, then confirms a subset.
#[no_mangle]
extern "C" fn bodymix_clean_candidates(key:u64,out:*mut u32,cap:u32)->i32{
    if !clean_allowed(key)||out.is_null()||cap as usize>CLEAN_LIMIT{return -1}
    let Some(ids)=raw_clean_candidates(key)else{return -1};if ids.len()>cap as usize{return -1}
    unsafe{std::ptr::copy_nonoverlapping(ids.as_ptr(),out,ids.len())};ids.len() as i32
}
fn subset_ok(expected:&[u32],approved:&[u32])->bool{approved.len()<=expected.len()&&approved.iter().enumerate().all(|(i,id)|expected.contains(id)&&!approved[..i].contains(id))}
#[no_mangle]
extern "C" fn bodymix_clean_confirm(key:u64,approved:*const u32,count:u32)->i32{
    if !clean_allowed(key)||approved.is_null()||count as usize>CLEAN_LIMIT{return 0}
    let Some(expected)=raw_clean_candidates(key)else{return 0};
    let approved=unsafe{std::slice::from_raw_parts(approved,count as usize)};
    if !subset_ok(expected,approved){return 0}
    let plan=if key==MANDY_KEY{&MANDY_CLEAN}else{&VICKI_CLEAN};
    if let Some(existing)=plan.get(){return i32::from(existing==approved)}
    if plan.set(approved.to_vec()).is_err(){return 0}
    say(format_args!("BodyMix 2.7.8.7 Clean Body: verified model={key:016x} original={approved:08x?}; catalogue entries retained"));1
}
#[derive(Clone,Copy,PartialEq,Eq)]struct CleanScope{session:usize,ped:u64,key:u64}
struct CleanAttempt{scope:CleanScope,since:Instant,next:Instant,done:bool}
static CLEAN_ATTEMPT:Mutex<Option<CleanAttempt>>=Mutex::new(None);
static CLEAN_BASE:Mutex<Option<CleanScope>>=Mutex::new(None);
fn clean_scope(key:u64,ped:u64)->CleanScope{CleanScope{session:TATTOO_SESSION.load(Relaxed),ped,key}}
#[no_mangle]
extern "C" fn bodymix_clean_epoch()->u64{TATTOO_SESSION.load(Relaxed) as u64}
#[no_mangle]
extern "C" fn bodymix_clean_scene_due(key:u64)->i32{
    i32::from(clean_allowed(key)&&scene_wardrobe::native_scene_cleanup(key))
}
#[no_mangle]
extern "C" fn bodymix_clean_ready(key:u64,out:*mut u32,cap:u32)->i32{
    if !clean_allowed(key)||out.is_null()||cap as usize>CLEAN_LIMIT{return -1}
    let Some(ids)=cleaned_ids(key)else{return -1};
    if ids.is_empty(){return 0}
    let scope=clean_scope(key,local_player());
    // For Vicki, live category/model/catalogue evidence suffices for the
    // exact ped removal. BASE is an independent native persistence operation.
    // Mandy retains its BASE-first gate except during a proven native scene,
    // when only the approved exact worn IDs may be removed via the SDK.
    if ids.len()>cap as usize||(key==MANDY_KEY&&!CLEAN_BASE.try_lock().is_ok_and(|b|*b==Some(scope))
        &&!scene_wardrobe::native_scene_cleanup(key)){return -1}
    unsafe{std::ptr::copy_nonoverlapping(ids.as_ptr(),out,ids.len())}; ids.len() as i32
}
// A BASE is allowed to be a partial native wardrobe (rather than a complete
// dressed ped). Whole-body migration and subtracting two known optional
// components have different evidence requirements. This function cannot
// add a piece, replace identity, or remove anything but approved Vicki IDs.
fn vicki_base_proposal(old:&Pieces,ids:&[u32])->Result<Option<Pieces>,&'static str>{
    if !sane(old)||ids.is_empty()||!subset_ok(&VICKI_TATTOOS,ids){return Err("BASE shape or exact ID list unverified")}
    if old.iter().any(|p|ids.contains(&p.0)&&p.1!=0x44e21c90){return Err("original tattoo variant not verified")}
    let mut proposed=old.clone();
    let removed=strip_ids(&mut proposed,ids);
    if removed==0{return Ok(None)}
    if !sane(&proposed){return Err("BASE would be incomplete")}
    Ok(Some(proposed))
}
struct VickiBaseWatch {
    scope:CleanScope,next:Instant,status:Option<&'static str>,
    failure:Option<(u64,u8)>,
}
static VICKI_BASE_WATCH:Mutex<Option<VickiBaseWatch>>=Mutex::new(None);
fn base_fingerprint(parts:&Pieces)->u64{
    use std::hash::{Hash,Hasher};
    let mut sorted=parts.clone();sorted.sort_unstable();
    let mut h=std::collections::hash_map::DefaultHasher::new();
    sorted.hash(&mut h);h.finish()
}
fn vicki_base_status(scope:CleanScope,status:&'static str,details:std::fmt::Arguments){
    if let Ok(mut watch)=VICKI_BASE_WATCH.try_lock(){if let Some(w)=watch.as_mut(){
        if w.scope==scope && w.status!=Some(status){
            w.status=Some(status);
            say(format_args!("BodyMix 2.7.8.7 Clean Body: Vicki native BASE {status}; {details}"));
        }
    }}
}
fn vicki_base_tick(ped:u64,ids:&[u32]){
    let key=VICKI_KEY;let scope=clean_scope(key,ped);let now=Instant::now();
    {let Ok(mut watch)=VICKI_BASE_WATCH.try_lock()else{return};
        match watch.as_mut(){
            Some(w) if w.scope==scope=>{if now<w.next{return}w.next=now+Duration::from_secs(2);},
            _=>{*watch=Some(VickiBaseWatch{scope,next:now+Duration::from_secs(2),status:None,failure:None});return}
        }
    }
    let id=crate::registry::LUCIA_ID;let name=crate::profile::BASE_NAME;
    let Some((names,slots))=crate::registry::slots(id)else{return};
    // Preserve the existing guard for temporary shop/preview registry selections.
    if names.iter().any(|&n|n!=0&&crate::registry::name_flag(n)!=0){return}
    let Some(old)=slots.into_iter().find(|s|s.name==name).and_then(|s|s.pieces)else{return};
    if !clean_allowed(key)||local_player()!=ped||clean_scope(key,ped)!=scope{return}
    let proposed=match vicki_base_proposal(&old,ids){
        Ok(None)=>{
            // This intentionally does not claim that the BASE body's identity
            // is verified. All confirmed tattoo keys are simply absent.
            vicki_base_status(scope,"originals absent",format_args!("removed=0 kept={} (read only, no identity rewrite)",old.len()));
            if let Ok(mut watch)=VICKI_BASE_WATCH.try_lock(){if let Some(w)=watch.as_mut(){if w.scope==scope{w.failure=None;}}}
            return
        },
        Ok(Some(p))=>p,
        Err(e)=>{vicki_base_status(scope,"unchanged",format_args!("{e}; current visual removal independent"));return}
    };
    let fingerprint=base_fingerprint(&old);
    {let Ok(mut watch)=VICKI_BASE_WATCH.try_lock()else{return};
        let Some(w)=watch.as_mut().filter(|w|w.scope==scope)else{return};
        // Do not keep calling STORE for the same rejected content. A fresh
        // native selection/player/session may retry; no cosmetic snapshots.
        let tries=w.failure.filter(|f|f.0==fingerprint).map_or(0,|f|f.1);
        if tries>=3{return}w.failure=Some((fingerprint,tries+1));
    }
    if !clean_allowed(key)||local_player()!=ped||clean_scope(key,ped)!=scope{return}
    match crate::registry::store_exact_if(id,name,&old,&proposed){
        Ok(())=>{
            if let Ok(mut watch)=VICKI_BASE_WATCH.try_lock(){if let Some(w)=watch.as_mut(){if w.scope==scope{w.failure=None;w.status=Some("originals absent");}}}
            say(format_args!("BodyMix 2.7.8.7 Clean Body: Vicki native BASE exact STORE readback removed={} kept={} (only original tattoo IDs, no identity rewrite)",old.len()-proposed.len(),proposed.len()));
        },
        Err(e)=>{vicki_base_status(scope,"exact STORE unconfirmed",format_args!("{e}; visual removal independent; at most 3 attempts for this BASE"));}
    }
}
// Mandy's confirmed BASE-first path remains unchanged. Vicki uses the
// narrower exact-subtraction policy above, not a whole body migration.
fn clean_base_tick(key:u64,ped:u64){
    let Some(ids)=cleaned_ids(key).filter(|ids|!ids.is_empty())else{return};
    if key==VICKI_KEY{vicki_base_tick(ped,ids);return}
    let scope=clean_scope(key,ped);let now=Instant::now();
    {let Ok(mut a)=CLEAN_ATTEMPT.try_lock()else{return};
        match a.as_mut(){Some(a) if a.scope==scope=>{
            if a.done||now<a.next||now.duration_since(a.since)<Duration::from_secs(5){return}
            a.next=now+Duration::from_secs(1);
        },_=>{*a=Some(CleanAttempt{scope,since:now,next:now,done:false});return}}
    }
    let id=crate::registry::LUCIA_ID;let name=crate::profile::BASE_NAME;
    let Some((names,slots))=crate::registry::slots(id)else{return};
    if names.iter().any(|&n|n!=0&&crate::registry::name_flag(n)!=0){return}
    let Some(old)=slots.into_iter().find(|s|s.name==name).and_then(|s|s.pieces)else{return};
    if !valid(key,&old){return}
    let mut proposed=old.clone();let removed=strip_ids(&mut proposed,ids);
    if !valid(key,&proposed)||!clean_allowed(key)||local_player()!=ped||clean_scope(key,ped)!=scope{return}
    if let Ok(mut a)=CLEAN_ATTEMPT.try_lock(){if let Some(a)=a.as_mut(){if a.scope!=scope{return}a.done=true;}else{return}}else{return}
    let result=if removed==0{Ok(())}else{crate::registry::store_exact_if(id,name,&old,&proposed)};
    match result{
        Ok(())=>{if let Ok(mut b)=CLEAN_BASE.lock(){*b=Some(scope)}
            say(format_args!("BodyMix 2.7.8.7 Clean Body: native BASE verified model={key:016x} removed={removed} kept={} (native STORE only, no inventory change)",proposed.len()));},
        Err(e)=>say(format_args!("BodyMix 2.7.8.7 Clean Body: native BASE unchanged/unconfirmed model={key:016x}: {e}")),
    }
}
fn tattoo_mask(p:&Pieces)->usize{
    MANDY_TATTOOS.iter().enumerate().fold(0,|m,(i,id)|if p.iter().any(|x|x.0==*id){m}else{m|(1<<i)})
}
// ReLove 1.5.1 (Chaneklaus, GPL-3.0-or-later) detects omissions in a rebuilt,
// directly dressed Mandy outfit, then salts the prepared look cache. BodyMix
// separates that observation from the save's confirmed BASE: a salon can dress
// the real player temporarily. No selection or tattoo flag is written to the save.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct TattooScope {session:usize,ped:u64,preset:usize}
#[derive(Clone,Copy,Debug)]
struct DirectTattoo {scope:TattooScope,mask:usize,seen:Instant}
const DIRECT_QUIET:Duration=Duration::from_secs(30);
#[derive(Default)]
struct TattooTracker {direct:Option<DirectTattoo>}
impl TattooTracker {
    fn observe(&mut self,scope:TattooScope,mask:usize,base:usize,now:Instant)->bool{
        let before=self.effective(scope,base,now);
        if mask==base {self.direct=None;} else {self.direct=Some(DirectTattoo{scope,mask,seen:now});}
        before!=mask
    }
    fn effective(&self,scope:TattooScope,base:usize,now:Instant)->usize{
        self.direct.filter(|d|d.scope==scope&&now.saturating_duration_since(d.seen)<DIRECT_QUIET).map_or(base,|d|d.mask)
    }
    // Confirmation or cancellation is observed, never manufactured. A native
    // BASE update to a different mask also wins over an older preview.
    fn confirm(&mut self,scope:TattooScope,before:usize,base:usize,now:Instant)->bool{
        let Some(d)=self.direct else{return false};
        if d.scope!=scope||d.mask==base||(before!=TATTOOS_UNKNOWN&&before!=base)||now.saturating_duration_since(d.seen)>=DIRECT_QUIET{
            self.direct=None;return true
        }
        false
    }
}
static SAVED_TATTOOS:AtomicUsize=AtomicUsize::new(TATTOOS_UNKNOWN);
static TATTOO_SESSION:AtomicUsize=AtomicUsize::new(1);
static TRACKER:Mutex<TattooTracker>=Mutex::new(TattooTracker{direct:None});
static LAST_TATTOO_READ:Mutex<Option<Instant>>=Mutex::new(None);
fn scope(ped:u64)->TattooScope{TattooScope{session:TATTOO_SESSION.load(Relaxed),ped,preset:settings::look(0)}}
fn direct_allowed(kind:u8,ped:u64,player:u64,copy:bool,renew:bool,selected:bool,verified:bool)->bool{
    kind==3&&ped>=0x10000&&ped==player&&!copy&&!renew&&selected&&verified
}
pub(super) fn saved_tattoo_mask(key:u64)->usize{
    if key==MANDY_KEY && active(&LEADS[0]){SAVED_TATTOOS.load(std::sync::atomic::Ordering::Acquire)}else{TATTOOS_UNKNOWN}
}
// A transient request is eligible only for an outfit being applied to the actual
// local player. Scene preloads, copies and build workers use the confirmed mask.
pub(super) fn tattoo_mask_for(key:u64,player:Option<u64>)->usize{
    let base=saved_tattoo_mask(key);
    let Some(ped)=player.filter(|&p|p>=0x10000&&p==local_player())else{return base};
    if key!=MANDY_KEY||selected_body()!=key{return base}
    TRACKER.try_lock().map_or(base,|t|t.effective(scope(ped),base,Instant::now()))
}
pub(super) fn observe_direct(lead:&Lead,appearance:u64,ped:u64,caller:u64,kind:u8,p:&Pieces){
    if kind!=3||ped<0x10000||ped!=local_player()||!active(lead)||lead.other.load(Relaxed)!=MANDY_KEY{return}
    let selected=selected_body()==MANDY_KEY&&mem::u64(ped as usize+0x20)==Some(lead.other_record.load(Relaxed)as u64);
    // A kind-1 addition, build-followup or a mod renewal is not evidence that
    // any original tattoo was removed. Neither is an incomplete identity.
    let copy=caller.wrapping_sub(BASE.load(Relaxed)as u64)==BUILD_DRESS_CALLER;
    let renew=IN_TICK.load(Relaxed)||scene_wardrobe::managed_descriptor(appearance);
    if !direct_allowed(kind,ped,local_player(),copy,renew,selected,valid(MANDY_KEY,p)){return}
    let t=scope(ped); let mask=tattoo_mask(p);
    let Ok(mut tracker)=TRACKER.try_lock()else{return};
    if t!=scope(ped)||local_player()!=ped||selected_body()!=MANDY_KEY{return}
    let base=saved_tattoo_mask(MANDY_KEY);
    let changed=tracker.observe(t,mask,base,Instant::now());
    drop(tracker);
    static FIRST_DIRECT:AtomicUsize=AtomicUsize::new(0);
    if changed||FIRST_DIRECT.fetch_add(1,Relaxed)<8 {say(format_args!("BodyMix 2.7.8.7 Tattoo Direct: mask={mask:02b} BASE={base:03b} ped={ped:x}; changed={changed} (request only, no save write)"));}
}
pub(super) fn reconcile_tattoos(p:&mut Pieces,key:u64,mask:usize){
    if key!=MANDY_KEY||mask>=TATTOOS_UNKNOWN{return}
    for (i,&id) in MANDY_TATTOOS.iter().enumerate(){
        if mask&(1<<i)!=0{p.retain(|x|x.0!=id);}
        else if !p.iter().any(|x|x.0==id){p.push((id,0x44e21c90));}
    }
}
fn same_id_presence(ids:&[u32],expected:&Pieces,actual:&Pieces)->bool{
    ids.iter().all(|id|expected.iter().any(|p|p.0==*id)==actual.iter().any(|p|p.0==*id))
}
pub(super) fn same_original_tattoos(key:u64,expected:&Pieces,actual:&Pieces)->bool{
    match key{
        MANDY_KEY=>tattoo_mask(expected)==tattoo_mask(actual),
        // The composer must not silently re-add either fixed Vicki original.
        VICKI_KEY=>same_id_presence(&VICKI_TATTOOS,expected,actual),
        _=>true,
    }
}
fn exact_core(key:u64)->Pieces{
    if key==MANDY_KEY {MANDY_COMMON.iter().map(|&id|(id,0x44e21c90)).collect()}
    else {scene_wardrobe::core_for(key)}
}
fn sane(p:&[(u32,u32)])->bool{(16..=128).contains(&p.len())&&p.iter().all(|x|x.0!=0&&x.1!=0)
    &&p.iter().enumerate().all(|(i,x)|!p[..i].contains(x))}
fn valid_parts(key:u64,core:&Pieces,p:&[(u32,u32)],slot:impl Fn(u32)->Option<u32>)->bool{
    if core.len()<16||!sane(p)||lucias_body(p){return false}
    if key==MANDY_KEY&&!p.contains(&(MANDY_HEAD,0x44e21c90)){return false}
    let mut identity=0;
    let mut missing=vec![];
    for c in core {
        if (key==MANDY_KEY&&MANDY_TATTOOS.contains(&c.0))||cleaned_ids(key).is_some_and(|ids|ids.contains(&c.0)){continue}
        if c.0!=MANDY_HEAD&&slot(c.0).is_some_and(style){continue}
        if p.contains(c){identity+=1;}else{missing.push(c.0);}
    }
    missing.sort_unstable();
    identity>=16&&(missing.is_empty()||known_style_gaps(&missing))
}
pub(super) fn valid(key:u64,p:&[(u32,u32)])->bool{
    scene_wardrobe::catalogue_ready()&&valid_parts(key,&exact_core(key),p,scene_wardrobe::slot_of)
}
// Observed Vicki scene request (2026-12-28) omitted the single invariant
// pair 222a479c:9dbbfb97, in addition to the two independently approved
// original tattoos. Its component role is not established. This exception is
// for an exact current *native scripted state* only, never normal wardrobe,
// preview, generic native composition or arbitrary body mutation.
fn scene_identity_parts(key:u64,core:&Pieces,p:&Pieces,slot:impl Fn(u32)->Option<u32>)->bool{
    if valid_parts(key,core,p,&slot){return true}
    const GAP:(u32,u32)=(0x222a479c,0x9dbbfb97);
    if key!=VICKI_KEY||!sane(p)||!core.contains(&GAP)||p.iter().any(|x|x.0==GAP.0){return false}
    // Validate as though the one observed omission were present, but never
    // insert it into the actual request or change the original descriptor.
    let mut proof=p.clone();proof.push(GAP);
    valid_parts(key,core,&proof,&slot)
}
pub(super) fn scene_identity(key:u64,p:&Pieces)->bool{
    scene_wardrobe::catalogue_ready()&&scene_identity_parts(key,&exact_core(key),p,scene_wardrobe::slot_of)
}
#[test]
fn native_scene_observed_vicki_gap_is_scoped(){
    let mut core:Pieces=(1..=24).map(|i|(i,1)).collect();
    let gap=(0x222a479c,0x9dbbfb97);core.push(gap);
    let source=core[..24].to_vec();
    let slot=|_|None;
    assert!(!valid_parts(VICKI_KEY,&core,&source,slot));
    assert!(scene_identity_parts(VICKI_KEY,&core,&source,slot));
    assert!(!scene_identity_parts(MANDY_KEY,&core,&source,slot));
    let mut missing=source.clone();missing.remove(0);
    assert!(!scene_identity_parts(VICKI_KEY,&core,&missing,slot));
    let mut wrong=source.clone();wrong.push((gap.0,1));
    assert!(!scene_identity_parts(VICKI_KEY,&core,&wrong,slot));
}
// Reuse the original requested item/variant keys. Unknown slots never cross models.
fn adapt(base:&Pieces,source:&Pieces,core:&Pieces,slot:impl Fn(u32)->Option<u32>,full:bool)->Option<(Pieces,Pieces)>{
    if !sane(base)||!sane(source)||core.len()<16{return None}
    let selected:Pieces=source.iter().filter(|c|!LUCIA_BODY.contains(&c.0)&&(wardrobe_slots::catalogue_shoe(c.0)||slot(c.0).is_some_and(|s|style(s)||scene_wardrobe::garment(s)||tattoo_slot(s)))).copied().collect();
    if full&&compat_look::clothing_mask(&selected,&slot)!=3{return None}
    let mut out:Pieces=base.iter().filter(|c|!LUCIA_BODY.contains(&c.0)&&if wardrobe_slots::catalogue_shoe(c.0){core.iter().any(|p|p.0==c.0)||!selected.iter().any(|p|wardrobe_slots::conflicts(c.0,p.0,&slot))}else{match slot(c.0){
        Some(s) if style(s)=>!selected.iter().any(|p|slot(p.0)==Some(s)),
        // Tattoos may be layered: another tattoo in the same slot is not proof
        // of deletion. Only replace the variant of the same selected component.
        Some(s) if tattoo_slot(s)=>!selected.iter().any(|p|p.0==c.0),
        Some(s) if scene_wardrobe::garment(s)=> core.iter().any(|p|p.0==c.0)||(!full&&!selected.iter().any(|p|slot(p.0)==Some(s))),
        _=>true,
    }}).copied().collect();
    for &c in &selected{if !out.contains(&c){out.push(c)}}
    if !sane(&out)||!selected.iter().all(|c|out.contains(c)){return None}
    Some((out,selected))
}
pub(super) fn adapt_full(base:&Pieces,source:&Pieces,core:&Pieces,slot:impl Fn(u32)->Option<u32>)->Option<(Pieces,Pieces)>{adapt(base,source,core,slot,true)}
pub(super) fn report_pass(lead:&Lead,appearance:u64,ped:u64,p:&Pieces){let key=lead.other.load(Relaxed);log(format_args!("native look accepted model={key:016x} descriptor={appearance:x} ped={ped:x} pairs={}{}",p.len(),if key==MANDY_KEY{format!(" original_tattoos_off={:02b} (request, not commit)",tattoo_mask(p))}else{String::new()}));}
pub(super) fn report_unfit(lead:&Lead,appearance:u64,p:&Pieces){log(format_args!("native look unverified model={:016x} descriptor={appearance:x} pairs={}; existing identity guard",lead.other.load(Relaxed),p.len()));}
// A queue of descriptor copies: no new composer allocation on render/build workers.
static ATTEMPTED:std::sync::Mutex<Vec<(u64,usize,usize,[u8;12])>>=std::sync::Mutex::new(Vec::new());
static PENDING:std::sync::Mutex<Vec<(u64,usize,usize,[u8;12])>>=std::sync::Mutex::new(Vec::new());
pub(super) fn queue(lead:&Lead,ptr:u64){
    let mut raw=[0u8;12];if !mem::bytes(ptr as usize,&mut raw){return}
    let key=lead.other.load(Relaxed);
    let item=(key,settings::look(0),saved_tattoo_mask(key),raw);
    if ATTEMPTED.try_lock().is_ok_and(|a|a.len()<64&&!a.contains(&item)){if let Ok(mut q)=PENDING.try_lock(){if q.len()<8&&!q.contains(&item){q.push(item);}}}
}
static MIGRATION:std::sync::Mutex<Option<(u64,u64,Instant,bool)>>=std::sync::Mutex::new(None);
pub(super) fn reset(){TATTOO_SESSION.fetch_add(1,Relaxed);SAVED_TATTOOS.store(TATTOOS_UNKNOWN,std::sync::atomic::Ordering::Release);if let Ok(mut t)=TRACKER.try_lock(){t.direct=None;}if let Ok(mut t)=LAST_TATTOO_READ.try_lock(){*t=None}if let Ok(mut a)=ATTEMPTED.try_lock(){a.clear()}if let Ok(mut q)=PENDING.try_lock(){q.clear()}if let Ok(mut m)=MIGRATION.try_lock(){*m=None}}
// Native tattoo shop changes are authoritative only after the game's registry
// contains a complete Mandy BASE. Read just that slot on the game thread, at
// most once a second, not a periodic backup and not a save operation.
fn refresh_tattoos(key:u64,ped:u64){
    if key!=MANDY_KEY{return}
    let epoch=TATTOO_SESSION.load(Relaxed);
    let now=Instant::now();
    {let Ok(mut last)=LAST_TATTOO_READ.try_lock()else{return};
        if last.is_some_and(|t|now.duration_since(t)<Duration::from_secs(1)){return}
        *last=Some(now);
    }
    let Some(parts)=crate::registry::read_slot(crate::registry::LUCIA_ID,crate::profile::BASE_NAME)else{return};
    if !valid(key,&parts)||local_player()!=ped||live_target()!=key{return}
    let off=tattoo_mask(&parts);
    let Ok(mut tracker)=TRACKER.try_lock()else{return};
    if epoch!=TATTOO_SESSION.load(Relaxed)||local_player()!=ped||live_target()!=key{return}
    let old=SAVED_TATTOOS.swap(off,std::sync::atomic::Ordering::AcqRel);
    let settled=tracker.confirm(scope(ped),old,off,now);
    drop(tracker);
    if settled {say(format_args!("BodyMix 2.7.8.7 Tattoo Direct: reconciled to native BASE={off:02b} (confirmed/cancelled/expired)"));}
    if old!=off{
        say(format_args!("BodyMix 2.7.8.7 native tattoo BASE readback: a28df068={} bdee046e={} removed={} (native registry, no write)",
            if off&1==0{"present"}else{"absent"},if off&2==0{"present"}else{"absent"},off.count_ones()));
    }
}
static PRESET_PREPARED:Mutex<Option<(usize,usize,usize,bool)>>=Mutex::new(None);
struct VickiPresetRetry {session:usize,preset:usize,next:Instant,tries:u8,done:bool}
static VICKI_PRESET_RETRY:Mutex<Option<VickiPresetRetry>>=Mutex::new(None);
fn prepare_vicki_clean_preset(lead:&Lead){
    if !clean_enabled(VICKI_KEY)||!VICKI_CORE.try_lock().is_ok_and(|c|c.len()>=16){return}
    let session=TATTOO_SESSION.load(Relaxed);let preset=settings::look(0);let now=Instant::now();
    {let Ok(mut retry)=VICKI_PRESET_RETRY.try_lock()else{return};
        if retry.as_ref().is_none_or(|r|r.session!=session||r.preset!=preset){
            *retry=Some(VickiPresetRetry{session,preset,next:now,tries:0,done:false});
        }
        let r=retry.as_mut().unwrap();
        if r.done||r.tries>=3||now<r.next{return}
        r.tries+=1;r.next=now+Duration::from_secs(2);
    }
    // A failed early composition is not a successful preparation. No extra
    // allocation on build workers; the game-thread retry is finite.
    if scene_wardrobe::masked_preset(lead,lead.look.load(Relaxed)as u64,None,true).is_some(){
        if let Ok(mut retry)=VICKI_PRESET_RETRY.try_lock(){if let Some(r)=retry.as_mut(){
            if r.session==session&&r.preset==preset{r.done=true;}
        }}
        say(format_args!("BodyMix 2.7.8.7 Clean Body: Vicki clean preset prepared after streamed identity"));
    }
}
fn prepare_confirmed_preset(lead:&Lead,key:u64){
    if key==VICKI_KEY{prepare_vicki_clean_preset(lead);return}
    let mask=saved_tattoo_mask(key);
    if !clean_enabled(key)&&(key!=MANDY_KEY||mask==0||mask>=TATTOOS_UNKNOWN){return}
    let item=(TATTOO_SESSION.load(Relaxed),settings::look(0),mask,clean_enabled(key));
    {let Ok(mut done)=PRESET_PREPARED.try_lock()else{return};if *done==Some(item){return}*done=Some(item);}
    let _=scene_wardrobe::masked_preset(lead,lead.look.load(Relaxed)as u64,None,true);
}
#[repr(align(16))]struct Desc([u8;16]);
pub(super) fn tick(){
    let lead=&LEADS[0];if !active(lead)||!scene_wardrobe::catalogue_ready(){return}
    let key=lead.other.load(Relaxed);let ped=local_player();
    if live_target()!=key||ped==0||mem::u64(ped as usize+0x20)!=Some(lead.other_record.load(Relaxed)as u64){return}
    clean_base_tick(key,ped);
    refresh_tattoos(key,ped);
    // Keep a confirmed masked fallback ready for a later build worker. Only
    // one attempt per confirmed mask/preset; never consume a slot each frame.
    prepare_confirmed_preset(lead,key);
    // Do not migrate a wardrobe while the game is composing a scripted outfit.
    let pending=PENDING.try_lock().ok().and_then(|mut q|if q.is_empty(){None}else{Some(q.remove(0))});
    if let Some((k,preset,mask,raw))=pending{if k==key&&preset==settings::look(0)&&mask==saved_tattoo_mask(key){if let Ok(mut a)=ATTEMPTED.try_lock(){if a.len()<64{a.push((k,preset,mask,raw));}}let mut d=Desc([0;16]);d.0[..12].copy_from_slice(&raw);let ptr=d.0.as_ptr()as u64;if let Some(parts)=look_pieces(ptr){let _=scene_wardrobe::native_replacement(lead,ptr,&parts,None);}}}
    let now=Instant::now();
    {let Ok(mut m)=MIGRATION.try_lock()else{return};match *m{
        Some((k,p,t,done)) if k==key&&p==ped=>{if done||now.duration_since(t)<Duration::from_secs(4){return}},
        _=>{*m=Some((key,ped,now,false));return}
    }}
    let id=crate::registry::LUCIA_ID;let name=crate::profile::BASE_NAME;
    let Some((names,slots))=crate::registry::slots(id)else{return};
    if names.iter().any(|&n|n!=0&&crate::registry::name_flag(n)!=0){return}
    let Some(old)=slots.into_iter().find(|s|s.name==name).and_then(|s|s.pieces)else{return};
    let Some(base)=lead.wearing_pieces.try_lock().ok().map(|p|p.clone())else{return};
    let core=exact_core(key);
    // Do not consume the migration before the target identity is known.
    if core.len()<16||!sane(&base){return}
    if let Ok(mut m)=MIGRATION.try_lock(){*m=Some((key,ped,now,true))}else{return}
    // Do not rewrite saved names, outfits, or a BASE already matching this model.
    if valid_parts(key,&core,&old,scene_wardrobe::slot_of){log(format_args!("native registry BASE already compatible; saved names untouched"));return}
    let source_key=if key==MANDY_KEY{VICKI_KEY}else{MANDY_KEY};
    let source_known=valid(source_key,&old);
    if (!lucias_body(&old)&&!source_known)||!sane(&old){log(format_args!("native registry BASE unverified; no registry write"));return}
    let mut source=old.clone();
    if source_known {strip_originals(&mut source,source_key);}
    let split=crate::profile::split(&base,crate::registry::body_flag);
    if !split.usable(){return}
    let Some((mut proposed,_))=adapt(&split.body,&source,&core,scene_wardrobe::slot_of,false)else{return};
    if source_known{log(format_args!("native registry BASE cross-model migration {source_key:016x} -> {key:016x}"));}
    strip_originals(&mut proposed,key);
    if !valid_parts(key,&core,&proposed,scene_wardrobe::slot_of){log(format_args!("native registry identity proposal incomplete; no registry write"));return}
    if live_target()!=key||local_player()!=ped{return}
    match crate::registry::store_exact_if(id,name,&old,&proposed){
        Ok(())=>{crate::registry::tell_base(id);log(format_args!("native registry BASE identity updated and read back; kept current names and saved outfit slots"));},
        Err(e)=>log(format_args!("native registry BASE not migrated: {e}")),
    }
}
#[cfg(test)]mod tests{
    use super::*;
    fn slot(id:u32)->Option<u32>{match id{100|101=>Some(0x3f50f104),102|103=>Some(0x917311a8),104|105=>Some(0x864b03ae),106=>Some(0xb7f3eca1),107=>Some(0xd49a5421),_=>None}}
    #[test]fn clean_body_preserves_purchased_tattoo_and_every_other_piece(){
        let mut parts=vec![(0xa28df068,1),(0xbdee046e,1),(500,2),(501,3),(900,4)];
        assert_eq!(strip_ids(&mut parts,&MANDY_TATTOOS),2);
        assert_eq!(parts,vec![(500,2),(501,3),(900,4)]);
        assert_eq!(strip_ids(&mut parts,&MANDY_TATTOOS),0);
    }
    #[test]fn clean_vicki_uses_only_two_verified_original_items(){
        let t=raw_clean_candidates(VICKI_KEY).unwrap();
        assert_eq!(t,&[0x56c8472f,0x9349b1d7]);
        assert!(known_vicki_categories(&[(t[0],VICKI_TATTOO_SLOTS[0]),(t[1],VICKI_TATTOO_SLOTS[1]),(50,VICKI_TATTOO_SLOTS[0])]));
        assert!(!known_vicki_categories(&[(t[0],VICKI_TATTOO_SLOTS[1])]));
        assert!(subset_ok(t,&[t[0]]));assert!(!subset_ok(t,&[50]));
        let mut current=vec![(t[0],1),(t[1],1),(50,1),(51,2)];
        assert_eq!(strip_ids(&mut current,t),2);assert_eq!(current,vec![(50,1),(51,2)]);
        assert_eq!(strip_ids(&mut current,t),0);
    }
    #[test]fn vicki_base_cleanup_does_not_need_full_dressed_identity(){
        let mut saved:Pieces=(100..=120).map(|id|(id,7)).collect();
        saved.push((LUCIA_BODY[0],0x44e21c90)); // BASE may still contain other identity pieces.
        saved.extend([(VICKI_TATTOOS[0],0x44e21c90),(VICKI_TATTOOS[1],0x44e21c90),(500,2)]);
        let clean=vicki_base_proposal(&saved,&VICKI_TATTOOS).unwrap().unwrap();
        assert_eq!(clean.len(),saved.len()-2);
        assert!(saved.iter().filter(|p|!VICKI_TATTOOS.contains(&p.0)).all(|p|clean.contains(p)));
        assert!(clean.contains(&(500,2)));
        assert_eq!(vicki_base_proposal(&clean,&VICKI_TATTOOS),Ok(None));
        let mut changed=saved.clone();changed.push((501,3));
        let revised=vicki_base_proposal(&changed,&VICKI_TATTOOS).unwrap().unwrap();
        assert!(revised.contains(&(501,3)));
        assert!(vicki_base_proposal(&saved,&[500]).is_err());
        let last=saved.iter().position(|p|p.0==VICKI_TATTOOS[0]).unwrap();
        saved[last].1=123;
        assert!(vicki_base_proposal(&saved,&VICKI_TATTOOS).is_err());
        assert!(vicki_base_proposal(&vec![(VICKI_TATTOOS[0],0x44e21c90)],&VICKI_TATTOOS).is_err());
    }
    #[test]fn vicki_clean_composer_readback_refuses_reintroduced_originals(){
        let expected=vec![(500,2),(501,3)];
        let mut actual=expected.clone();
        assert!(same_original_tattoos(VICKI_KEY,&expected,&actual));
        actual.push((VICKI_TATTOOS[0],0x44e21c90));
        assert!(!same_original_tattoos(VICKI_KEY,&expected,&actual));
        actual.pop();actual.push((VICKI_TATTOOS[1],0x44e21c90));
        assert!(!same_original_tattoos(VICKI_KEY,&expected,&actual));
    }
    #[test]fn direct_hook_rejects_copy_preview_incremental_renewal_and_unverified_body(){
        let ped=0x12345000;
        assert!(direct_allowed(3,ped,ped,false,false,true,true));
        assert!(!direct_allowed(3,ped,ped+0x100,false,false,true,true));
        assert!(!direct_allowed(3,0,0,false,false,true,true));
        assert!(!direct_allowed(3,ped,ped,true,false,true,true));
        assert!(!direct_allowed(3,ped,ped,false,true,true,true));
        assert!(!direct_allowed(3,ped,ped,false,false,false,true));
        assert!(!direct_allowed(3,ped,ped,false,false,true,false));
        assert!(!direct_allowed(1,ped,ped,false,false,true,true));
        assert!(!direct_allowed(4,ped,ped,false,false,true,true));
    }
    #[test]fn realtime_mandy_tattoo_masks_are_independent_and_preview_can_cancel(){
        let who=TattooScope{session:1,ped:0x10000,preset:3};let now=Instant::now();
        let mut tracker=TattooTracker::default();let base=0;
        for mask in [1,3,2,0]{
            assert!(tracker.observe(who,mask,base,now));
            assert_eq!(tracker.effective(who,base,now),mask);
            assert_eq!(tracker.effective(TattooScope{ped:0x20000,..who},base,now),base);
        }
        assert!(tracker.direct.is_none());
    }
    #[test]fn direct_tattoo_only_base_readback_commits_the_saved_state(){
        let who=TattooScope{session:1,ped:0x10000,preset:3};let now=Instant::now();
        let mut tracker=TattooTracker::default();
        assert!(tracker.observe(who,1,0,now));
        assert!(!tracker.confirm(who,0,0,now+Duration::from_secs(1)));
        assert_eq!(tracker.effective(who,0,now+Duration::from_secs(1)),1);
        assert!(tracker.confirm(who,0,1,now+Duration::from_secs(2)));
        assert!(tracker.direct.is_none());assert_eq!(tracker.effective(who,1,now),1);
        assert!(tracker.observe(who,3,1,now));
        assert!(tracker.confirm(who,1,2,now+Duration::from_secs(1)));
        assert_eq!(tracker.effective(who,2,now),2);
    }
    #[test]fn stale_direct_tattoo_is_scoped_and_expires_without_native_confirmation(){
        let who=TattooScope{session:1,ped:0x10000,preset:3};let now=Instant::now();
        let mut tracker=TattooTracker::default();tracker.observe(who,3,0,now);
        for other in [TattooScope{session:2,..who},TattooScope{preset:4,..who},TattooScope{ped:0x30000,..who}]{
            assert_eq!(tracker.effective(other,0,now),0);
        }
        assert_eq!(tracker.effective(who,0,now+DIRECT_QUIET),0);
        assert!(tracker.confirm(who,0,0,now+DIRECT_QUIET));assert!(tracker.direct.is_none());
    }
    #[test]fn live_removal_retains_all_other_preset_components(){
        let mut core=exact_core(MANDY_KEY);core.extend([(100,1),(102,1),(104,1),(500,2)]);
        for mask in 0..4 {
            let mut p=core.clone();reconcile_tattoos(&mut p,MANDY_KEY,mask);
            assert_eq!(tattoo_mask(&p),mask);
            assert!(same_clothes(&p.iter().filter(|x|!MANDY_TATTOOS.contains(&x.0)).copied().collect::<Pieces>(),&core.iter().filter(|x|!MANDY_TATTOOS.contains(&x.0)).copied().collect::<Pieces>()));
        }
    }
    #[test]fn native_composition_keeps_identity_and_native_customizations(){
        let core:Pieces=(1..=20).map(|n|(n,1)).collect();let mut base=core.clone();base.extend([(100,1),(102,1),(104,1)]);
        let mut req:Pieces=(21..=40).map(|n|(n,1)).collect();req.extend([(101,2),(103,3),(105,4),(106,5),(107,6)]);
        let (p,selected)=adapt_full(&base,&req,&core,slot).unwrap();assert!(core.iter().all(|c|p.contains(c)));assert_eq!(selected.len(),5);assert!(selected.iter().all(|c|p.contains(c)));assert!(!p.contains(&(100,1)));assert!(!p.contains(&(104,1)));assert!(!p.contains(&(21,1)));
    }
    #[test]fn native_rejects_incomplete_full_request_and_wrong_identity(){let core:Pieces=(1..=20).map(|n|(n,1)).collect();let mut req=core.clone();req.push((101,1));assert!(adapt_full(&core,&req,&core,slot).is_none());assert!(valid_parts(0,&core,&core,slot));req.remove(0);assert!(!valid_parts(0,&core,&req,slot));}
    #[test]fn mandy_original_tattoos_are_independently_optional(){
        let core=exact_core(MANDY_KEY);
        for mask in 0..4{
            let mut p=core.clone();reconcile_tattoos(&mut p,MANDY_KEY,mask);
            assert_eq!(tattoo_mask(&p),mask);
            assert!(valid_parts(MANDY_KEY,&core,&p,|_|None));
            let mut no_head=p.clone();no_head.retain(|x|x.0!=MANDY_HEAD);
            assert!(!valid_parts(MANDY_KEY,&core,&no_head,|_|None));
            let mut incomplete=p.clone();incomplete.remove(0);
            assert!(!valid_parts(MANDY_KEY,&core,&incomplete,|_|None));
            p.push((LUCIA_BODY[0],1));
            assert!(!valid_parts(MANDY_KEY,&core,&p,|_|None));
        }
        let mut p=core.clone();reconcile_tattoos(&mut p,MANDY_KEY,3);
        assert!(!valid_parts(VICKI_KEY,&core,&p,|_|None));
    }
    #[test]fn tattoo_reconciliation_is_scoped_to_known_native_state(){
        let core=exact_core(MANDY_KEY);
        let mut p=core.clone();
        p.push((0xfeed_beef,1));
        reconcile_tattoos(&mut p,MANDY_KEY,1);
        assert_eq!(tattoo_mask(&p),1);
        assert!(p.contains(&(0xfeed_beef,1)));
        reconcile_tattoos(&mut p,MANDY_KEY,TATTOOS_UNKNOWN);
        reconcile_tattoos(&mut p,VICKI_KEY,3);
        assert_eq!(tattoo_mask(&p),1);
        assert!(!same_original_tattoos(MANDY_KEY,&core,&p));
        reconcile_tattoos(&mut p,MANDY_KEY,0);
        assert!(same_original_tattoos(MANDY_KEY,&core,&p));
    }
    #[test]fn other_tattoo_layers_and_variants_survive_native_adapter(){
        let core=exact_core(MANDY_KEY);
        let mut base=core.clone();base.extend([(100,1),(102,1),(500,1),(501,1)]);
        let mut req:Pieces=(21..=40).map(|n|(n,1)).collect();req.extend([(101,2),(103,3),(500,2),(502,3)]);
        let cat=|id|if matches!(id,500|501|502){Some(0x7fea21f5)}else{slot(id)};
        let (out,selected)=adapt_full(&base,&req,&core,cat).unwrap();
        assert!(selected.contains(&(500,2))&&selected.contains(&(502,3)));
        assert!(out.contains(&(501,1))&&!out.contains(&(500,1)));
        assert!(valid_parts(MANDY_KEY,&core,&out,cat));
        assert!(TATTOOS.windows(2).all(|w|w[0]<w[1]));
    }
    #[test]fn native_accepts_known_style_replacement_without_losing_identity(){let mut core:Pieces=(1..=20).map(|n|(n,1)).collect();core.push((104,1));let mut p=core.clone();p.pop();p.push((105,3));assert!(valid_parts(0,&core,&p,slot));p.push((LUCIA_BODY[0],1));assert!(!valid_parts(0,&core,&p,slot));}
}
