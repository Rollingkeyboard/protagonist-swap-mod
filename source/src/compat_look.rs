use super::*;
use std::{path::PathBuf,time::{Duration,Instant}};

const ROUTINES: &[(usize,[u8;8])] = &[
    (0x01ad8a60, [65, 176, 2, 233, 168, 3, 0, 0]),
    (0x01ad8d40, [86, 87, 83, 72, 131, 236, 32, 72]),
    (0x01ad8a70, [86, 72, 131, 236, 32, 137, 206, 72]),
    (0x027750b0, [86, 72, 131, 236, 32, 137, 206, 72]),
    (0x01d8e120, [65, 87, 65, 86, 65, 85, 65, 84]),
    (0x02772490, [15, 183, 193, 59, 5, 59, 16, 19]),
    (0x027743b0, [86, 87, 83, 72, 131, 236, 32, 198]),
    (0x007a0e80, [86, 87, 72, 131, 236, 120, 76, 137]),
    (0x00004b40, [65, 87, 65, 86, 86, 87, 85, 83]),
    (0x04d9dab0, [72, 139, 1, 255, 73, 16, 117, 42]),
    (0x02778940, [86, 87, 83, 72, 131, 236, 48, 72]),
    (0x019e4e60, [86, 87, 83, 72, 129, 236, 144, 0]),
];
// LMB 0.8.1 rewrites the guest lock to a host-exe implementation. Both
// editions were matched against the local PE .text and the Zen5 trampoline
// was independently observed in the running game. Do not accept arbitrary jumps.
const HOST_LOCKS:&[(u32,u32,usize,[u8;80])]=&[
    (0x6b28ceed,0x4fa0000,0x355540,[0x55, 0x56, 0x48, 0x83, 0xec, 0x28, 0x48, 0x8d, 0x6c, 0x24, 0x20, 0x48, 0xc7, 0x45, 0x00, 0xfe, 0xff, 0xff, 0xff, 0x8b, 0x05, 0xbf, 0x81, 0xfb, 0x01, 0x83, 0xf8, 0xff, 0x0f, 0x84, 0x85, 0x00, 0x00, 0x00, 0x65, 0x48, 0x8b, 0x14, 0x25, 0x58, 0x00, 0x00, 0x00, 0x48, 0x85, 0xd2, 0x74, 0x77, 0x4c, 0x8b, 0x04, 0xc2, 0x4d, 0x85, 0xc0, 0x74, 0x6e, 0x48, 0x8b, 0x05, 0x68, 0x29, 0x03, 0x02, 0x42, 0x8b, 0x14, 0x00, 0x83, 0xfa, 0xff, 0x74, 0x65, 0x48, 0x8b, 0x01, 0x49, 0x89, 0xc0, 0x49]),
    (0x6b28d0d3,0x4f7c000,0x363b10,[0x55, 0x56, 0x48, 0x83, 0xec, 0x28, 0x48, 0x8d, 0x6c, 0x24, 0x20, 0x48, 0xc7, 0x45, 0x00, 0xfe, 0xff, 0xff, 0xff, 0x8b, 0x05, 0xef, 0x5b, 0xf8, 0x01, 0x83, 0xf8, 0xff, 0x0f, 0x84, 0x85, 0x00, 0x00, 0x00, 0x65, 0x48, 0x8b, 0x14, 0x25, 0x58, 0x00, 0x00, 0x00, 0x48, 0x85, 0xd2, 0x74, 0x77, 0x4c, 0x8b, 0x04, 0xc2, 0x4d, 0x85, 0xc0, 0x74, 0x6e, 0x48, 0x8b, 0x05, 0xd8, 0x03, 0x00, 0x02, 0x42, 0x8b, 0x14, 0x00, 0x83, 0xfa, 0xff, 0x74, 0x65, 0x48, 0x8b, 0x01, 0x49, 0x89, 0xc0, 0x49]),
];
fn relative_target(at:usize,b:&[u8;12])->Option<usize>{
    if b[0]!=0xe9||b[5..]!=[0xcc;7]{return None}
    let target=(at as i64).checked_add(5)?.checked_add(i32::from_le_bytes(b[1..5].try_into().ok()?)as i64)?;
    usize::try_from(target).ok()
}
fn indirect_target(b:&[u8;14])->Option<usize>{
    if b[..6]!=[0xff,0x25,0,0,0,0]{return None}
    usize::try_from(u64::from_le_bytes(b[6..14].try_into().ok()?)).ok()
}
fn lmb_native_lock_ok()->bool {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW,GetProcAddress};
    let base=BASE.load(Relaxed);
    if !crate::lmb_native_image(base){return false;}
    let mut entry=[0u8;5];
    let mut stub=[0u8;6];
    if !mem::bytes(base+0x4b40,&mut entry)||entry!=[0xe9,0x8b,0x25,0x0f,0x0b]
       || !mem::bytes(base+0x0b0f70d0,&mut stub)||stub!=[0xff,0x25,0x12,0x71,0xff,0xff]{return false;}
    let wide:Vec<u16>="larp_hal.dll".encode_utf16().chain([0]).collect();
    let hal=unsafe{GetModuleHandleW(wide.as_ptr())};
    if hal.is_null(){return false;}
    let Some(target)=(unsafe{GetProcAddress(hal,b"cut10_hooks_critical_lock_hook_4b40\0".as_ptr())}) else{return false};
    if mem::u64(base+0x0b0ee1e8)!=Some(target as usize as u64){return false;}
    crate::log("LMB 0.9.1 wardrobe: verified Native HAL lock import");
    true
}
fn lmb_lock_ok()->bool{
    if lmb_native_lock_ok(){return true;}
    let pc=at(0x4b40);
    let mut guest=[0;12];if !mem::bytes(pc,&mut guest){return false}
    let Some(stub)=relative_target(pc,&guest)else{return false};
    if stub.abs_diff(pc)>0x10000000{return false}
    let mut raw=[0u8;14];if !mem::bytes(stub,&mut raw){return false}
    let Some(target)=indirect_target(&raw)else{return false};
    let host=unsafe{windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null())} as usize;
    if host==0||mem::u32(host).map(|v|v&0xffff)!=Some(0x5a4d){return false}
    let Some(pe)=mem::u32(host+0x3c).filter(|n|*n<0x10000).map(|n|host+n as usize)else{return false};
    if mem::u32(pe)!=Some(0x4550){return false}
    let Some(stamp)=mem::u32(pe+8)else{return false};
    let Some(size)=mem::u32(pe+0x50)else{return false};
    let Some((_,_,rva,want))=HOST_LOCKS.iter().find(|(s,z,r,_)|*s==stamp&&*z==size&&host.checked_add(*r)==Some(target))else{return false};
    let mut code=[0;80];if !mem::bytes(target,&mut code)||code!=*want{return false}
    crate::log(&format!("LMB wardrobe: verified lock redirect to host+{rva:#x}"));
    true
}

const MANDY_KEY:u64=0x95460bfdb3907738;
static PRECHECK: AtomicBool = AtomicBool::new(false);
pub(super) fn scene_precheck_ready()->bool{PRECHECK.load(Relaxed)}
static ENABLED: AtomicBool = AtomicBool::new(false);
static FRAME_BACKEND: AtomicBool = AtomicBool::new(false);
pub(super) fn frame_backend()->bool{FRAME_BACKEND.load(std::sync::atomic::Ordering::Acquire)}
#[cfg(all(feature="bodymix",not(test)))]
pub(super) fn enable_frame()->bool{
    if !enable(){return false;}
    FRAME_BACKEND.store(true,std::sync::atomic::Ordering::Release);
    true
}
static REPLAY: AtomicUsize = AtomicUsize::new(0);
// ADD_PIECE is hooked by BodyMix itself. Validate its original bytes before
// installing the hook, rather than mistaking the installed hook for an unknown build.
fn check(skip_add:bool)->bool{
    BASE.load(Relaxed)!=0 && ROUTINES.iter().all(|(r,want)|{
        if skip_add && *r==0x01d8e120{return true}
        let mut b=[0;8];
        let ok=(mem::bytes(at(*r),&mut b)&&b==*want)||(*r==0x4b40&&lmb_lock_ok());
        if !ok{crate::log(&format!("LMB wardrobe routine check failed at {r:#x}"));}
        ok
    })
}
pub(super) fn before_hooks(){PRECHECK.store(check(false),Relaxed);}
pub(super) fn enable()->bool{
    let ok=PRECHECK.load(Relaxed)&&check(true);
    ENABLED.store(ok,Relaxed);ok
}
pub(super) fn is_replay(ped:u64,appearance:u64)->bool {
    // DRESS copies the 12-byte descriptor to its stack before the hooked
    // game routine; compare the bytes, not just the address.
    let ptr=REPLAY.load(Relaxed);
    if ptr==0||ped==0||ped!=local_player()||appearance==0{return false}
    let(mut got,mut want)=([0u8;12],[0u8;12]);
    mem::bytes(appearance as usize,&mut got)&&mem::bytes(ptr,&mut want)&&got==want
}
fn normalize(mut p:Pieces)->Option<Pieces>{
    if !(16..=128).contains(&p.len()) || p.iter().any(|x| x.0==0||x.1==0){return None}
    p.sort_unstable(); if p.windows(2).any(|w| w[0]==w[1]) {return None} Some(p)
}
fn valid(key:u64,p:&Pieces)->bool {
    if native_wardrobe::active(&LEADS[0])&&native_wardrobe::valid(key,p){return true}
    if key==VICKI_KEY { VICKI_CORE.lock().is_ok_and(|core|vicki_complete(&core,p)||vicki_style(&core,p)) }
    else { key==MANDY_KEY && (mandy_complete(p)||mandy_preview(p)) }
}
fn checksum(b:&[u8])->u64 {
    b.iter().fold(14695981039346656037u64,|h,&x|(h^u64::from(x)).wrapping_mul(1099511628211))
}
fn encode(key:u64,look:usize,parts:&Pieces)->Vec<u8>{
    let mut b=b"BMLMB269".to_vec();
    for x in [key,look as u64,parts.len() as u64]{b.extend(x.to_le_bytes());}
    for &(a,v) in parts{b.extend(a.to_le_bytes());b.extend(v.to_le_bytes());}
    b.extend(checksum(&b).to_le_bytes());b
}
fn decode(b:&[u8],key:u64,look:usize)->Option<Pieces>{
    let word=|i:usize| Some(u64::from_le_bytes(b.get(i..i+8)?.try_into().ok()?));
    if b.get(..8)?!=b"BMLMB269"||word(8)?!=key||word(16)?!=look as u64{return None}
    let n=usize::try_from(word(24)?).ok()?;
    if !(16..=128).contains(&n)||b.len()!=40+n*8||word(b.len()-8)?!=checksum(&b[..b.len()-8]){return None}
    normalize((0..n).map(|i|{let x=word(32+i*8).unwrap();(x as u32,(x>>32)as u32)}).collect())
}
// Import the previous full-SDK record only if every original asset key is present and its
// checksum and model/preset match. Its component and variant are the first two key words.
fn import_keys(b:&[u8],key:u64,look:usize)->Option<Pieces>{
    let w=|i:usize|Some(u64::from_le_bytes(b.get(i..i+8)?.try_into().ok()?));
    let d=|i:usize|Some(u32::from_le_bytes(b.get(i..i+4)?.try_into().ok()?));
    if b.len()!=3112||w(0)?!=0x314b4f4f4c584d42||w(8)?!=key||w(16)?!=look as u64||w(3104)?!=checksum(&b[..3104]){return None}
    let n=usize::try_from(w(24)?).ok()?;
    if !(16..=128).contains(&n){return None}
    let mut p=vec![];
    for i in 0..n{let at=32+i*24;let item=d(at)?;if d(at+20)?!=1||item!=d(at+8)?||b[at+19]!=255{return None}
        p.push((item,d(at+12)?));}
    normalize(p)
}
fn path(key:u64,look:usize,prev:bool,legacy:bool)->Option<PathBuf>{
    let folder=crate::SELF_PATH.get()?.parent()?.join(if legacy{"BodyMixLooks"}else{"BodyMixCompatLooks"});
    let name=if key==MANDY_KEY{"Mandy"}else{"Vicki"};
    Some(folder.join(format!("{name}-{look}.{}",if prev{"previous"}else{"current"})))
}
fn load(key:u64,look:usize,prev:bool)->Option<Pieces>{
    let p=path(key,look,prev,false)?;
    let parts=if p.exists(){decode(&std::fs::read(p).ok()?,key,look)?}
        else {import_keys(&std::fs::read(path(key,look,prev,true)?).ok()?,key,look)?};
    valid(key,&parts).then_some(parts)
}
fn save(key:u64,look:usize,prev:bool,p:&Pieces)->bool{
    let Some(dest)=path(key,look,prev,false)else{return false};
    let tmp=dest.with_extension(format!("{}.tmp",std::process::id()));
    let result=(|| -> std::io::Result<()>{
        use std::io::Write;
        std::fs::create_dir_all(dest.parent().unwrap())?;
        let mut f=std::fs::File::create(&tmp)?;f.write_all(&encode(key,look,p))?;f.sync_all()?;drop(f);
        std::fs::rename(&tmp,&dest)
    })();
    if result.is_err(){let _=std::fs::remove_file(&tmp);} result.is_ok()
}
fn safe_player(key:u64)->Option<u64>{
    if key==0||wardrobe_model()!=key||live_target()!=key{return None}
    let l=&LEADS[0]; let ped=local_player();
    if ped==0||mem::u64(ped as usize+0x20)!=Some(l.other_record.load(Relaxed)as u64){return None}
    Some(ped)
}
// The game's own whole-outfit copy wrapper (mode 2), as called by
// VI_COPY_PED_OUTFIT_TO_COLLECTION; its exact prologue is checked at startup.
fn complete_items(state:u32)->Option<Pieces>{
    let c=composer();
    unsafe{(c.lock)(c.the_lock);}
    let entry=unsafe{(c.entry_of)(state)} as usize;
    let items=(||{
        if entry<0x10000{return None}
        let n=mem::u32(entry+0x4c)? as usize;
        if !(16..=128).contains(&n){return None}
        let items=state_items(entry);
        if items.len()!=n{return None}
        normalize(items)
    })();
    unsafe{(c.unlock)(c.the_lock);}
    items
}
fn capture(ped:u64)->Option<Pieces>{
    let c=composer();let mut state=0;let mut reused=0;
    unsafe{(c.lock)(c.the_lock);(c.alloc)(&mut state,&mut reused,1);(c.unlock)(c.the_lock);}
    if state==0||state&0xffff==0xffff{return None}
    let copy:unsafe extern "C" fn(u64,u32)->u8=unsafe{std::mem::transmute(at(0x01ad8a60))};
    let ok=unsafe{copy(ped,state)} != 0;
    let items=if ok{complete_items(state)}else{None};
    unsafe{(c.release)(state);}
    items
}
struct Made {epoch:u64,key:u64,parts:Pieces,look:Box<Sixteen>,_state:u32}
static MADE:Mutex<Vec<Made>>=Mutex::new(Vec::new());
// Build the same kind of composed look as base_skin(). Keep the game state and descriptor
// alive: the outfit loader can finish asynchronously. Never reuse a state across epochs.
fn prepare_appearance(key:u64,ped:u64,epoch:u64,parts:&Pieces)->Option<usize>{
    if safe_player(key)!=Some(ped)||!valid(key,parts){return None}
    let mut made=MADE.try_lock().ok()?;
    let index=made.iter().position(|x|x.epoch==epoch&&x.key==key&&x.parts==*parts);
    let idx=if let Some(i)=index{i}else{
        if made.len()>=32{return None}
        let c=composer();let mut out=Box::new(Sixteen([0;16]));let place=Sixteen([0;16]);let blocks=[[0u8;32];2];
        let (mut state,mut reused)=(0u32,0u8);
        let mut ok=false;
        unsafe{
            (c.lock)(c.the_lock);(c.alloc)(&mut state,&mut reused,1);
            if state!=0&&state&0xffff!=0xffff{
                (c.clear)(state);
                for &(a,b) in parts {let pair=[a,b];(c.add)(pair.as_ptr(),state,0,0);}
                let entry=(c.entry_of)(state) as usize;
                if entry>=0x10000&&normalize(state_items(entry)).as_ref()==Some(parts) {
                    let tag=(checksum(&encode(key,0,parts)) as u32)|1;
                    if mem::u32(entry+4)==Some(0){let _=mem::write_u32(entry+4,tag);}
                    (c.recompute)(entry as u64);
                    (c.make)(out.0.as_mut_ptr(),entry as u64,1,place.0.as_ptr(),blocks[0].as_ptr(),blocks[1].as_ptr());
                    ok=out.0[..8]!=[0;8];
                }
                if !ok{(c.clear)(state);(c.release)(state);}
            }
            (c.unlock)(c.the_lock);
        }
        if !ok{log("composer refused or dropped appearance pairs");return None}
        made.push(Made{epoch,key,parts:parts.clone(),look:out,_state:state});made.len()-1
    };
    Some(made[idx].look.0.as_ptr()as usize)
}
fn dress_exact(key:u64,ped:u64,epoch:u64,ptr:usize,what:&str)->bool{
    if safe_player(key)!=Some(ped)||WARDROBE_BUILD.load(Relaxed)as u64!=epoch{return false}
    REPLAY.store(ptr,Relaxed);
    let good=LEADS[0].dress_player(ptr,what);
    REPLAY.store(0,Relaxed);
    good
}
fn apply(key:u64,ped:u64,epoch:u64,parts:&Pieces)->bool{
    let Some(ptr)=prepare_appearance(key,ped,epoch,parts)else{return false};
    dress_exact(key,ped,epoch,ptr,"LMB last known good")
}

// Explicit user preset transaction. No permanent polling/restore, registry
// writes, NPC rebuild, transform writes or fallback to an unvalidated outfit.
const PRESET_DEADLINE:Duration=Duration::from_secs(10);
const PRESET_RETRY:Duration=Duration::from_millis(800);
const PRESET_TRIES:u8=3;
struct PresetRequest {
    key:u64,index:usize,epoch:u64,until:Instant,next:Instant,
    ped:u64,before:Option<Pieces>,expected:Option<Pieces>,ptr:usize,tries:u8,accepted:bool,
}
static PRESET:Mutex<Option<PresetRequest>>=Mutex::new(None);
fn preset_log(s:&str){crate::log(&format!("BodyMix 2.7.8.8 Live Preset: {s}"));}
pub(super) fn queue_preset(key:u64,index:usize){
    let now=Instant::now();
    if let Ok(mut pending)=PRESET.try_lock(){
        *pending=Some(PresetRequest{key,index,epoch:WARDROBE_BUILD.load(Relaxed)as u64,
            until:now+PRESET_DEADLINE,next:now,ped:0,before:None,expected:None,ptr:0,tries:0,accepted:false});
        preset_log(&format!("queued model={key:016x} preset={index}; native wardrobe remains on"));
    }
}
fn preset_matches(q:&PresetRequest,key:u64,index:usize,epoch:u64,now:Instant)->bool{
    q.key==key&&q.index==index&&q.epoch==epoch&&now<q.until
}
fn preset_pending()->bool{PRESET.try_lock().is_ok_and(|q|q.is_some())}
pub(super) fn preset_tick(){
    if !cfg!(feature="bodymix")||scene_wardrobe::special_active(){return}
    let Ok(mut pending)=PRESET.try_lock()else{return};
    let Some(mut q)=pending.take()else{return};
    let now=Instant::now();
    if !preset_matches(&q,settings::character(0).key,settings::look(0),WARDROBE_BUILD.load(Relaxed)as u64,now)
        ||!settings::native_wardrobe()||settings::wardrobe(0)==Wardrobe::Off||settings::restore(){
        preset_log(&format!("expired or superseded preset={}; no recovery write",q.index));return
    }
    if !scene_wardrobe::catalogue_ready(){
        preset_log("unsupported composer; game appearance left unchanged");return
    }
    let Some(ped)=safe_player(q.key)else{*pending=Some(q);return};
    if q.ped!=0&&q.ped!=ped{preset_log("player changed; request cancelled");return}
    if now<q.next{*pending=Some(q);return}
    q.next=now+PRESET_RETRY;
    if q.expected.is_none(){
        let lead=&LEADS[0];
        // Read actual worn parts, not a descriptor chosen by the menu.
        let Some(current)=capture(ped).filter(|p|valid(q.key,p))else{*pending=Some(q);return};
        let Some(preset)=lead.wearing_pieces.try_lock().ok().and_then(|p|normalize(p.clone()))else{*pending=Some(q);return};
        let Some(expected)=native_wardrobe::preset_with_tattoos(q.key,&preset,&current).and_then(normalize)else{*pending=Some(q);return};
        q.ped=ped;
        q.before=Some(current);
        q.expected=Some(expected);
        preset_log(&format!("validated preset={} and current tattoo variants",q.index));
    }
    let expected=q.expected.as_ref().unwrap();
    // Only a real player copy/readback can report success.
    let Some(actual)=capture(ped).filter(|p|valid(q.key,p))else{*pending=Some(q);return};
    if &actual==expected{
        scene_wardrobe::observe_player(&LEADS[0],expected);
        wardrobe_event(q.key,3);
        preset_log(&format!("verified model={:016x} preset={} pairs={} attempts={}; native wardrobe retained",q.key,q.index,expected.len(),q.tries));return
    }
    // A native change while streaming supersedes an explicit preset which has
    // not yet been taken. Do not overwrite a shop purchase or story change.
    if !q.accepted&&q.before.as_ref()!=Some(&actual){
        preset_log("native appearance changed during preparation; request cancelled");return
    }
    if q.ptr==0{
        let Some(ptr)=prepare_appearance(q.key,ped,q.epoch,expected)else{*pending=Some(q);return};
        q.ptr=ptr;
        // Unlike the old Lucia-model-only request, stream the immutable
        // composed outfit for the actual Mandy/Vicki model.
        ask_files(LEADS[0].other_number.load(Relaxed)as u32,ptr);
        preset_log(&format!("preloaded preset={} for own model",q.index));
        *pending=Some(q);return
    }
    // Once accepted, wait for readback; do not repeatedly overwrite a new
    // shop selection. A refused request may be retried up to PRESET_TRIES.
    if q.accepted{*pending=Some(q);return}
    if q.tries>=PRESET_TRIES{
        preset_log(&format!("preset={} refused after {} attempts; not verified",q.index,q.tries));return
    }
    if !scene_wardrobe::loaded(q.ptr){*pending=Some(q);return}
    q.tries+=1;
    q.accepted=dress_exact(q.key,ped,q.epoch,q.ptr,"BodyMix live preset");
    preset_log(&format!("preset={} attempt={} accepted={}",q.index,q.tries,q.accepted));
    *pending=Some(q);
}
#[test]
fn preset_scope_rejects_stale_selection_epoch_and_timeout(){
    let now=Instant::now();
    let q=PresetRequest{key:MANDY_KEY,index:4,epoch:8,until:now+PRESET_DEADLINE,next:now,
        ped:0,before:None,expected:None,ptr:0,tries:0,accepted:false};
    assert!(preset_matches(&q,MANDY_KEY,4,8,now));
    assert!(!preset_matches(&q,VICKI_KEY,4,8,now));
    assert!(!preset_matches(&q,MANDY_KEY,5,8,now));
    assert!(!preset_matches(&q,MANDY_KEY,4,9,now));
    assert!(!preset_matches(&q,MANDY_KEY,4,8,q.until));
}
// The registry already exposes the slot of each component. The slot table's
// flag partitions BASE/body-side pieces from clothing-side pieces. Do not infer
// the category from a component hash or union two outfits blindly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slot { id:u32, body:bool }
fn slots_for(parts:&[&Pieces])->Option<std::collections::BTreeMap<u32,Slot>> {
    let mut head=[0u8;16];
    if !mem::bytes(at(0x65fb0),&mut head)
        || head!=[0x0f,0xb6,0xc1,0x48,0x8d,0x0c,0x40,0xc1,0xe1,0x04,0x48,0x03,0x0d,0xff,0x06,0xaf] {
        return None
    }
    let rows=mem::u64(at(0x0ab567f8))? as usize;
    let count=(mem::u32(at(0x0ab56800))?&0xffff) as usize;
    if rows<0x10000 || !(1..=400).contains(&count){return None}
    let mut flags=std::collections::BTreeMap::new();
    for i in 0..count{
        let row=rows.checked_add(i*0x28)?;
        let id=mem::u32(row)?;
        let flag=mem::u8(row+0x20)?;
        if id==0 || flags.insert(id,flag!=0).is_some(){return None}
    }
    let mut map=std::collections::BTreeMap::new();
    for &p in parts {
        for &(id,_) in p {
            if map.contains_key(&id){continue}
            if let Some(slot)=crate::registry::slot_of(id) {
                if let Some(&body)=flags.get(&slot){map.insert(id,Slot{id:slot,body});}
            }
        }
    }
    Some(map)
}
pub(super) fn clothing_mask(p:&Pieces,slot:impl Fn(u32)->Option<u32>)->u8{
    p.iter().fold(0,|mask,&(id,_)|mask|match slot(id){
        Some(0x1B3E549C|0xD0C4E8D3|0xC4F25EB5|0xB7174333|0x2530336D|0x1D36A415|
        0x3F50F104|0xCDC8E407|0xC18815D6|0x690FFEE0|0x2CAA4535|0x332E92D8|
        0x70D4BE6A|0x0818A780|0x7C3C43E7|0xB82D0DBA|0xAD664D61|0x53D302D9|
        0xE06D30CE|0xECE2D351|0x9DEBFCC2|0x485EE834|0x52B16A2E|0x995B4F19|
        0xAC641C9A|0x69BE105F|0x58FED40C)=>1,
        Some(0x1D4C528A|0xC9A23663|0xAED56539|0x917311A8|0x49C12CE0|0xF5D208E9|
        0xA0E3AB7F|0xDAB87ACE|0xFC364CF7)=>2,
        Some(0xE067789F|0xF6DA9DB6|0x98647411|0x596DBAB8|0xF6D4976D|
        0x1FA32872|0x12E116B2|0xDBF778A1)=>3,
        _=>0
    })
}
fn known_loses_clothes(old:&Pieces,new:&Pieces)->bool{ slots_for(&[old,new]).is_some_and(|slots|loses_clothes(old,new,|id|slots.get(&id).map(|s|s.id))) }
fn loses_clothes(old:&Pieces,new:&Pieces,slot:impl Fn(u32)->Option<u32>)->bool{
    clothing_mask(old,&slot)&!clothing_mask(new,&slot)!=0
}
#[test]
fn clothing_guard_rejects_stripped_accepts_dress(){
    let old=vec![(1,0),(2,0)];
    let stripped=vec![(3,0)];
    let dress=vec![(4,0)];
    let slot=|id|match id{1=>Some(0x3F50F104),2=>Some(0x917311A8),3=>Some(0x768BC00A),4=>Some(0xE067789F),_=>None};
    assert!(loses_clothes(&old,&stripped,slot));
    assert!(!loses_clothes(&old,&dress,slot));
}
#[derive(Debug,PartialEq,Eq)]
enum Delta { Accept, Merge(Pieces,&'static str), Protect(&'static str) }
// Classify only changed slots; unchanged opaque components are preserved.
// When both sides change, one side must demonstrably be resetting to its
// preset defaults before we can conclude the other side was the intended edit.
fn increment(old:&Pieces,new:&Pieces,preset:&Pieces,slot:impl Fn(u32)->Option<Slot>)->Delta{
    let mut changed=std::collections::BTreeMap::new();
    for &(id,v) in old.iter().filter(|p|!new.contains(p)).chain(new.iter().filter(|p|!old.contains(p))){
        let Some(s)=slot(id)else{return Delta::Protect("unknown changed component slot")};
        let _=v;
        changed.insert(s.id,s.body);
    }
    let body=changed.values().any(|&v|v);
    let clothes=changed.values().any(|&v|!v);
    if !body||!clothes {return Delta::Accept}
    if preset.is_empty(){return Delta::Protect("no verified preset baseline")}
    // Compare only the slots which changed. Empty groups are significant
    // (e.g. removing an accessory or a default makeup layer).
    let in_slot=|p:&Pieces,id:u32|->Pieces{
        p.iter().filter(|x|slot(x.0).is_some_and(|s|s.id==id)).copied().collect()
    };
    let default_side=|b:bool|changed.iter().filter(|(_,v)|**v==b)
        .all(|(&id,_)|in_slot(new,id)==in_slot(preset,id));
    // A default comparison cannot be trusted if any preset component lacks a slot.
    if preset.iter().any(|p|slot(p.0).is_none()){return Delta::Protect("unclassified preset component")}
    let preserve_body=match (default_side(true),default_side(false)){
        (true,false)=>true,
        (false,true)=>false,
        _=>return Delta::Protect("ambiguous cross-category change"),
    };
    let mut merged=Vec::new();
    for &pair in old{
        match slot(pair.0){
            Some(s) if s.body==preserve_body=>merged.push(pair),
            None if new.contains(&pair)=>merged.push(pair),
            _=>(),
        }
    }
    for &pair in new{
        if slot(pair.0).is_some_and(|s|s.body!=preserve_body){merged.push(pair);}
    }
    match normalize(merged){
        Some(p)=>Delta::Merge(p,if preserve_body{"clothing edit; preserved body/style slots"}else{"body/style edit; preserved clothing slots"}),
        None=>Delta::Protect("merged appearance invalid"),
    }
}

#[derive(Default)]
struct Tracker{
    key:u64,look:usize,epoch:u64,ped:u64,events:u64,
    current:Option<Pieces>,previous:Option<Pieces>,
    pending:bool,manual:bool,tries:u8,blocked:bool,
    next:Option<Instant>,quiet:Option<Instant>,candidate:Option<Pieces>,same: u8,
    accepted:bool,native:bool,
    merged:Option<Pieces>,
    invalid_reads:u16,
}
static TRACK:Mutex<Option<Tracker>>=Mutex::new(None);
fn log(s:&str){crate::log(&format!("BodyMix Lite 2.7.8.7 LMB wardrobe: {s}"));}
pub(super) fn tick(){
    if !ENABLED.load(Relaxed)||preset_pending()||scene_wardrobe::special_active(){return}
    let key=wardrobe_model();let Some(ped)=safe_player(key)else{return};
    let native=settings::native_wardrobe();let now=Instant::now();let look=settings::look(0);let epoch=WARDROBE_BUILD.load(Relaxed)as u64;let events=style_events(key==VICKI_KEY);
    let Ok(mut guard)=TRACK.try_lock()else{return};let t=guard.get_or_insert_with(Tracker::default);
    if t.key!=key||t.look!=look||t.ped!=ped||t.epoch!=epoch||t.native!=native{
        if t.manual { crate::live_swap::compat_restore_status(4); }
        *t=Tracker{key,look,epoch,ped,events,native,current:load(key,look,false),previous:load(key,look,true),
            next:Some(now+Duration::from_secs(4)),..Tracker::default()};
        if t.current.is_none(){t.current=t.previous.clone();}
        t.pending=!native&&t.current.is_some();
        if let Some(p)=t.current.as_ref(){log(&format!("saved appearance available (native mode keeps game look): model={key:016x} preset={look} pairs={} checksum={:016x}",p.len(),checksum(&encode(key,look,p))));}
        else{log("no saved appearance; waiting for stable player");}
    }
    let changed=t.events^events;t.events=events;
    // Do not replay an obsolete merge while the user is trying another item.
    if changed!=0 && t.merged.take().is_some() {
        t.pending=false;t.tries=0;t.candidate=None;t.same=0;
        log("new wardrobe event superseded unverified merge; snapshot protected");
    }
    if changed&0xfffffffc!=0{t.quiet=Some(now+Duration::from_secs(8));t.candidate=None;t.same=0;}
    if changed>>32!=0{
        match events&3{
            2=>{if !native&&t.current.is_some()&&!t.pending&&!t.blocked{t.pending=true;t.manual=false;t.tries=0;t.blocked=false;t.accepted=false;}},
            3=>{if !t.pending{t.accepted=true;t.blocked=false;t.candidate=None;t.same=0;}},
            _=>{}
        }
    }
    if crate::live_swap::request_event(16)==key {
        if (if native{t.current.is_some()}else{t.previous.is_some()}) && !t.manual {
            t.merged=None;t.pending=true;t.manual=true;t.tries=0;t.blocked=false;t.candidate=None;t.same=0;
            crate::live_swap::compat_restore_status(2);
            log("manual restore queued");
        } else if !t.manual { crate::live_swap::compat_restore_status(4); log("no previous verified appearance"); }
    }
    if t.quiet.is_some_and(|x|now<x)||t.next.is_some_and(|x|now<x)||t.blocked{return}
    if native&&!t.manual&&(events&3)==2{return}
    t.next=Some(now+Duration::from_secs(2));
    let Some(parts)=capture(ped).filter(|p|valid(key,p))else{
        t.invalid_reads=t.invalid_reads.saturating_add(1);
        if t.invalid_reads==1||t.invalid_reads%15==0{log("player appearance read unavailable or incompatible; snapshots unchanged");}
        return
    };
    t.invalid_reads=0;
    if safe_player(key)!=Some(ped)||WARDROBE_BUILD.load(Relaxed)as u64!=epoch||style_events(key==VICKI_KEY)!=events{return}
    // Native mode is a passive backup observer. It does not run the legacy
    // merge/recovery state machine unless the user explicitly requested restore.
    if native&&!t.manual{
        t.pending=false;t.merged=None;t.tries=0;
        if t.current.as_ref()==Some(&parts){t.candidate=None;t.same=0;return}
        if t.candidate.as_ref()==Some(&parts){t.same=t.same.saturating_add(1);}else{t.candidate=Some(parts.clone());t.same=1;}
        if t.same<2{return}
        if t.current.as_ref().is_some_and(|old|known_loses_clothes(old,&parts)){return}
        // Do not replace a useful backup with an unrequested fallback to preset.
        let preset=LEADS[0].wearing_pieces.lock().ok().and_then(|p|normalize(p.clone()));
        if t.current.is_some()&&!t.accepted&&preset.as_ref()==Some(&parts){return}
        save_observed(t,key,look,parts);
        return
    }
    if t.pending{
        let wanted=if t.manual{if native{t.current.as_ref()}else{t.previous.as_ref()}}else{t.merged.as_ref().or(t.current.as_ref())};
        let Some(wanted)=wanted else{t.pending=false;return};
        if wanted==&parts{
            // A merged proposal is committed only after actual player readback.
            // Manual restore is idempotent: do not rotate the rejected look
            // into "previous", otherwise repeated Right re-applies it.
            let rotated=t.merged.is_some();
            if rotated {
                if let Some(old)=t.current.as_ref(){
                    if !save(key,look,true,old){log("previous write failed; snapshot protected");return}
                }
            }
            if !save(key,look,false,&parts){log("verified but disk write failed");return}
            if rotated {t.previous=t.current.take();}
            if rotated||t.manual { t.current=Some(parts.clone()); }
            if t.manual { crate::live_swap::compat_restore_status(3); }
            t.merged=None;t.pending=false;t.manual=false;t.tries=0;t.accepted=false;
            t.candidate=None;t.same=0;
            log(&format!("{}: model={key:016x} preset={look} pairs={} checksum={:016x}",
                if rotated{"incremental merge verified and saved"}else{"restored and verified by actual player readback"},
                parts.len(),checksum(&encode(key,look,&parts))));return;
        }
        if known_loses_clothes(&parts,wanted){
            if t.manual{crate::live_swap::compat_restore_status(4);}
            t.pending=false;t.manual=false;t.blocked=true;
            log("restore refused: would remove clothing coverage");return;
        }
        if t.tries>=2{
            if t.merged.take().is_some(){
                t.tries=0;log("incremental merge unverified; restoring last known good");return;
            }
            if t.manual { crate::live_swap::compat_restore_status(4);t.manual=false; }
            t.blocked=true;log("restore unverified; keeping saved appearance unchanged");return
        }
        t.tries+=1;
        let missing:Pieces=wanted.iter().filter(|x|!parts.contains(x)).copied().collect();
        let extra:Pieces=parts.iter().filter(|x|!wanted.contains(x)).copied().collect();
        log(&format!("restore attempt {}: expected={} actual={} missing=[{}] extra=[{}]",t.tries,wanted.len(),parts.len(),shown(&missing),shown(&extra)));
        if settings::native_wardrobe()&&!t.manual{t.pending=false;return}
        let ok=apply(key,ped,epoch,wanted);
        t.next=Some(Instant::now()+Duration::from_secs(4));
        log(if ok{"restore requested; awaiting readback"}else{"restore refused"});
        return
    }
    if t.current.as_ref()==Some(&parts){t.candidate=None;t.same=0;t.accepted=false;return}
    if t.candidate.as_ref()==Some(&parts){t.same=t.same.saturating_add(1);}else{t.candidate=Some(parts.clone());t.same=1;}
    if t.same<2{return}
    if t.current.as_ref().is_some_and(|old|known_loses_clothes(old,&parts)){
        if !native{t.pending=true;t.tries=0;t.merged=None;log("snapshot refused: clothing coverage lost; recovery queued");}return;
    }
    // Never overwrite a known good look with an unsolicited preset reset.
    let preset=LEADS[0].wearing_pieces.lock().ok().and_then(|p|normalize(p.clone()));
    if t.current.is_some()&&!t.accepted&&preset.as_ref()==Some(&parts){if !native{t.pending=true;t.tries=0;}return}
    if !native { if let Some(old)=t.current.as_ref(){
        let baseline=preset.unwrap_or_default();
        let decision=if let Some(slots)=slots_for(&[old,&parts,&baseline]){
            let changes=old.iter().filter(|p|!parts.contains(p)).chain(parts.iter().filter(|p|!old.contains(p)))
                .map(|p|format!("{:08x}:{:08x}={}",p.0,p.1,slots.get(&p.0)
                    .map(|s|format!("{:08x}/{}",s.id,if s.body{"body"}else{"clothes"})).unwrap_or("unknown".into())))
                .collect::<Vec<_>>().join(" ");
            log(&format!("incremental changed slots: {changes}"));
            increment(old,&parts,&baseline,|id|slots.get(&id).copied())
        }else{Delta::Protect("slot registry unavailable")};
        match decision{
            Delta::Accept=>(),
            Delta::Merge(p,reason) if valid(key,&p)=>{
                log(&format!("incremental merge queued: {reason}; pairs={}",p.len()));
                t.merged=Some(p);t.pending=true;t.tries=0;t.candidate=None;t.same=0;return
            }
            other=>{
                log(&format!("incremental update refused: {other:?}; restoring last known good"));
                t.pending=true;t.tries=0;t.candidate=None;t.same=0;return
            }
        }
    }
    }
    save_observed(t,key,look,parts);
}
fn save_observed(t:&mut Tracker,key:u64,look:usize,parts:Pieces){
    if let Some(old)=t.current.as_ref(){if !save(key,look,true,old){log("previous write failed; snapshot protected");return}}
    if !save(key,look,false,&parts){log("current write failed; snapshot protected");return}
    t.previous=t.current.take();t.current=Some(parts);t.accepted=false;t.candidate=None;t.same=0;
    if let Some(p)=t.current.as_ref(){log(&format!("captured stable player appearance: model={key:016x} preset={look} pairs={} checksum={:016x}",p.len(),checksum(&encode(key,look,p))));}
}
#[test]
fn compat_record_roundtrip(){
    let p:Pieces=(1..=30).map(|v|(v,0x44e21c90)).collect();let mut b=encode(MANDY_KEY,3,&p);
    assert_eq!(decode(&b,MANDY_KEY,3),Some(p));assert!(decode(&b,VICKI_KEY,3).is_none());
    assert!(decode(&b,MANDY_KEY,4).is_none());b[40]^=1;assert!(decode(&b,MANDY_KEY,3).is_none());
}
#[test]
fn compat_reject_empty_duplicate(){
    assert!(normalize(vec![(1,2);20]).is_none());assert!(normalize(vec![(1,2)]).is_none());
}

#[test]
fn compat_import_legacy_checks_model_and_keys(){
    let mut b=vec![0u8;3112];
    for (i,v) in [0x314b4f4f4c584d42u64,MANDY_KEY,3,26].iter().enumerate(){b[i*8..i*8+8].copy_from_slice(&v.to_le_bytes());}
    for (i,&id) in MANDY_COMMON.iter().enumerate(){
        let o=32+i*24;b[o..o+4].copy_from_slice(&id.to_le_bytes());
        b[o+8..o+12].copy_from_slice(&id.to_le_bytes());
        b[o+12..o+16].copy_from_slice(&0x44e21c90u32.to_le_bytes());
        b[o+19]=255;b[o+20]=1;
    }
    let sum=checksum(&b[..3104]);b[3104..].copy_from_slice(&sum.to_le_bytes());
    assert!(valid(MANDY_KEY,&import_keys(&b,MANDY_KEY,3).unwrap()));
    assert!(import_keys(&b,VICKI_KEY,3).is_none());
    b[52]=0;let sum=checksum(&b[..3104]);b[3104..].copy_from_slice(&sum.to_le_bytes());
    assert!(import_keys(&b,MANDY_KEY,3).is_none());
}
#[test]
#[ignore]
fn compat_actual_darner_seed(){
    let b=std::fs::read(std::env::var("BODYMIX_SEED").unwrap()).unwrap();
    let p=import_keys(&b,MANDY_KEY,3).unwrap();assert!(valid(MANDY_KEY,&p));
    println!("Verified {} imported appearance pairs",p.len());
}

#[test]
fn compat_trampoline_exact_shape(){
    let b=[0xe9,0xfb,0xbc,0xda,0xff,0xcc,0xcc,0xcc,0xcc,0xcc,0xcc,0xcc];
    assert_eq!(relative_target(0x7ffd3d3e4b40,&b),Some(0x7ffd3d190840));
    let mut wrong=b;wrong[5]=0x90;assert!(relative_target(0x7ffd3d3e4b40,&wrong).is_none());
    let mut indirect=[0xff,0x25,0,0,0,0,0,0,0,0,0,0,0,0];
    indirect[6..].copy_from_slice(&0x7ff642b25540u64.to_le_bytes());
    assert_eq!(indirect_target(&indirect),Some(0x7ff642b25540));
    indirect[2]=1;assert!(indirect_target(&indirect).is_none());
}

#[test]
fn incremental_preserves_independent_groups(){
    let mut old:Pieces=(1..=24).map(|i|(i,1)).collect();
    old.extend([(100,7),(101,8),(102,9),(200,2),(201,3)]);
    let old=normalize(old).unwrap();
    let mut preset=old.clone();
    for p in &mut preset{if p.0>=100 {p.1=1;}}
    let classify=|id:u32|Some(Slot{id,body:id<200});
    let mut changed=preset.clone();
    changed.iter_mut().find(|p|p.0==200).unwrap().1=5;
    changed.iter_mut().find(|p|p.0==201).unwrap().1=6;
    let Delta::Merge(out,_) = increment(&old,&changed,&preset,classify) else{panic!("expected clothing merge")};
    assert!(out.contains(&(100,7))&&out.contains(&(101,8))&&out.contains(&(102,9)));
    assert!(out.contains(&(200,5))&&out.contains(&(201,6)));
    assert!(!out.contains(&(100,1))&&!out.contains(&(200,2)));
    let mut beauty=preset.clone();beauty.iter_mut().find(|p|p.0==100).unwrap().1=12;
    let Delta::Merge(out,_) = increment(&old,&beauty,&preset,classify)else{panic!("expected beauty merge")};
    assert!(out.contains(&(100,12))&&out.contains(&(200,2))&&out.contains(&(201,3)));
    assert!(matches!(increment(&old,&preset,&preset,classify),Delta::Protect(_)));
    let mut only=old.clone();only.iter_mut().find(|p|p.0==100).unwrap().1=12;
    assert_eq!(increment(&old,&only,&preset,classify),Delta::Accept);
    assert!(matches!(increment(&old,&only,&preset,|id|if id==100{None}else{classify(id)}),Delta::Protect(_)));
}
#[test]
fn incremental_replaces_different_component_in_same_slot(){
    let mut old:Pieces=(1..=24).map(|i|(i,1)).collect();old.extend([(100,7),(200,2)]);let old=normalize(old).unwrap();
    let mut preset=old.clone();preset.retain(|p|p.0!=100);preset.push((110,1));let preset=normalize(preset).unwrap();
    let mut new=preset.clone();new.retain(|p|p.0!=200);new.push((210,3));let new=normalize(new).unwrap();
    let classify=|id:u32|Some(Slot{id:match id{110=>100,210=>200,_=>id},body:id<200});
    let Delta::Merge(out,_)=increment(&old,&new,&preset,classify)else{panic!("expected replacement")};
    assert!(out.contains(&(100,7))&&out.contains(&(210,3)));
    assert!(!out.contains(&(110,1))&&!out.contains(&(200,2)));
}
