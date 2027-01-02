//! Scoped scene outfit adaptation for BodyMix. Based on the scene request/collection
//! approach in Mandy's ReLove by Chaneklaus (GPL-3.0-or-later), itself based on
//! Mandy Love by Cosatal and Protagonist Swap by Sweet-Victory.
//! No assets are included; only game-resident look descriptors are used.
use super::*;
use std::time::{Duration,Instant};

const LOOK_SITES:[usize;2]=[0x04c38ce4,0x04c3916d];
const PARTS_SITES:[usize;2]=[0x04c38c1f,0x04c38d38];
const LOOK_OF:usize=0x0075e940;
const PARTS_OF:usize=0x027a56a0;
const READY:usize=0x04c38590;
const READY_BYTES:[u8;5]=[0x41,0x57,0x41,0x56,0x56];
const ENTITY:usize=0x04eae890;
const HOLD:usize=0x007a0e80;
const LOADED:usize=0x019e4dd0;
const MAX_CACHE:usize=12;

// Clothing categories from ReLove src/slots.rs, credit Chaneklaus / Z-ROX / KLVS.
const CLOTHES: [u32; 98] = [
    0x0070_9f57, 0x0129_0b85, 0x05cb_9f45, 0x05e4_7ca6, 0x1058_a252, 0x119f_1244, 0x192e_2c0b, 0x1a5c_8a82,
    0x1b2a_e76c, 0x1b3e_549c, 0x1d4c_528a, 0x1ee1_efb2, 0x1f46_faee, 0x1fa3_2872, 0x2385_8dce, 0x2558_4db6,
    0x284f_1925, 0x2a22_b906, 0x3459_6ce1, 0x3f50_f104, 0x4217_f5c3, 0x4741_de6a, 0x485e_e834, 0x4940_0ca6,
    0x4e34_7dc1, 0x4f8b_73eb, 0x5ba5_864b, 0x5d78_8b10, 0x5fc2_9285, 0x6283_5de4, 0x647d_89bd, 0x690f_fee0,
    0x6bc9_3976, 0x6bf6_6a42, 0x70d4_be6a, 0x70dd_e480, 0x7505_ef42, 0x768b_c00a, 0x768f_20fb, 0x76f0_e272,
    0x777e_c6ef, 0x7939_aa29, 0x7a4c_dfc3, 0x7b42_0f92, 0x7fe8_4e9e, 0x8024_7d56, 0x889e_f311, 0x8ac8_0303,
    0x8d15_0d40, 0x8e88_bcde, 0x9043_c230, 0x9173_11a8, 0x93d8_d754, 0x96b7_9275, 0x9925_c067, 0xa0d2_7180,
    0xa0e3_ab7f, 0xa292_6f9b, 0xa478_703e, 0xa618_c5c9, 0xa6d1_34c6, 0xa902_11c3, 0xa90a_e93c, 0xa997_270c,
    0xaa76_2282, 0xac64_1c9a, 0xac82_ad6b, 0xb26e_035d, 0xb448_9362, 0xb6db_b95b, 0xb712_aa9f, 0xb717_4333,
    0xb82d_0dba, 0xb8f8_d0ae, 0xbcc9_a791, 0xbcfe_ad6c, 0xbf71_8b3a, 0xc295_9683, 0xc4a5_0ff5, 0xc612_ee21,
    0xcb93_90d3, 0xcc22_98f7, 0xcec8_ada4, 0xd49a_5421, 0xd7c6_badd, 0xd915_aece, 0xe067_789f, 0xe06d_30ce,
    0xe193_801e, 0xe42f_a6f7, 0xe883_28f4, 0xeabe_0032, 0xf2a8_5059, 0xf408_b0aa, 0xf8bb_65be, 0xf964_bfb7,
    0xf9ad_1a06, 0xf9ca_e184,
];
pub(super) fn garment(slot:u32)->bool{
    CLOTHES.binary_search(&slot).is_ok()
    || matches!(slot,0x0818A780|0x1D36A415|0x2530336D|0x2CAA4535|0x332E92D8|
    0x49C12CE0|0x52B16A2E|0x53D302D9|0x58FED40C|0x69BE105F|0x7C3C43E7|
    0x9DEBFCC2|0xAD664D61|0xAED56539|0xC18815D6|0xC4F25EB5|0xC9A23663|
    0xCDC8E407|0xD0C4E8D3|0xDAB87ACE|0xECE2D351|0xF5D208E9|0xF6DA9DB6|
    0x98647411|0x596DBAB8|0x12E116B2|0xDBF778A1|0xF6D4976D|0xFC364CF7)
}
fn covering(slot:u32)->bool {
    matches!(slot,0x1B3E549C|0xD0C4E8D3|0xC4F25EB5|0xB7174333|0x2530336D|0x1D36A415|
        0x3F50F104|0xCDC8E407|0xC18815D6|0x690FFEE0|0x2CAA4535|0x332E92D8|
        0x70D4BE6A|0x0818A780|0x7C3C43E7|0xB82D0DBA|0xAD664D61|0x53D302D9|
        0xE06D30CE|0xECE2D351|0x9DEBFCC2|0x485EE834|0x52B16A2E|0x995B4F19|
        0xAC641C9A|0x69BE105F|0x58FED40C|0x1D4C528A|0xC9A23663|0xAED56539|
        0x917311A8|0x49C12CE0|0xF5D208E9|0xA0E3AB7F|0xDAB87ACE|0xFC364CF7|
        0xE067789F|0xF6DA9DB6|0x98647411|0x596DBAB8|0xF6D4976D|0x1FA32872|0x12E116B2|0xDBF778A1)
}
fn item_record(id:u32)->Option<usize>{
    if !catalogue_ready()||id==0{return None}
    let f:unsafe extern "C" fn(u8,u32)->usize=unsafe{std::mem::transmute(at(0x65fb0))};
    let p=unsafe{f(0,id)};
    (p>=0x10000).then_some(p)
}
pub(super) fn parent_of(id:u32)->Option<u32>{mem::u32(item_record(id)?+4)}
pub(super) fn garment_piece(id:u32,slot:impl Fn(u32)->Option<u32>)->bool{
    wardrobe_slots::catalogue_shoe(id)||slot(id).is_some_and(garment)
}
pub(super) fn slot_of(id:u32)->Option<u32>{
    let mut item=id;
    for _ in 0..5{
        if item==0{return None}
        let p=item_record(item)?;
        let slot=mem::u32(p+0x18)?;
        if slot!=0{return Some(slot)}
        let next=mem::u32(p+4)?;
        if next==item{return None}
        item=next;
    }
    None
}
pub(super) fn core_for(key:u64)->Pieces{
    if key==MANDY_KEY {MANDY_COMMON.iter().map(|&c|(c,0)).collect()}
    else if key==VICKI_KEY {VICKI_CORE.lock().map(|c|c.clone()).unwrap_or_default()}
    else {vec![]}
}
// Preserve only the target's identity and style; use only confirmed clothing
// from the requested scene. Unknown source pieces are never guessed to be clothing.
fn adapt(base:&Pieces,requested:&Pieces,core:&Pieces,slot:impl Fn(u32)->Option<u32>)->Option<(Pieces,Pieces)>{
    if !(16..=128).contains(&base.len())||requested.is_empty()||requested.len()>128||core.is_empty(){return None}
    let clothes:Pieces=requested.iter().filter(|p|!LUCIA_BODY.contains(&p.0)&&garment_piece(p.0,&slot)).copied().collect();
    if !clothes.iter().any(|p|slot(p.0).is_some_and(covering)){return None}
    let requested_mask=compat_look::clothing_mask(&clothes,&slot);
    let mut merged:Pieces=base.iter().filter(|p|{
        if LUCIA_BODY.contains(&p.0){return false}
        if core.iter().any(|c|c.0==p.0)||!garment_piece(p.0,&slot){return true}
        let conflict=clothes.iter().any(|c|wardrobe_slots::conflicts(p.0,c.0,&slot));
        if wardrobe_slots::catalogue_shoe(p.0){return !conflict}
        requested_mask!=3&&!conflict&&compat_look::clothing_mask(&vec![**p],&slot)&requested_mask==0
    }).copied().collect();
    for &piece in &clothes{
        if merged.iter().any(|p|p.0==piece.0){
            if !merged.contains(&piece){return None}
        }else{merged.push(piece);}
    }
    if !(16..=128).contains(&merged.len())||merged.iter().any(|p|p.0==0||p.1==0){return None}
    if requested_mask==0 || compat_look::clothing_mask(base,&slot)&!compat_look::clothing_mask(&merged,&slot)!=0{return None}
    Some((merged,clothes))
}
static ENABLED:AtomicBool=AtomicBool::new(false);
static SESSION:AtomicUsize=AtomicUsize::new(1);
static LINES:AtomicUsize=AtomicUsize::new(0);
fn log(msg:std::fmt::Arguments){
    if LINES.fetch_add(1,Relaxed)<400{say(format_args!("BodyMix 2.7.6 scene: {msg}"));}
}
pub(super) fn catalogue_ready()->bool{ENABLED.load(Relaxed)}
fn active(lead:&Lead)->bool{
    ENABLED.load(Relaxed)&&lead.index==0&&lead.live_wardrobe()&&lead.body_theirs()
        &&matches!(lead.other.load(Relaxed),MANDY_KEY|VICKI_KEY)
}
#[derive(Clone,Copy,PartialEq,Eq)]
struct Identity{session:usize,key:u64,preset:usize,raw:[u8;12],tattoo_mask:usize,masked_preset:bool,clean:bool,scene:u64,repair:u64}
fn identity(lead:&Lead,appearance:u64,player:Option<u64>,masked_preset:bool)->Option<Identity>{
    if !active(lead)||appearance<0x10000{return None}
    let mut raw=[0;12];
    if !mem::bytes(appearance as usize,&mut raw)||!matches!(raw[8]&15,3|4)
        ||raw[..4]==[0;4]||raw[4..8]==[0;4]{return None}
    let key=lead.other.load(Relaxed);
    Some(Identity{session:SESSION.load(Relaxed),key,preset:settings::look(0),raw,tattoo_mask:native_wardrobe::tattoo_mask_for(key,player),masked_preset,clean:native_wardrobe::clean_enabled(key),scene:0,repair:0})
}
fn tag(id:Identity)->u32{
    u32::from_le_bytes(id.raw[4..8].try_into().unwrap())^0x5a5a0016^((id.tattoo_mask as u32)<<24)^(if id.masked_preset{0x00100000}else{0})^(if id.clean{0x00200000}else{0})^((id.scene as u32).wrapping_mul(0x9e3779b9))^(id.repair as u32).rotate_left(11)
}
fn hash_id(id:Identity)->u32{u32::from_le_bytes(id.raw[..4].try_into().unwrap())}
type Request=(usize,u64,u32,Instant);
static REQUESTS:Mutex<Vec<Request>>=Mutex::new(Vec::new());
static QUEUE:Mutex<Vec<(usize,u64,u32,Instant,u64,usize)>>=Mutex::new(Vec::new());
static CLAIMS:Mutex<Vec<(Identity,Instant)>>=Mutex::new(Vec::new());
static LIVE:Mutex<Option<(usize,u64,usize,Pieces)>>=Mutex::new(None);
struct Made{id:Identity,aliases:Vec<Identity>,parts:Pieces,ptr:usize,_state:u32,native:bool}
static CACHE:Mutex<Vec<Made>>=Mutex::new(Vec::new());

// Native sources of authority: the game's primary current SCRIPTED registry
// slot, or a completed scene collection explicitly associated with the actual
// player by the existing ready hook. Never infer intention from missing clothes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct SceneScope{session:usize,key:u64,preset:usize,ped:u64}
#[derive(Clone)]
struct NamedScene{scope:SceneScope,serial:u64,name:u32,pairs:Pieces,seen:Instant}
#[derive(Clone)]
struct ReadyScene{scope:SceneScope,serial:u64,raw:[u8;12],pairs:Pieces,seen:Instant}
static NAMED:Mutex<Option<NamedScene>>=Mutex::new(None);
static NAME_CHECK:Mutex<Option<(SceneScope,u32,Instant)>>=Mutex::new(None);
static READY_SCENES:Mutex<Vec<ReadyScene>>=Mutex::new(Vec::new());
static SCENE_SERIAL:AtomicU64=AtomicU64::new(1);
static SPECIAL:Mutex<Option<(SceneScope,Option<u32>,Instant)>>=Mutex::new(None);
static SCENE_REPORTS:AtomicUsize=AtomicUsize::new(0);
const READY_FOR:Duration=Duration::from_secs(20);
const NAMED_FOR:Duration=Duration::from_secs(2);
const SPECIAL_FOR:Duration=Duration::from_secs(60);
fn native_scene_log(args:std::fmt::Arguments){
    if SCENE_REPORTS.fetch_add(1,Relaxed)<180{say(format_args!("BodyMix 2.7.8.10 Native Scene: {args}"));}
}
fn scene_scope(lead:&Lead)->Option<SceneScope>{
    if !cfg!(feature="bodymix")||!native_wardrobe::active(lead)||scripted_activity().is_none(){return None}
    let key=selected_body();let ped=local_player();
    if key==0||ped<0x10000||mem::u64(ped as usize+0x20)!=Some(lead.other_record.load(Relaxed)as u64){return None}
    Some(SceneScope{session:SESSION.load(Relaxed),key,preset:settings::look(0),ped})
}
fn current_name()->Option<u32>{crate::registry::current_primary(crate::registry::LUCIA_ID)}
fn current_named(lead:&Lead)->Option<NamedScene>{
    let scope=scene_scope(lead)?;
    let n=NAMED.try_lock().ok()?.as_ref()?.clone();
    if n.scope!=scope||n.seen.elapsed()>=NAMED_FOR||current_name()!=Some(n.name){return None}
    let live=crate::registry::read_slot(crate::registry::LUCIA_ID,n.name)?;
    (same_clothes(&n.pairs,&live)&&current_name()==Some(n.name)).then_some(n)
}
// The DRESS hook can precede the slower every-frame callback. The names'
// flags were evaluated by the game's own registry on the game thread at
// session start. Re-read only the current slot's memory here, not a game
// routine, and do not authorize a cached/inactive or merely similar outfit.
fn known_scripted(name:u32)->bool{
    if name==0||PRESETS_DUE.load(Relaxed){return false}
    let known=PRESETS.try_lock().is_ok_and(|p|p[0].as_ref().is_some_and(|notes|
        notes.iter().any(|n|n.name==name&&n.flag==1)));
    known&&!PRESETS_DUE.load(Relaxed)
}
fn scene_pairs_sane(p:&Pieces)->bool{
    !p.is_empty()&&p.len()<=128&&p.iter().enumerate().all(|(i,v)|
        v.0!=0&&v.1!=0&&!p[..i].iter().any(|x|x.0==v.0))
}
fn same_native_request(slot:&Pieces,source:&Pieces)->bool{
    scene_pairs_sane(slot)&&scene_pairs_sane(source)&&same_clothes(slot,source)
}
fn early_named(lead:&Lead,scope:SceneScope)->Option<NamedScene>{
    let name=current_name()?;
    if !known_scripted(name){return None}
    let pairs=crate::registry::read_slot(crate::registry::LUCIA_ID,name)?;
    if !scene_pairs_sane(&pairs)||current_name()!=Some(name)||scene_scope(lead)!=Some(scope){return None}
    let live=crate::registry::read_slot(crate::registry::LUCIA_ID,name)?;
    if !same_native_request(&pairs,&live)||current_name()!=Some(name)||scene_scope(lead)!=Some(scope){return None}
    let mut lock=NAMED.try_lock().ok()?;
    let serial=lock.as_ref().filter(|n|n.scope==scope&&n.name==name&&same_native_request(&n.pairs,&pairs))
        .map_or_else(||SCENE_SERIAL.fetch_add(1,Relaxed),|n|n.serial);
    let n=NamedScene{scope,serial,name,pairs,seen:Instant::now()};
    *lock=Some(n.clone());
    Some(n)
}
// This is a native same-model DRESS, not a new appearance composition. Permit
// only the exact current scripted state on the actual controlled protagonist.
// The ordinary identity and preview guards are unchanged. Non-current and
// partial registry slots cannot satisfy the exact-state proof.
pub(super) fn pass_current_native(lead:&Lead,appearance:u64,ped:u64)->bool{
    if !cfg!(feature="bodymix")||appearance<0x10000||managed_descriptor(appearance){return false}
    let Some(scope)=scene_scope(lead).filter(|s|s.ped==ped)else{return false};
    let Some(named)=early_named(lead,scope).filter(|n|n.pairs.len()>=16)else{return false};
    let Some(source)=look_pieces_min(appearance,16)else{return false};
    if !same_native_request(&named.pairs,&source)||!native_wardrobe::scene_identity(scope.key,&source){
        if SCENE_REPORTS.load(Relaxed)<180{
            native_scene_log(format_args!("current-slot request not exact or identity unverified slot={:08x} pairs={}/{}; fallback unchanged",named.name,named.pairs.len(),source.len()));
        }
        return false
    }
    // Recheck the current slot after descriptor extraction, including a
    // readback of its exact pairs. Never substitute a new descriptor here.
    let Some(live)=crate::registry::read_slot(crate::registry::LUCIA_ID,named.name)else{return false};
    if !same_native_request(&source,&live)||current_name()!=Some(named.name)||scene_scope(lead)!=Some(scope){return false}
    let Ok(mut active)=SPECIAL.try_lock()else{return false};
    *active=Some((scope,Some(named.name),Instant::now()+SPECIAL_FOR));
    native_scene_log(format_args!("early exact native DRESS passed slot={:08x} model={:016x} pairs={} clean-check={}; original descriptor unchanged",
        named.name,scope.key,source.len(),native_wardrobe::contains_originals(scope.key,&source)));
    true
}
pub(super) fn native_scene_cleanup(key:u64)->bool{
    selected_body()==key&&special_active()
}

// Only the game's tick calls name_flag. The cached
// result is rechecked against the current primary name/ped in the dress/build
// hooks, so a saved secondary outfit or a stale snapshot cannot authorize it.
pub(super) fn refresh_native_scene(){
    if !cfg!(feature="bodymix"){return}
    let lead=&LEADS[0];
    let Some(scope)=scene_scope(lead)else{if let Ok(mut n)=NAMED.try_lock(){*n=None;}return};
    let Some(name)=current_name()else{return};
    {let Ok(mut checked)=NAME_CHECK.try_lock()else{return};
        if checked.as_ref().is_some_and(|(s,n,t)|*s==scope&&*n==name&&t.elapsed()<Duration::from_millis(250)){return}
        // The engine may preload a scene before switching its primary
        // outfit. Preserve that ticket on entry; invalidate only a changed
        // actor/model/preset or the departure of an already selected scene.
        let changed=checked.as_ref().is_some_and(|(s,n,_)|*s!=scope||(
            *n!=name&&SPECIAL.try_lock().is_ok_and(|a|a.as_ref().is_some_and(|v|v.0==*s&&v.1==Some(*n)))));
        *checked=Some((scope,name,Instant::now()));
        if changed{
            if let Ok(mut q)=READY_SCENES.try_lock(){q.clear();}
        }
    }
    // Confirm the flag and read the exact native state; an unknown/unreadable
    // name is never evidence of a deliberate reduced-coverage outfit.
    let pairs=if crate::registry::name_flag(name)!=0{crate::registry::read_slot(crate::registry::LUCIA_ID,name)}else{None};
    let valid=pairs.filter(|p|p.len()<=128&&p.iter().all(|v|v.0!=0&&v.1!=0)&&current_name()==Some(name));
    let Ok(mut n)=NAMED.try_lock()else{return};
    if let Some(pairs)=valid{
        let serial=if let Some(old)=n.as_ref().filter(|v|v.scope==scope&&v.name==name&&same_clothes(&v.pairs,&pairs)){old.serial}else{
            let serial=SCENE_SERIAL.fetch_add(1,Relaxed);
            native_scene_log(format_args!("native scripted current slot={name:08x} model={:016x} pairs={}",scope.key,pairs.len()));
            serial
        };
        *n=Some(NamedScene{scope,serial,name,pairs,seen:Instant::now()});
    }else{*n=None}
}
fn mark_ready(lead:&Lead,id:Identity,ped:u64,source:&Pieces){
    if !complete_lucia_scene(source)&&!native_wardrobe::valid(id.key,source){return}
    let Some(scope)=scene_scope(lead).filter(|s|s.ped==ped)else{return};
    if let Ok(mut q)=READY_SCENES.try_lock(){
        q.retain(|r|r.scope==scope&&r.seen.elapsed()<READY_FOR);
        q.retain(|r|r.raw!=id.raw||same_clothes(&r.pairs,source));
        if !q.iter().any(|r|r.raw==id.raw)&&q.len()<8{
            q.push(ReadyScene{scope,serial:SCENE_SERIAL.fetch_add(1,Relaxed),raw:id.raw,pairs:source.clone(),seen:Instant::now()});
            native_scene_log(format_args!("native scene-ready actor={ped:x} outfit={:08x}",hash_id(id)));
        }
    }
}
fn ready_matches(r:&ReadyScene,scope:SceneScope,raw:[u8;12],now:Instant)->bool{
    r.scope==scope&&r.raw==raw&&now.saturating_duration_since(r.seen)<READY_FOR
}
fn ready_authority(lead:&Lead,id:Identity)->Option<ReadyScene>{
    let scope=scene_scope(lead)?;
    READY_SCENES.try_lock().ok()?.iter().find(|r|ready_matches(r,scope,id.raw,Instant::now())).cloned()
}
fn authority_ids(lead:&Lead,id:Identity)->[Option<(u64,Option<u32>)>;2]{
    [current_named(lead).map(|n|(n.serial,Some(n.name))),ready_authority(lead,id).map(|r|(r.serial,None))]
}
fn scene_authorized(lead:&Lead,id:Identity)->bool{
    id.scene!=0&&authority_ids(lead,id).iter().flatten().any(|(serial,_)|*serial==id.scene)
}
fn activate_special(lead:&Lead,id:Identity){
    let Some(scope)=scene_scope(lead)else{return};
    let Some((_,name))=authority_ids(lead,id).into_iter().flatten().find(|(s,_)|*s==id.scene)else{return};
    if let Ok(mut active)=SPECIAL.try_lock(){
        let first=active.as_ref().is_none_or(|a|a.0!=scope||a.1!=name);
        *active=Some((scope,name,Instant::now()+SPECIAL_FOR));
        if first{native_scene_log(format_args!("native scene outfit selected model={:016x} outfit={:08x}; personal restore suspended",id.key,hash_id(id)));}
    }
}
fn finish_special(message:&str){
    let ended=SPECIAL.try_lock().is_ok_and(|mut a|a.take().is_some());
    if ended{
        if let Ok(mut q)=READY_SCENES.try_lock(){q.clear();}
        native_scene_log(format_args!("{message}"));
    }
}
pub(super) fn special_active()->bool{
    let Some(scope)=scene_scope(&LEADS[0])else{return false};
    SPECIAL.try_lock().is_ok_and(|a|a.as_ref().is_some_and(|(s,name,until)|
        *s==scope
        &&Instant::now()<*until&&name.is_none_or(|n|current_name()==Some(n))))
}

// Exact clothes of a native request, excluding protected body components.
// Unknown components never get classified as clothing.
fn scene_clothes(p:&Pieces,core:&Pieces,slot:impl Fn(u32)->Option<u32>)->Pieces{
    p.iter().filter(|v|!LUCIA_BODY.contains(&v.0)&&!core.iter().any(|c|c.0==v.0)&&garment_piece(v.0,&slot)).copied().collect()
}
fn complete_lucia_scene(p:&Pieces)->bool{
    (16..=128).contains(&p.len())&&p.iter().all(|v|v.0!=0&&v.1!=0)&&p.iter().enumerate().all(|(i,v)|!p[..i].iter().any(|c|c.0==v.0))
        &&p.iter().filter(|v|LUCIA_BODY.contains(&v.0)).count()>=16
}
fn named_matches(named:&Pieces,source:&Pieces,core:&Pieces,slot:impl Fn(u32)->Option<u32>)->bool{
    // A nonempty native state with an unknown component does not prove that
    // the scene deliberately requests an empty outfit.
    named.iter().enumerate().all(|(i,p)|!named[..i].contains(p)&&(LUCIA_BODY.contains(&p.0)||slot(p.0).is_some()||wardrobe_slots::catalogue_shoe(p.0)))
        &&same_clothes(&scene_clothes(named,core,&slot),&scene_clothes(source,core,&slot))
}
fn adapt_exact_scene(base:&Pieces,source:&Pieces,core:&Pieces,slot:impl Fn(u32)->Option<u32>)->Option<(Pieces,Pieces)>{
    if !complete_lucia_scene(source)||core.is_empty()||!(16..=128).contains(&base.len()){return None}
    // A complete identity alone cannot prove that an unmapped extra piece
    // is not a garment. Reject the exact path rather than silently dropping it.
    if source.iter().any(|p|!LUCIA_BODY.contains(&p.0)&&!core.iter().any(|c|c.0==p.0)
        &&slot(p.0).is_none()&&!wardrobe_slots::catalogue_shoe(p.0)){return None}
    let clothes=scene_clothes(source,core,&slot);
    // Caller must authenticate the complete scene. Full and reduced scene
    // costumes (including an explicitly barefoot request) are exact.
    // Ordinary previews still use the conservative generic adapter.
    let mut out:Pieces=base.iter().filter(|p|!LUCIA_BODY.contains(&p.0)
        &&(core.iter().any(|c|c.0==p.0)||!garment_piece(p.0,&slot))).copied().collect();
    for &p in &clothes{
        if out.iter().any(|v|v.0==p.0){return None}
        out.push(p);
    }
    if !(16..=128).contains(&out.len())||!same_clothes(&scene_clothes(&out,core,&slot),&clothes){return None}
    Some((out,clothes))
}
// Only an authenticated native scene may use the exact, reduced-coverage
// path. A complete target-model request is normally kept by the existing
// native pass-through; Lucia-side requests must match the named slot exactly
// or carry the exact actor-bound ready descriptor.
fn exact_authority(lead:&Lead,id:Identity,source:&Pieces)->Option<Identity>{
    let core=core_for(id.key);
    if core.is_empty(){return None}
    let full=compat_look::clothing_mask(&scene_clothes(source,&core,slot_of),slot_of)==3;
    let serial=current_named(lead).filter(|n|(!full||known_scripted(n.name))&&named_matches(&n.pairs,source,&core,slot_of)).map(|n|n.serial)
        .or_else(||(!full||scripted_activity()==Some(true)).then(||ready_authority(lead,id)).flatten()
            .filter(|r|same_clothes(&r.pairs,source)).map(|r|r.serial))?;
    Some(Identity{scene:serial,..id})
}
fn special_identity(lead:&Lead,id:Identity,source:&Pieces)->Option<Identity>{
    if !complete_lucia_scene(source){return None}
    exact_authority(lead,id,source)
}
// Already compatible native requests should go through the game's own DRESS
// unchanged, rather than being forced back into the numbered preset by the
// kind-4 guard. Keep the distinction between a real scene and an ordinary
// same-model preset or temporary fitting-room preview.
pub(super) fn keep_native_scene(lead:&Lead,appearance:u64,player:Option<u64>)->Option<u64>{
    let ped=player?;
    if scene_scope(lead)?.ped!=ped{return None}
    let id=identity(lead,appearance,player,false)?;
    let has_authority=authority_ids(lead,id).iter().any(Option::is_some);
    if !has_authority&&!special_active(){return None}
    let source=ready_authority(lead,id).map(|r|r.pairs).or_else(||look_pieces_min(appearance,16))?;
    // The game's normal full wardrobe request has priority after the native
    // scene. End only the temporary suspension, never force a restore.
    if special_active()&&current_named(lead).is_none()&&scripted_activity()==Some(false)
        &&!IN_TICK.load(Relaxed)&&!managed_descriptor(appearance)
        &&(complete_lucia_scene(&source)||native_wardrobe::valid(id.key,&source))
        &&compat_look::clothing_mask(&scene_clothes(&source,&core_for(id.key),slot_of),slot_of)==3{
        finish_special("native full wardrobe requested; personal wardrobe resumes");
    }
    if !has_authority||!native_wardrobe::valid(id.key,&source){return None}
    let exact=exact_authority(lead,id,&source)?;
    let ptr=if native_wardrobe::contains_originals(id.key,&source){
        clean_exact(lead,appearance,&source,player,true).filter(|p|loaded(*p as usize))?
    }else{appearance};
    activate_special(lead,exact);
    native_scene_log(format_args!("compatible native scene request passed outfit={:08x}; native DRESS",hash_id(id)));
    Some(ptr)
}
pub(super) fn report_unconfirmed_scene(lead:&Lead,appearance:u64,parts:&Pieces,player:Option<u64>){
    if !cfg!(feature="bodymix")||player.is_none()||!complete_lucia_scene(parts){return}
    let Some(id)=identity(lead,appearance,player,false)else{return};
    let mask=compat_look::clothing_mask(&scene_clothes(parts,&core_for(id.key),slot_of),slot_of);
    if mask!=3{
        native_scene_log(format_args!("reduced request kept guarded outfit={:08x} mask={mask} primary={:08x} scripted={:?}; no verified native scene adaptation",
            hash_id(id),current_name().unwrap_or(0),scripted_activity()));
    }
}

pub(super) fn observe_player(lead:&Lead,parts:&Pieces){
    // The returning native full outfit ends the temporary scene scope. Do
    // not turn a scene costume into the personal appearance backup.
    if special_active()&&current_named(lead).is_none()&&scripted_activity()==Some(false)&&compat_look::clothing_mask(parts,slot_of)==3 {
        finish_special("native full outfit returned; personal wardrobe resumes");
    }
    if active(lead)&&!special_active()&&current_named(lead).is_none()&&scripted_activity()==Some(false)&&(built_live_parts(lead.other.load(Relaxed),parts)||(native_wardrobe::active(lead)&&native_wardrobe::valid(lead.other.load(Relaxed),parts))){
        if let Ok(mut live)=LIVE.try_lock(){*live=Some((SESSION.load(Relaxed),lead.other.load(Relaxed),settings::look(0),parts.clone()));}
    }
}
pub(super) fn reset_session(){
    SESSION.fetch_add(1,Relaxed);
    if let Ok(mut q)=QUEUE.try_lock(){q.clear();}
    if let Ok(mut q)=REQUESTS.try_lock(){q.clear();}
    if let Ok(mut q)=CLAIMS.try_lock(){q.clear();}
    if let Ok(mut q)=LIVE.try_lock(){*q=None;}
    if let Ok(mut q)=NAMED.try_lock(){*q=None;}
    if let Ok(mut q)=NAME_CHECK.try_lock(){*q=None;}
    if let Ok(mut q)=READY_SCENES.try_lock(){q.clear();}
    if let Ok(mut q)=SPECIAL.try_lock(){*q=None;}
    // A prepared descriptor may still be used by an asynchronous game request.
    // Never clear a held state or free a descriptor on a session transition.
}
fn selected_model(model:u32,outfit:u32)->Option<u32>{
    let lead=&LEADS[0];
    if !active(lead)||outfit==0{return None}
    let number=lead.other_number.load(Relaxed) as u32;
    let own=lead.number.load(Relaxed) as u32;
    if model&NO_MODEL!=number||number==NO_MODEL||own==NO_MODEL{return None}
    let count=lead.looks.load(Relaxed);
    if count==0||count>MOST_LOOKS{return None}
    if (0..count).any(|i|{let look=look_of(number,i).0;u32::from_le_bytes(look[..4].try_into().unwrap())==outfit}){return None}
    if let Ok(mut q)=REQUESTS.try_lock(){
        q.retain(|r|r.3.elapsed()<Duration::from_secs(30));
        let s=SESSION.load(Relaxed);let k=lead.other.load(Relaxed);
        if !q.iter().any(|r|r.0==s&&r.1==k&&r.2==outfit)&&q.len()<64{
            q.push((s,k,outfit,Instant::now()));
            log(format_args!("lookup redirected outfit={outfit:08x} to Lucia model for {k:016x}"));
        }
    }
    Some((model&!NO_MODEL)|(own&NO_MODEL))
}
unsafe extern "C" fn look_model(regs:*mut Regs){
    let r=unsafe{&mut *regs};
    if let Some(model)=selected_model(r.rdx as u32,r.r8 as u32){r.rdx=model as u64;}
}
unsafe extern "C" fn parts_model(regs:*mut Regs){
    let r=unsafe{&mut *regs};
    if let Some(model)=selected_model(r.r9 as u32,r.r8 as u32){r.r9=model as u64;}
}
// Exact scene-ready event shape, not any ordinary wardrobe request.
unsafe extern "C" fn ready(regs:*mut Regs){
    let r=unsafe{&*regs};let e=r.rcx as usize;let lead=&LEADS[0];
    if !active(lead)||e<0x10000||mem::u8(e+0x98)!=Some(1)||mem::u8(e+0x99)!=Some(1){return}
    let Some(handle)=mem::u32(e+0x9c).filter(|h|*h!=0&&h&0xffff!=0xffff)else{return};
    let Some(actor)=mem::u64(e+0x70).filter(|a|*a>=0x10000).and_then(|a|mem::u32(a as usize+0x110))else{return};
    let of:unsafe extern "C" fn(u32)->u64=unsafe{std::mem::transmute(at(ENTITY))};
    let ped=unsafe{of(actor)};
    if ped<0x10000 || (ped!=local_player() && scripted_activity()!=Some(true)) || mem::u64(ped as usize+0x20)!=Some(lead.other_record.load(Relaxed)as u64){return}
    if let Ok(mut q)=QUEUE.try_lock(){
        q.retain(|r|r.3.elapsed()<Duration::from_secs(20));
        let s=SESSION.load(Relaxed);let k=lead.other.load(Relaxed);
        if !q.iter().any(|r|r.0==s&&r.1==k&&r.2==handle)&&q.len()<16{q.push((s,k,handle,Instant::now(),ped,settings::look(0)));}
    }
}
fn claimed(id:Identity)->bool{
    CLAIMS.try_lock().is_ok_and(|q|q.iter().any(|(i,t)|*i==id&&t.elapsed()<Duration::from_secs(30)))
    || REQUESTS.try_lock().is_ok_and(|q|q.iter().any(|r|r.0==id.session&&r.1==id.key&&r.2==hash_id(id)&&r.3.elapsed()<Duration::from_secs(30)))
}
fn mark(id:Identity){
    if let Ok(mut q)=CLAIMS.try_lock(){
        q.retain(|(_,t)|t.elapsed()<Duration::from_secs(30));
        if !q.iter().any(|(i,_)|*i==id)&&q.len()<64{q.push((id,Instant::now()));}
    }
}
pub(super) fn loaded(ptr:usize)->bool{
    let f:unsafe extern "C" fn(*const u8)->u8=unsafe{std::mem::transmute(at(LOADED))};
    unsafe{f(ptr as *const u8)!=0}
}
fn cached(id:Identity)->Option<u64>{
    let q=CACHE.try_lock().ok()?;
    q.iter().find(|m|m.id==id||m.aliases.contains(&id)).map(|m|m.ptr as u64)
}
fn create(lead:&Lead,id:Identity,source:&Pieces,native:bool,player:Option<u64>)->Option<u64>{
    if !active(lead)||id.session!=SESSION.load(Relaxed)||id.key!=lead.other.load(Relaxed)||id.preset!=settings::look(0)||id.tattoo_mask!=native_wardrobe::tattoo_mask_for(id.key,player)||id.clean!=native_wardrobe::clean_enabled(id.key){return None}
    if id.scene!=0&&!scene_authorized(lead,id){return None}
    let mut base=if id.masked_preset||id.repair!=0 {Some(source.clone())} else if native {lead.wearing_pieces.try_lock().ok().map(|p|p.clone())} else {
        LIVE.try_lock().ok().and_then(|l|l.as_ref().filter(|(s,k,p,_)|*s==id.session&&*k==id.key&&*p==id.preset).map(|x|x.3.clone()))
        .or_else(||lead.wearing_pieces.try_lock().ok().map(|p|p.clone()))}?;
    let core=core_for(id.key);
    // A fallback may start from a default preset or an earlier scene. Never
    // put back originals that are absent from the validated native BASE.
    if id.scene!=0{
        // BASE is the game's authoritative existing tattoo data. Take only
        // confirmed catalogue variants and already approved original exclusions.
        // No write to BASE, current slot or save is made here.
        let native_base=crate::registry::read_slot(crate::registry::LUCIA_ID,crate::profile::BASE_NAME)?;
        base=native_wardrobe::preset_with_tattoos(id.key,&base,&native_base)?;
    }else if id.repair==0&&(!id.masked_preset||!id.clean){native_wardrobe::reconcile_tattoos(&mut base,id.key,id.tattoo_mask);}
    native_wardrobe::strip_originals(&mut base,id.key);
    let (mut parts,mut clothes)=if id.scene!=0 {adapt_exact_scene(&base,source,&core,slot_of)?} else if id.repair!=0 {
        if !native_wardrobe::valid(id.key,&base){return None}
        let clothes=base.iter().filter(|p|wardrobe_slots::shoe(p.0)).copied().collect();
        (base,clothes)
    } else if id.masked_preset {
        // Exact preset fallback, not a wardrobe selection or a game save operation.
        if !native_wardrobe::valid(id.key,&base){return None}
        let clothes=base.iter().filter(|p|slot_of(p.0).is_some_and(garment)).copied().collect();
        (base,clothes)
    }else if native{native_wardrobe::adapt_full(&base,source,&core,slot_of)?}else{adapt(&base,source,&core,slot_of)?};
    if id.scene==0&&id.repair==0&&(!id.masked_preset||!id.clean){native_wardrobe::reconcile_tattoos(&mut parts,id.key,id.tattoo_mask);}
    native_wardrobe::strip_originals(&mut parts,id.key);
    clothes.retain(|p|parts.contains(p));
    // Only one composition at a time. A hard bound avoids exhausting the
    // engine's state pool. Reuse identical parts for the same identity.
    let Ok(mut cache)=CACHE.try_lock()else{return None};
    if let Some(m)=cache.iter().find(|m|m.id==id||m.aliases.contains(&id)){return Some(m.ptr as u64)}
    if let Some(m)=cache.iter_mut().find(|m|m.native==native&&m.id.session==id.session&&m.id.key==id.key&&m.id.preset==id.preset&&m.id.tattoo_mask==id.tattoo_mask&&m.id.masked_preset==id.masked_preset&&m.id.clean==id.clean&&m.id.repair==id.repair&&(m.id.scene==0)==(id.scene==0)&&same_clothes(&m.parts,&parts)){
        if m.aliases.len()<64{m.aliases.push(id);return Some(m.ptr as u64)}
        if id.scene==0{return Some(m.ptr as u64)}
        return None
    }
    if cache.iter().filter(|m|if id.repair!=0{m.id.repair!=0}else if id.scene!=0{m.id.scene!=0}else{m.id.scene==0&&m.id.repair==0&&m.native==native&&m.id.masked_preset==id.masked_preset}).count()>=(if id.repair!=0{6}else if id.scene!=0{8}else if id.masked_preset{6}else if native{8}else{MAX_CACHE}){log(format_args!("prepared-state cap reached; using existing safe fallback"));return None}
    let valid=|p:&Pieces|built_live_parts(id.key,p)||(native_wardrobe::active(lead)&&native_wardrobe::valid(id.key,p));
    if !valid(&parts){return None}
    let c=composer();
    let mut out=Box::new(Sixteen([0;16]));
    let place=Sixteen([0;16]);let blocks=[[0u8;32];2];
    let(mut state,mut reused)=(0u32,0u8);
    let mut ok=false;
    unsafe{
        (c.lock)(c.the_lock);(c.alloc)(&mut state,&mut reused,1);
        if state!=0&&state&0xffff!=0xffff{
            (c.clear)(state);
            for &(a,b) in &parts{let pair=[a,b];(c.add)(pair.as_ptr(),state,0,0);}
            let entry=(c.entry_of)(state) as usize;
            if entry>=0x10000{
                let actual=state_items(entry);
                if valid(&actual)&&(!(id.masked_preset||id.scene!=0||id.repair!=0)||same_clothes(&parts,&actual))&&(!native_wardrobe::active(lead)||native_wardrobe::same_original_tattoos(id.key,&parts,&actual))&&clothes.iter().all(|p|actual.contains(p)) && compat_look::clothing_mask(&parts,slot_of)&!compat_look::clothing_mask(&actual,slot_of)==0 {
                    if mem::u32(entry+4)==Some(0){let _=mem::write_u32(entry+4,tag(id)|1);}
                    (c.recompute)(entry as u64);
                    (c.make)(out.0.as_mut_ptr(),entry as u64,1,place.0.as_ptr(),blocks[0].as_ptr(),blocks[1].as_ptr());
                    ok=out.0[..8]!=[0;8];
                }
            }
            if !ok{(c.clear)(state);(c.release)(state);}
        }
        (c.unlock)(c.the_lock);
    }
    if !ok{log(format_args!("composer refused scene body or clothes"));return None}
    let ptr=Box::leak(out).0.as_ptr()as usize;
    // The engine's scene streaming request takes a stable outfit descriptor.
    // Keep the descriptor and held look alive rather than releasing a pending render.
    let mut held=Sixteen([0;16]);
    let hold:unsafe extern "C" fn(*mut u8,*const u8,u8,*const u8,*const u8,*const u8)=unsafe{std::mem::transmute(at(HOLD))};
    if !native {unsafe{hold(held.0.as_mut_ptr(),ptr as *const u8,0x1d,place.0.as_ptr(),blocks[0].as_ptr(),blocks[1].as_ptr());}}
    cache.push(Made{id,aliases:Vec::new(),parts,ptr,_state:state,native});
    if id.scene!=0 {native_scene_log(format_args!("native exact scene composed outfit={:08x} model={:016x} requested clothes={} verified pairs={}; no registry write",hash_id(id),id.key,clothes.len(),cache.last().map_or(0,|m|m.parts.len())));}
    if id.masked_preset {native_wardrobe::log(format_args!("tattoo fallback preset prepared mask={:02b}; no registry write",id.tattoo_mask));}
    if native {native_wardrobe::log(format_args!("native composer adapted request={:08x}, retained {} requested clothes/style pairs",hash_id(id),clothes.len()));}
    log(format_args!("prepared and requested scene outfit={:08x} model={:016x} clothes={} loaded={}",hash_id(id),id.key,clothes.len(),loaded(ptr)));
    Some(ptr as u64)
}
// Descriptors constructed by this mod (even if the engine copied their bytes)
// are never interpreted as a new native tattoo selection.
pub(super) fn managed_descriptor(appearance:u64)->bool{
    if appearance<0x10000{return true}
    let mut raw=[0u8;12];if !mem::bytes(appearance as usize,&mut raw){return true}
    let Ok(cache)=CACHE.try_lock()else{return true};
    cache.iter().any(|m|{
        let mut other=[0u8;12];m.ptr as u64==appearance||(mem::bytes(m.ptr,&mut other)&&raw==other)
    })
}
// Preserve the selected preset's original tattoos only when the native state
// says they are still present. Hold a bounded set of exact fallback descriptors
// separately from normal wardrobe and scene allocations. Build workers can only
// reuse a descriptor already prepared on the game thread.
pub(super) fn masked_preset(lead:&Lead,look:u64,player:Option<u64>,allow_compose:bool)->Option<u64>{
    if !native_wardrobe::active(lead){return None}
    let id=identity(lead,look,player,true)?;
    if !id.clean&&(id.key!=MANDY_KEY||id.tattoo_mask==0||id.tattoo_mask>=native_wardrobe::TATTOOS_UNKNOWN){return None}
    if let Some(p)=cached(id){return Some(p)}
    if !allow_compose{return None}
    let src=lead.wearing_pieces.try_lock().ok()?.clone();
    create(lead,id,&src,true,player)
}
// Keep the exact native request (including newly bought tattoos, hair, clothes
// and makeup) minus the verified built-in IDs. Never compose on a build worker.
pub(super) fn clean_exact(lead:&Lead,appearance:u64,parts:&Pieces,player:Option<u64>,allow_compose:bool)->Option<u64>{
    if !native_wardrobe::active(lead){return None}
    let id=identity(lead,appearance,player,true)?;
    if !id.clean||!native_wardrobe::contains_originals(id.key,parts)||!native_wardrobe::valid(id.key,parts){return None}
    if let Some(p)=cached(id){return Some(p)}
    if !allow_compose{return None}
    create(lead,id,parts,true,player)
}
// Called from the existing dress and build hooks. The build hook uses cached
// descriptors only; it never queues new game allocations on a render worker.
pub(super) fn replacement(lead:&Lead,appearance:u64,allow_compose:bool,player:Option<u64>)->Option<u64>{
    let id=identity(lead,appearance,player,false)?;
    // None + allow_compose is an NPC or build-followup DRESS, not the
    // actual player. A no-compose call from the lead build hook may only
    // use an already preloaded, authorized descriptor.
    let authorities=if player.is_some()||!allow_compose{authority_ids(lead,id)}else{[None,None]};
    for (serial,_) in authorities.into_iter().flatten(){
        let exact=Identity{scene:serial,..id};
        if let Some(p)=cached(exact).filter(|p|loaded(*p as usize)){activate_special(lead,exact);return Some(p)}
    }
    if allow_compose&&player.is_some()&&authorities.iter().any(Option::is_some) {
        // A ready ticket carries the actual completed native state, not a
        // possibly partial descriptor expansion cached while streaming.
        let source=ready_authority(lead,id).map(|r|r.pairs).or_else(||look_pieces_min(appearance,16));
        if let Some(parts)=source{
            if let Some(exact)=special_identity(lead,id,&parts){
                if let Some(p)=create(lead,exact,&parts,false,player){
                    if loaded(p as usize){activate_special(lead,exact);return Some(p)}
                    native_scene_log(format_args!("exact scene outfit={:08x} prepared; native streaming not ready yet",hash_id(id)));
                }else{
                native_scene_log(format_args!("exact scene composition refused outfit={:08x}; normal guard retained",hash_id(id)));
                }
            }
        }
    }
    if let Some(p)=cached(id){
        log(format_args!("using prepared scene outfit={:08x} loaded={}",hash_id(id),loaded(p as usize)));
        return Some(p)
    }
    if !allow_compose || !claimed(id){return None}
    let parts=look_pieces(appearance)?;
    if built_live_parts(id.key,&parts)||(native_wardrobe::active(lead)&&native_wardrobe::valid(id.key,&parts)){return Some(appearance)}
    if allow_compose{create(lead,id,&parts,false,player)}else{None}
}
// Only used for the explicit Lucia build or local-player dress. Most normal
// game-composed outfits pass unchanged and never consume one of these slots.
// Recover footwear from the current personal outfit only, never from a
// previous outfit or a default. Recheck registry contents and scope before
// composing; do not write registry/save or mutate game-owned states.
pub(super) fn recover_native_footwear(lead:&Lead,appearance:u64,source:&Pieces,player:Option<u64>,kind:u8)->Option<u64>{
    let ped=player?;
    if !cfg!(feature="bodymix")||kind!=3||ped!=local_player()||IN_TICK.load(Relaxed)
        ||scripted_activity()!=Some(false)||special_active()||managed_descriptor(appearance)
        ||!native_wardrobe::active(lead){return None}
    let id=identity(lead,appearance,player,false)?;
    if selected_body()!=id.key||!native_wardrobe::valid(id.key,source)
        ||source.iter().any(|p|wardrobe_slots::shoe(p.0)){return None}
    let name=current_name()?;
    if name==crate::profile::BASE_NAME||PRESETS_DUE.load(Relaxed){return None}
    let (names,slots)=crate::registry::slots(crate::registry::LUCIA_ID)?;
    if names[0]!=name{return None}
    let current=slots.iter().find(|s|s.name==name)?;
    let known_personal=PRESETS.try_lock().is_ok_and(|p|p[0].as_ref().is_some_and(|notes|
        notes.iter().any(|n|n.name==name&&n.flag==0)));
    if !known_personal&&current.a!=crate::profile::SAVED_TAG{return None}
    if known_scripted(name)||crate::registry::name_flag(name)!=0{return None}
    let selected=current.pieces.as_ref()?;
    let core=core_for(id.key);
    let proposal=wardrobe_slots::recover(source,selected,&core,
        |i|garment_piece(i,slot_of)||wardrobe_slots::shoe(i),wardrobe_slots::shoe,
        |p|compat_look::clothing_mask(p,slot_of));
    if proposal.is_none(){
        static MISSES:AtomicUsize=AtomicUsize::new(0);
        if MISSES.fetch_add(1,Relaxed)<24 {
            let shoes:Vec<_>=selected.iter().filter(|p|wardrobe_slots::shoe(p.0)).map(|p|(p.0,slot_of(p.0))).collect();
            log(format_args!("footwear recovery not proven slot={name:08x} request={:08x} registry shoes={shoes:08x?}; left native",hash_id(id)));
        }
        return None
    }
    let mut proposed=proposal?;
    native_wardrobe::strip_originals(&mut proposed,id.key);
    if !native_wardrobe::valid(id.key,&proposed)||current_name()!=Some(name)
        ||!crate::registry::read_slot(crate::registry::LUCIA_ID,name).is_some_and(|p|same_clothes(&p,selected))
        ||local_player()!=ped||selected_body()!=id.key||scripted_activity()!=Some(false){return None}
    use std::hash::{Hash,Hasher};
    let mut sorted=proposed.clone();sorted.sort_unstable();
    let mut hash=std::collections::hash_map::DefaultHasher::new();
    name.hash(&mut hash);sorted.hash(&mut hash);
    let repair=Identity{repair:hash.finish().max(1),..id};
    let ptr=cached(repair).or_else(||create(lead,repair,&proposed,true,player))?;
    native_wardrobe::log(format_args!("verified personal footwear recovery slot={name:08x} request={:08x} shoes={:08x?}; no registry write",
        hash_id(id),proposed.iter().filter(|p|wardrobe_slots::shoe(p.0)).map(|p|p.0).collect::<Vec<_>>()));
    Some(ptr)
}

pub(super) fn native_replacement(lead:&Lead,appearance:u64,parts:&Pieces,player:Option<u64>)->Option<u64>{
    if !native_wardrobe::active(lead)||parts.len()<16{return None}
    let id=identity(lead,appearance,player,false)?;
    if let Some(p)=cached(id){return Some(p)}
    // Adapt an outfit known to contain Lucia's identity; do not guess at an
    // incomplete preview or an unrelated NPC's outfit.
    if !lucias_body(parts){return None}
    create(lead,id,parts,true,player)
}
pub(super) fn tick(){
    let lead=&LEADS[0];if !active(lead){return}
    let s=SESSION.load(Relaxed);let k=lead.other.load(Relaxed);
    let found={
        let Ok(mut q)=QUEUE.try_lock()else{return};
        q.retain(|r|r.0==s&&r.1==k&&r.3.elapsed()<Duration::from_secs(20));
        let of:unsafe extern "C" fn(u32)->u64=unsafe{std::mem::transmute(at(0x02772490))};
        let found=q.iter().enumerate().find_map(|(i,r)|{
            let entry=unsafe{of(r.2)}as usize;
            (entry>=0x10000&&mem::u8(entry+0x7c)==Some(1)&&mem::u8(entry+0x7d)==Some(1)).then_some((i,entry))
        });
        let Some((i,entry))=found else{return};
        let item=q.remove(i);
        let mut d=Sixteen([0;16]);if !mem::bytes(entry,&mut d.0[..12]){return}
        let parts=crate::watch::state_pieces(item.2).filter(|_|{
            let mut after=[0u8;12];
            (unsafe{of(item.2)}as usize)==entry&&mem::u8(entry+0x7c)==Some(1)&&mem::u8(entry+0x7d)==Some(1)
                &&mem::bytes(entry,&mut after)&&after==d.0[..12]
        });
        (d,item.4,parts,item.5)
    };
    let ptr=found.0.0.as_ptr()as u64;
    let Some(id)=identity(lead,ptr,None,false)else{return};
    mark(id);
    if let Some(parts)=found.2{
        if found.3==settings::look(0){mark_ready(lead,id,found.1,&parts);}
        if let Some(exact)=special_identity(lead,id,&parts){
            if cached(exact).is_some()||create(lead,exact,&parts,false,None).is_some(){return}
        }
    }
    if cached(id).is_some(){return}
    if let Some(parts)=look_pieces(ptr){
        if built_live_parts(k,&parts)||(native_wardrobe::active(lead)&&native_wardrobe::valid(k,&parts)){log(format_args!("scene already compatible outfit={:08x}; kept native",hash_id(id)));return}
        if create(lead,id,&parts,false,None).is_none(){log(format_args!("scene adaptation unavailable outfit={:08x}; existing fallback retained",hash_id(id)));}
    }
}
pub(super) fn prepare_hooks(base:usize)->Result<Vec<Patch>,String>{
    if !compat_look::scene_precheck_ready(){return Err("composer/lock signature mismatch".into())}
    let checks:[(usize,&[u8]);6]=[
        (READY,&READY_BYTES),(ENTITY,&[0xe9,0x3b,0x23,0xf2,0xff]),
        (HOLD,&[0x56,0x57,0x48,0x83,0xec,0x78,0x4c,0x89]),
        (LOADED,&[0x56,0x57,0x48,0x83,0xec,0x28,0x48,0x89]),
        (0x65fb0,&[0x0f,0xb6,0xc1,0x48,0x8d,0x0c,0x40,0xc1,0xe1,0x04,0x48,0x03,0x0d,0xff,0x06,0xaf]),
        (0x02775560,&[0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54])];
    for (r,expected) in checks{
        let mut got=vec![0;expected.len()];
        if !mem::bytes(base+r,&mut got)||got!=expected{return Err(format!("scene routine {r:#x} signature mismatch"))}
    }
    let mut patches=Vec::new();
    for site in LOOK_SITES{patches.push(hook::redirect_call(base+site,base+LOOK_OF,look_model,false,"scene look lookup")?);}
    for site in PARTS_SITES{patches.push(hook::redirect_call(base+site,base+PARTS_OF,parts_model,false,"scene parts lookup")?);}
    patches.push(hook::hook_entry(base+READY,&READY_BYTES,ready,"scene outfit preloading")?);
    Ok(patches)
}
pub(super) fn enable(){ENABLED.store(true,Relaxed);log(format_args!("lookup, adaptation and preloading hooks enabled; cap={MAX_CACHE}"));}
#[test]
fn scene_adapter_keeps_target_identity_and_replaces_garments(){
    let mut base:Pieces=(1..=20).map(|x|(x,1)).collect();base.push((100,1));base.push((102,1));
    let core=base[..16].to_vec();let requested=vec![(LUCIA_BODY[0],1),(101,2),(103,1)];
    let slot=|id|match id{100|101=>Some(0x3f50f104),102=>Some(0x917311A8),103=>None,_=>Some(0x3817131d)};
    let (m,c)=adapt(&base,&requested,&core,slot).unwrap();
    assert_eq!(c,vec![(101,2)]);assert!(m.contains(&(101,2)));assert!(!m.contains(&(100,1)));assert!(m.contains(&(102,1)));
    assert!(!m.iter().any(|p|LUCIA_BODY.contains(&p.0)||p.0==103));assert!(core.iter().all(|p|m.contains(p)));
    assert!(adapt(&base,&vec![(103,1)],&core,slot).is_none());
}

#[test]
fn generic_scene_keeps_shoes_but_authoritative_scene_obeys_exact_footwear(){
    let core:Pieces=(1..=20).map(|i|(i,1)).collect();
    let mut base=core.clone();
    let old_shoe=0x31b30392;
    // This retail key is a shoe even when the live slot lookup is unavailable.
    base.extend([(100,1),(101,1),(old_shoe,1)]);
    let mut source:Pieces=LUCIA_BODY[..18].iter().map(|&i|(i,1)).collect();
    source.extend([(102,2),(103,2)]);
    let slot=|id|match id{100|102=>Some(0x3f50f104),101|103=>Some(0x917311A8),_=>None};
    let (generic,_)=adapt(&base,&source,&core,slot).unwrap();
    assert!(generic.contains(&(old_shoe,1)));
    let (exact,clothes)=adapt_exact_scene(&base,&source,&core,slot).unwrap();
    assert!(!exact.contains(&(old_shoe,1)));
    assert_eq!(clothes,vec![(102,2),(103,2)]);
    source.push((old_shoe,7));
    let (exact,clothes)=adapt_exact_scene(&base,&source,&core,slot).unwrap();
    assert!(exact.contains(&(old_shoe,7))&&!exact.contains(&(old_shoe,1)));
    assert!(clothes.contains(&(old_shoe,7)));
    let (generic,_)=adapt(&base,&source,&core,slot).unwrap();
    assert!(generic.contains(&(old_shoe,7))&&!generic.contains(&(old_shoe,1)));
    source.push((999,1));
    assert!(adapt_exact_scene(&base,&source,&core,slot).is_none());
}

#[test]
fn scene_cache_separates_native_tattoo_state(){
    let a=Identity{session:1,key:MANDY_KEY,preset:3,raw:[1;12],tattoo_mask:0,masked_preset:false,clean:false,scene:0,repair:0};
    let b=Identity{tattoo_mask:1,..a};
    let c=Identity{tattoo_mask:3,..a};
    assert!(a!=b&&b!=c&&a!=c);
    assert_ne!(tag(a),tag(b));assert_ne!(tag(b),tag(c));
}

#[test]
fn scene_cache_does_not_confuse_exact_masked_presets_or_unknown_with_native_outfits(){
    let a=Identity{session:1,key:MANDY_KEY,preset:3,raw:[1;12],tattoo_mask:1,masked_preset:false,clean:false,scene:0,repair:0};
    let clean=Identity{clean:true,..a};assert_ne!(tag(a),tag(clean));assert!(a!=clean);
        let b=Identity{masked_preset:true,..a};
    let c=Identity{tattoo_mask:0,..a};
    let d=Identity{tattoo_mask:native_wardrobe::TATTOOS_UNKNOWN,..a};
    assert!(a!=b&&a!=c&&c!=d);
    assert_ne!(tag(a),tag(b));assert_ne!(tag(c),tag(d));
}

#[test]
fn native_scene_exact_request_retains_body_and_requested_native_clothes(){
    let mut base:Pieces=(1..=20).map(|i|(i,1)).collect();
    let core=base.clone();
    base.extend([(100,1),(101,1),(200,1)]);
    let mut source:Pieces=LUCIA_BODY[..18].iter().map(|&i|(i,1)).collect();
    let slot=|id|match id{100|102=>Some(0x3f50f104),101=>Some(0x917311A8),200=>Some(0x312fa0f1),_=>None};
    // An ordinary (unclaimed) partial request remains protected by adapt.
    assert!(adapt(&base,&source,&core,slot).is_none());
    // Native scene requests preserve all target identity and non-garment pairs.
    let (exact,clothes)=adapt_exact_scene(&base,&source,&core,slot).unwrap();
    assert!(clothes.is_empty());assert!(core.iter().all(|v|exact.contains(v)));assert!(exact.contains(&(200,1)));
    assert!(!exact.contains(&(100,1))&&!exact.contains(&(101,1)));
    source.push((102,2));
    let (exact,clothes)=adapt_exact_scene(&base,&source,&core,slot).unwrap();
    assert_eq!(clothes,vec![(102,2)]);assert!(exact.contains(&(102,2)));assert!(!exact.contains(&(101,1)));
    assert!(named_matches(&vec![(102,2)],&source,&core,slot));
    assert!(!named_matches(&vec![(102,1)],&source,&core,slot));
    assert!(!named_matches(&vec![(999,1)],&source,&core,slot));
    assert!(adapt_exact_scene(&base,&vec![(102,2)],&core,slot).is_none());
    source.push((101,1));
    let (full,clothes)=adapt_exact_scene(&base,&source,&core,slot).unwrap();
    assert_eq!(clothes,vec![(102,2),(101,1)]);
    assert!(core.iter().all(|p|full.contains(p)));
    assert!(!full.contains(&(100,1)));
}
#[test]
fn scene_authority_serial_separates_cache_from_normal_and_other_native_requests(){
    let a=Identity{session:1,key:VICKI_KEY,preset:3,raw:[1;12],tattoo_mask:0,masked_preset:false,clean:true,scene:0,repair:0};
    let b=Identity{scene:1,..a};let c=Identity{scene:2,..a};
    assert!(a!=b&&b!=c);assert_ne!(tag(a),tag(b));assert_ne!(tag(b),tag(c));
}

#[test]
fn native_ready_authority_rejects_different_actor_preset_model_and_expiration(){
    let now=Instant::now();
    let scope=SceneScope{session:2,key:MANDY_KEY,preset:1,ped:0x20000};
    let ticket=ReadyScene{scope,serial:1,raw:[1;12],pairs:vec![],seen:now};
    assert!(ready_matches(&ticket,scope,[1;12],now));
    assert!(!ready_matches(&ticket,SceneScope{ped:0x20001,..scope},[1;12],now));
    assert!(!ready_matches(&ticket,SceneScope{key:VICKI_KEY,..scope},[1;12],now));
    assert!(!ready_matches(&ticket,SceneScope{preset:2,..scope},[1;12],now));
    assert!(!ready_matches(&ticket,SceneScope{session:3,..scope},[1;12],now));
    assert!(!ready_matches(&ticket,scope,[2;12],now));
    assert!(!ready_matches(&ticket,scope,[1;12],now+READY_FOR));
}
#[test]
fn early_native_scene_requires_exact_complete_pair_set(){
    let p:Pieces=(1..=27).map(|i|(i,1)).collect();
    let mut reordered=p.clone();reordered.reverse();
    assert!(same_native_request(&p,&reordered));
    assert!(!same_native_request(&p,&p[..26].to_vec()));
    let mut variant=p.clone();variant[2].1=2;
    assert!(!same_native_request(&p,&variant));
    let mut duplicate=p.clone();duplicate[1]=duplicate[0];
    assert!(!same_native_request(&duplicate,&duplicate));
    assert!(!same_native_request(&vec![],&vec![]));
}
