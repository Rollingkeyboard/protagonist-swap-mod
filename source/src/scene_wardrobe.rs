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
pub(super) fn slot_of(id:u32)->Option<u32>{
    let f:unsafe extern "C" fn(u8,u32)->usize=unsafe{std::mem::transmute(at(0x65fb0))};
    let mut item=id;
    for _ in 0..5{
        if item==0{return None}
        let p=unsafe{f(0,item)};
        if p<0x10000{return None}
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
    let clothes:Pieces=requested.iter().filter(|p|!LUCIA_BODY.contains(&p.0)&&slot(p.0).is_some_and(garment)).copied().collect();
    if !clothes.iter().any(|p|slot(p.0).is_some_and(covering)){return None}
    let requested_mask=compat_look::clothing_mask(&clothes,&slot);
    let mut merged:Pieces=base.iter().filter(|p|!LUCIA_BODY.contains(&p.0)
        && (core.iter().any(|c|c.0==p.0)||!slot(p.0).is_some_and(garment) || (requested_mask!=3 && !clothes.iter().any(|c|slot(c.0)==slot(p.0)) && compat_look::clothing_mask(&vec![**p],&slot)&requested_mask==0))).copied().collect();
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
struct Identity{session:usize,key:u64,preset:usize,raw:[u8;12],tattoo_mask:usize,masked_preset:bool,clean:bool}
fn identity(lead:&Lead,appearance:u64,player:Option<u64>,masked_preset:bool)->Option<Identity>{
    if !active(lead)||appearance<0x10000{return None}
    let mut raw=[0;12];
    if !mem::bytes(appearance as usize,&mut raw)||!matches!(raw[8]&15,3|4)
        ||raw[..4]==[0;4]||raw[4..8]==[0;4]{return None}
    let key=lead.other.load(Relaxed);
    Some(Identity{session:SESSION.load(Relaxed),key,preset:settings::look(0),raw,tattoo_mask:native_wardrobe::tattoo_mask_for(key,player),masked_preset,clean:native_wardrobe::clean_enabled(key)})
}
fn tag(id:Identity)->u32{
    u32::from_le_bytes(id.raw[4..8].try_into().unwrap())^0x5a5a0016^((id.tattoo_mask as u32)<<24)^(if id.masked_preset{0x00100000}else{0})^(if id.clean{0x00200000}else{0})
}
fn hash_id(id:Identity)->u32{u32::from_le_bytes(id.raw[..4].try_into().unwrap())}
type Request=(usize,u64,u32,Instant);
static REQUESTS:Mutex<Vec<Request>>=Mutex::new(Vec::new());
static QUEUE:Mutex<Vec<(usize,u64,u32,Instant)>>=Mutex::new(Vec::new());
static CLAIMS:Mutex<Vec<(Identity,Instant)>>=Mutex::new(Vec::new());
static LIVE:Mutex<Option<(usize,u64,usize,Pieces)>>=Mutex::new(None);
struct Made{id:Identity,aliases:Vec<Identity>,parts:Pieces,ptr:usize,_state:u32,native:bool}
static CACHE:Mutex<Vec<Made>>=Mutex::new(Vec::new());

pub(super) fn observe_player(lead:&Lead,parts:&Pieces){
    if active(lead)&&scripted_activity()==Some(false)&&(built_live_parts(lead.other.load(Relaxed),parts)||(native_wardrobe::active(lead)&&native_wardrobe::valid(lead.other.load(Relaxed),parts))){
        if let Ok(mut live)=LIVE.try_lock(){*live=Some((SESSION.load(Relaxed),lead.other.load(Relaxed),settings::look(0),parts.clone()));}
    }
}
pub(super) fn reset_session(){
    SESSION.fetch_add(1,Relaxed);
    if let Ok(mut q)=QUEUE.try_lock(){q.clear();}
    if let Ok(mut q)=REQUESTS.try_lock(){q.clear();}
    if let Ok(mut q)=CLAIMS.try_lock(){q.clear();}
    if let Ok(mut q)=LIVE.try_lock(){*q=None;}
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
        if !q.iter().any(|r|r.0==s&&r.1==k&&r.2==handle)&&q.len()<16{q.push((s,k,handle,Instant::now()));}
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
    let mut base=if id.masked_preset {Some(source.clone())} else if native {lead.wearing_pieces.try_lock().ok().map(|p|p.clone())} else {
        LIVE.try_lock().ok().and_then(|l|l.as_ref().filter(|(s,k,p,_)|*s==id.session&&*k==id.key&&*p==id.preset).map(|x|x.3.clone()))
        .or_else(||lead.wearing_pieces.try_lock().ok().map(|p|p.clone()))}?;
    let core=core_for(id.key);
    // A fallback may start from a default preset or an earlier scene. Never
    // put back originals that are absent from the validated native BASE.
    if !id.masked_preset||!id.clean{native_wardrobe::reconcile_tattoos(&mut base,id.key,id.tattoo_mask);}
    native_wardrobe::strip_originals(&mut base,id.key);
    let (mut parts,mut clothes)=if id.masked_preset {
        // Exact preset fallback, not a wardrobe selection or a game save operation.
        if !native_wardrobe::valid(id.key,&base){return None}
        let clothes=base.iter().filter(|p|slot_of(p.0).is_some_and(garment)).copied().collect();
        (base,clothes)
    }else if native{native_wardrobe::adapt_full(&base,source,&core,slot_of)?}else{adapt(&base,source,&core,slot_of)?};
    if !id.masked_preset||!id.clean{native_wardrobe::reconcile_tattoos(&mut parts,id.key,id.tattoo_mask);}
    native_wardrobe::strip_originals(&mut parts,id.key);
    clothes.retain(|p|parts.contains(p));
    // Only one composition at a time. A hard bound avoids exhausting the
    // engine's state pool. Reuse identical parts for the same identity.
    let Ok(mut cache)=CACHE.try_lock()else{return None};
    if let Some(m)=cache.iter().find(|m|m.id==id||m.aliases.contains(&id)){return Some(m.ptr as u64)}
    if let Some(m)=cache.iter_mut().find(|m|m.native==native&&m.id.session==id.session&&m.id.key==id.key&&m.id.preset==id.preset&&m.id.tattoo_mask==id.tattoo_mask&&m.id.masked_preset==id.masked_preset&&m.id.clean==id.clean&&same_clothes(&m.parts,&parts)){
        if m.aliases.len()<64{m.aliases.push(id);}
        return Some(m.ptr as u64)
    }
    if cache.iter().filter(|m|m.native==native&&m.id.masked_preset==id.masked_preset).count()>=(if id.masked_preset{6}else if native{8}else{MAX_CACHE}){log(format_args!("prepared-state cap reached; using existing safe fallback"));return None}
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
                if valid(&actual)&&(!id.masked_preset||same_clothes(&parts,&actual))&&(!native_wardrobe::active(lead)||native_wardrobe::same_original_tattoos(id.key,&parts,&actual))&&clothes.iter().all(|p|actual.contains(p)) && compat_look::clothing_mask(&parts,slot_of)&!compat_look::clothing_mask(&actual,slot_of)==0 {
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
        q.remove(i);
        let mut d=Sixteen([0;16]);if !mem::bytes(entry,&mut d.0[..12]){return}
        d
    };
    let ptr=found.0.as_ptr()as u64;
    let Some(id)=identity(lead,ptr,None,false)else{return};
    mark(id);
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
fn scene_cache_separates_native_tattoo_state(){
    let a=Identity{session:1,key:MANDY_KEY,preset:3,raw:[1;12],tattoo_mask:0,masked_preset:false,clean:false};
    let b=Identity{tattoo_mask:1,..a};
    let c=Identity{tattoo_mask:3,..a};
    assert!(a!=b&&b!=c&&a!=c);
    assert_ne!(tag(a),tag(b));assert_ne!(tag(b),tag(c));
}

#[test]
fn scene_cache_does_not_confuse_exact_masked_presets_or_unknown_with_native_outfits(){
    let a=Identity{session:1,key:MANDY_KEY,preset:3,raw:[1;12],tattoo_mask:1,masked_preset:false,clean:false};
    let clean=Identity{clean:true,..a};assert_ne!(tag(a),tag(clean));assert!(a!=clean);
        let b=Identity{masked_preset:true,..a};
    let c=Identity{tattoo_mask:0,..a};
    let d=Identity{tattoo_mask:native_wardrobe::TATTOOS_UNKNOWN,..a};
    assert!(a!=b&&a!=c&&c!=d);
    assert_ne!(tag(a),tag(b));assert_ne!(tag(c),tag(d));
}