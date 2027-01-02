// SPDX-License-Identifier: GPL-3.0-or-later
//! Optional display-only identity overlay. Adapted from ReCast by Chaneklaus,
//! particularly called.rs and letters.rs; see docs/character-identity.md.
//! Does not access voice packs, wardrobe registries, saves, or ped records.
use crate::{hook::{self, Regs}, identity_data as data, mem, settings};
use std::{collections::HashMap, ffi::CString, sync::{Mutex, atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::{Acquire, Release, Relaxed}}}};

const LOCK: usize = 0x4b40;
const TEXT_LOCK: usize = 0xab4_44b8;
const UNLOCK: usize = 0x4d9_dab0;
const FIND_ENTRY: usize = 0x375_80d0;
const WORDS_OF: usize = 0x375_d280;
const GET_WORDS: usize = 0x375_6770;
const LOCK_BYTES: &[u8] = &[0x41,0x57,0x41,0x56,0x56,0x57,0x55,0x53,0x48,0x83,0xec,0x28];
const UNLOCK_BYTES: &[u8] = &[0x48,0x8b,0x01,0xff,0x49,0x10,0x75];
const FIND_BYTES: &[u8] = &[0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x55,0x53,0x48,0x83,0xec,0x78];
const FIND_REST: &[u8] = &[0xc5,0xf9,0x7f,0x74,0x24,0x60];
const WORDS_BYTES: &[u8] = &[0x56,0x57,0x53,0x48,0x83,0xec,0x40,0x45,0x31,0xc9,0x31,0xf6];

const FIND_PICTURE: usize = 0x4f6_6ac0;
const FIND_PICTURE_BYTES: &[u8] = &[0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x55,0x53];
const LOAD_SITE: usize = 0x196_9bee;
const LOAD: usize = 0x2e_aeb0;
const LOAD_BYTES: &[u8] = &[0x41,0x56,0x56,0x57,0x55,0x53,0x48,0x83,0xec,0x30];
const IS_IN: usize = 0x4e3_ee00;
const IS_IN_BYTES: &[u8] = &[0x48,0x8b,0x05,0xc1,0xd4,0xa8,0x04,0x48,0x85,0xc0];
const NO_HANDLE: u32 = 0x8000_0000;
const LUCIA_PICS: [u64;3] = [0x3a05_722d_58c8_1772, 0x36ee_9397_ef89_c669, 0xa27b_0ebc_09c9_2015];
const JASON_PICS: [u64;2] = [0xafdf_b932_a824_5058, 0xbdf6_b744_566d_3c62];
const SOURCES: [u64;5] = [LUCIA_PICS[0], LUCIA_PICS[1], LUCIA_PICS[2], JASON_PICS[0], JASON_PICS[1]];
const MANDY_PIC: u64 = 0x7027_4b59_cd28_5231;
const VICKI_PIC: u64 = 0x7d68_b243_a5c4_fe94;
const VICKI_PHOTO: u64 = 0x9fa9_6a34_6534_3c0d;
const MAP_SEARCH: usize = 0x01a2_fed0;
const MAP_BYTES: &[u8] = &[0x41,0x56,0x56,0x57,0x55,0x53];
const MAP_DICT: u64 = 0x6d1c_c0f2_d547_99bb;
const MARKERS: [[u32;2];2] = [[0xfe3d_c9b5,0xd5c8_a0cc],[0x3fa6_ded3,0x7fb9_3cf1]];

#[derive(Default,Debug,PartialEq,Eq)]
struct Config { names: bool, phone: bool, map: bool }
fn config(s: &str) -> Config {
    let mut c = Config::default();
    for line in s.lines() {
        let line=line.trim().trim_start_matches('\u{feff}');
        let Some((key,value))=line.split_once('=') else { continue };
        let yes=matches!(value.trim().to_ascii_lowercase().as_str(),"on"|"true"|"1");
        match key.trim().to_ascii_lowercase().as_str() {"names"=>c.names=yes,"phone"=>c.phone=yes,"map"=>c.map=yes,_=>{}}
    }
    c
}
static BASE: AtomicUsize=AtomicUsize::new(0);
static NAMES: AtomicBool=AtomicBool::new(false);
static PHONE: AtomicBool=AtomicBool::new(false);
static MAP: AtomicBool=AtomicBool::new(false);
static LETTERS: [AtomicU32;2]=[const {AtomicU32::new(0)};2];
// Each target list is process-lifetime storage. Publishing one pointer atomically
// selects the same ready key for the loader and for drawing. Zero = pass through.
static PHONE_LISTS: [AtomicUsize;5]=[const {AtomicUsize::new(0)};5];
static LAST_KEYS: Mutex<[u64;2]>=Mutex::new([0,0]);

fn exact(at:usize, expected:&[u8])->bool {
    let mut buf=vec![0;expected.len()];
    mem::bytes(at,&mut buf) && buf==expected
}
fn begins(at:usize,expected:&[u8])->bool {
    let mut b=vec![0;expected.len()];
    mem::bytes(at,&mut b) && (b==expected ||
      b[0]==0xe9 && b[5..].iter().zip(&expected[5..]).all(|(a,e)|a==e || matches!(a,0xcc|0x90)))
}
fn text_layout(base:usize)->bool {
    let mut call=[0u8;5];
    begins(base+LOCK,LOCK_BYTES) && exact(base+UNLOCK,UNLOCK_BYTES)
        && begins(base+WORDS_OF,WORDS_BYTES)
        && mem::bytes(base+WORDS_OF+12,&mut call)
        && hook::is_call_to(&call,base+WORDS_OF+12,base+FIND_ENTRY)
        && exact(base+FIND_ENTRY+FIND_BYTES.len(),FIND_REST)
        && (exact(base+FIND_ENTRY,FIND_BYTES)||exact(base+FIND_ENTRY,&[0xe9])||exact(base+FIND_ENTRY,&[0xff,0x25,0,0,0,0]))
}
pub(crate) fn install(base:usize) {
    let c=crate::SELF_PATH.get().and_then(|p|std::fs::read_to_string(p.with_file_name("bodymix-identity.ini")).ok()).map_or_else(Config::default,|s|config(&s));
    if !c.names && !c.phone && !c.map {
        crate::log("Identity: disabled (optional bodymix-identity.ini; no identity hooks)");
        return;
    }
    if c.names && text_layout(base) {
        NAMES.store(true,Release);
        crate::log("Identity names: ready (verified game text routines)");
    } else if c.names {
        crate::log("Identity names: unsupported text layout; original names retained");
    }
    if c.phone {
        let result=(||{
            if !exact(base+LOAD,LOAD_BYTES)||!exact(base+IS_IN,IS_IN_BYTES) {
                return Err("texture loader signature mismatch".into());
            }
            // Both cooperating hooks are prepared before optional patch application.
            let load=hook::redirect_call(base+LOAD_SITE,base+LOAD,photo_load,false,"Identity phone load")?;
            let find=hook::hook_entry(base+FIND_PICTURE,FIND_PICTURE_BYTES,photo_find,"Identity phone find")?;
            hook::write_live(&[load,find])
        })();
        match result {Ok(())=>{PHONE.store(true,Release);crate::log("Identity phone: ready (loader and lookup verified)");},
            Err(e)=>crate::log(&format!("Identity phone: disabled: {e}"))}
    }
    if c.map {
        match hook::hook_entry(base+MAP_SEARCH,MAP_BYTES,map_find,"Identity map dictionary").and_then(|p|hook::write_live(&[p])) {
            Ok(())=>{MAP.store(true,Release);crate::log("Identity map: ready (native marker dictionary only)");}
            Err(e)=>crate::log(&format!("Identity map: disabled: {e}"))
        }
    }
    BASE.store(base,Release);
}
fn actor_id(id:&str)->&str { if id=="baeluxe" {"baelux"} else {id} }
fn actor(id:&str)->Option<&'static data::Actor> {
    data::ACTORS.iter().find(|a|a.id==actor_id(id))
}
fn current_ids(keys:[u64;2])->[&'static str;2] {
    [0,1].map(|i| {let c=settings::character(i);if keys[i]!=0 && c.key==keys[i] {c.id}else{""}})
}
fn photos(id:&str)->[u64;2] {
    match id {
        "mandy"=>[MANDY_PIC,MANDY_PIC],
        "vicki"=>[VICKI_PIC,VICKI_PHOTO],
        _=>actor(id).map_or([0,0],|a|a.pictures),
    }
}
fn phone_targets(ids:[&str;2])->[u64;5] {
    let [a,b]=photos(ids[0]);let [c,d]=photos(ids[1]);
    [a,if b==0 {a}else{b},if b==0 {a}else{b},c,if d==0 {c}else{d}]
}
fn letter(id:&str)->u32 {
    let id=if id=="baelux" {"baeluxe"}else{id};
    data::LETTERS.iter().find(|(name,_)|*name==id).map_or(0,|(_,v)|*v)
}
fn map_name(dict:u64,name:u32,letters:[u32;2])->u32 {
    if dict!=MAP_DICT {return name;}
    for (i,markers) in MARKERS.iter().enumerate() {
        if markers.contains(&name) && letters[i]!=0 {return letters[i]}
    }
    name
}
unsafe extern "C" fn map_find(regs:*mut Regs) {
    if !MAP.load(Acquire){return}
    let r=unsafe{&mut *regs};
    let new=map_name(r.r8,r.r9 as u32,LETTERS.each_ref().map(|v|v.load(Relaxed)));
    r.r9=(r.r9 & !0xffff_ffff)|u64::from(new);
}
fn phone_list(asked:u64)->usize {
    if !PHONE.load(Acquire){return 0}
    SOURCES.iter().position(|v|*v==asked).map_or(0,|i|PHONE_LISTS[i].load(Acquire))
}
unsafe extern "C" fn photo_find(regs:*mut Regs) {
    let r=unsafe{&mut *regs};
    let list=phone_list(r.rcx);
    if list!=0 {r.rcx=unsafe{(*(list as *const OneKey)).key};}
}
unsafe extern "C" fn photo_load(regs:*mut Regs) {
    if !PHONE.load(Acquire){return}
    let r=unsafe{&mut *regs};
    let list=r.rdx as usize;
    if mem::u32(list.wrapping_add(8))!=Some(1){return}
    let Some(asked)=mem::u64(list).and_then(|p|mem::u64(p as usize)) else{return};
    let given=phone_list(asked);
    if given!=0 {r.rdx=given as u64;}
}
#[repr(C)]
struct OneKey { keys:u64, count:u32, key:u64 }
struct Retained { handle:u32, list:usize, was_ready:bool }
#[derive(Default)]
struct Pics { all:HashMap<u64,Retained>, tick:u64, targets:[u64;5] }
static PICS: Mutex<Option<Pics>>=Mutex::new(None);
impl Pics {
    unsafe fn ready(&mut self,base:usize,key:u64,retry:bool)->Option<usize> {
        if key==0{return None}
        if !self.all.contains_key(&key) {
            // Prevent unlimited held texture handles in long character browsing sessions.
            if self.all.len()>=64{return None}
            let o=Box::leak(Box::new(OneKey{keys:0,count:1,key}));
            o.keys=(&o.key as *const u64) as u64;
            self.all.insert(key,Retained{handle:NO_HANDLE,list:o as *const OneKey as usize,was_ready:false});
        }
        let p=self.all.get_mut(&key)?;
        let is_in:unsafe extern "win64" fn(u32)->u8=unsafe{std::mem::transmute(base+IS_IN)};
        if p.handle!=NO_HANDLE && unsafe{is_in(p.handle)}!=0 {p.was_ready=true;return Some(p.list)}
        if p.was_ready {p.was_ready=false;p.handle=NO_HANDLE;}
        // Request only initially or when known no handle was returned; a valid,
        // pending handle is kept, not repeatedly leaked while loading.
        if retry && p.handle==NO_HANDLE {
            let load:unsafe extern "win64" fn(*mut u32,*const OneKey,u8,u8,u8)->usize=unsafe{std::mem::transmute(base+LOAD)};
            unsafe{load(&mut p.handle,p.list as *const OneKey,3,6,0)};
        }
        if p.handle!=NO_HANDLE && unsafe{is_in(p.handle)}!=0 {p.was_ready=true;Some(p.list)}else{None}
    }
    unsafe fn frame(&mut self,base:usize,ids:[&str;2]) {
        let planned=phone_targets(ids);
        let changed=planned!=self.targets;
        self.tick=self.tick.wrapping_add(1);
        if changed {
            self.targets=planned;
            for p in &PHONE_LISTS {p.store(0,Release);}
        }
        if !changed && self.tick%32!=0{return}
        for (i,target) in planned.into_iter().enumerate() {
            let ptr=if target!=0 && target!=SOURCES[i] {
                let original=unsafe{self.ready(base,SOURCES[i],true)};
                let new=unsafe{self.ready(base,target,true)};
                if original.is_some(){new.unwrap_or(0)}else{0}
            }else{0};
            PHONE_LISTS[i].store(ptr,Release);
        }
    }
}

// A strictly display-only substitution. All matches are found in the original
// string, so selecting two different leads cannot cascade substitutions.
// Latin/Cyrillic names and short nicknames must be whole words;
// CJK full names can occur immediately adjacent to prose. Format tags are skipped.
fn rename(text:&str,replacements:&[(&str,&str)])->Option<String> {
    if text.contains("~sl:") {return None}
    let mut out=String::with_capacity(text.len()+8);
    for (i,part) in text.split('~').enumerate() {
        if i>0 {out.push('~');}
        if i%2==1 {out.push_str(part);continue}
        let mut spans:Vec<(usize,usize,String)>=Vec::new();
        for &(from,to) in replacements {
            if from.is_empty() || to.is_empty() || from==to {continue}
            let forms=[(from.to_string(),to.to_string()),(from.to_uppercase(),to.to_uppercase()),(from.to_lowercase(),to.to_lowercase())];
            for (src,dest) in forms {
                let latin=src.chars().all(|c|c<'\u{500}');
                for (at,_) in part.match_indices(&src) {
                    let end=at+src.len();
                    let before=part[..at].chars().next_back();
                    let after=part[end..].chars().next();
                    let word=|c:Option<char>|c.is_some_and(|x|x.is_alphanumeric()||x=='_');
                    if latin && (word(before)||word(after)) || before==Some('ガ') {continue}
                    spans.push((at,end,dest.clone()));
                }
            }
        }
        spans.sort_by_key(|(a,b,_)|(*a,std::cmp::Reverse(*b)));
        let mut done=0;
        for (a,b,to) in spans {if a>=done {out.push_str(&part[done..a]);out.push_str(&to);done=b;}}
        out.push_str(&part[done..]);
    }
    (out!=text).then_some(out)
}
fn short_lucia(lucia:&str)->&str {
    match lucia {"Лусия"=>"Лу","ルシア"=>"ルー","루시아"=>"루","露西亞"=>"小露","露西娅"=>"露",_=>"Lu"}
}
fn locale_name(a:&data::Actor,lucia:&str)->String {
    data::LUCIA_LOCALES.iter().position(|s|*s==lucia).map_or_else(||if lucia=="Lucía"{a.spanish.to_string()}else{a.name.to_string()},|i|a.elsewhere[i].to_string())
}
fn localized_jason(lucia:&str)->&str {
    data::LUCIA_LOCALES.iter().position(|s|*s==lucia).map_or("Jason",|i|data::JASON_LOCALES[i])
}
fn read_words(addr:usize)->Option<String> {
    let mut bytes=Vec::new();let mut at=addr;
    while bytes.len()<4096 {
        let mut part=[0u8;256];
        let n=(0x1000-at%0x1000).min(256).min(4096-bytes.len());
        if !mem::bytes(at,&mut part[..n]){return None}
        if let Some(z)=part[..n].iter().position(|v|*v==0){bytes.extend_from_slice(&part[..z]);return String::from_utf8(bytes).ok()}
        bytes.extend_from_slice(&part[..n]);at=at.checked_add(n)?;
    }
    None
}
unsafe fn entry(base:usize,label:u32)->Option<usize> {
    let find:unsafe extern "win64" fn(*mut u64,u32,u8,u64)->usize=unsafe{std::mem::transmute(base+FIND_ENTRY)};
    let mut from=0xffff_ffff_0000_0000;
    let found=unsafe{find(&mut from,label,1,0)};
    if found==0{return None}
    (mem::u64((mem::u64(found)? as usize).checked_add(8)?)?==(base+GET_WORDS) as u64).then_some(found)
}
fn write_ptr(addr:usize,p:usize)->bool {
    let mut done=0usize;
    unsafe{windows_sys::Win32::System::Diagnostics::Debug::WriteProcessMemory(
       windows_sys::Win32::System::Threading::GetCurrentProcess(),addr as *mut _,std::ptr::addr_of!(p).cast(),8,&mut done)!=0 && done==8}
}
struct Put { entry:usize, original:usize, ours:usize, text:String }
#[derive(Default)]
struct Texts {
    puts:HashMap<u32,Put>,
    strings:HashMap<String,usize>,
    labels:Vec<u32>, at:usize, changed:usize, reported:Option<([u64;2],usize)>,
    keys:[u64;2], pair:[Option<(String,String)>;2], lucia:String, used:usize,
}
static TEXTS:Mutex<Option<Texts>>=Mutex::new(None);
impl Texts {
    fn keep(&mut self,text:&str)->Option<usize> {
        if let Some(p)=self.strings.get(text){return Some(*p)}
        if self.strings.len()>=32768 || self.used.saturating_add(text.len()+1)>16*1024*1024{return None}
        let p=CString::new(text).ok()?.into_raw() as usize;
        self.used+=text.len()+1;self.strings.insert(text.into(),p);Some(p)
    }
    unsafe fn original(&self,base:usize,label:u32)->Option<String> {
        let e=unsafe{entry(base,label)}?;let now=mem::u64(e+8)? as usize;
        if let Some(p)=self.puts.get(&label).filter(|p|p.entry==e&&p.ours==now){Some(p.text.clone())}else{read_words(now)}
    }
    unsafe fn actor_name(&self,base:usize,id:&str,lucia:&str)->Option<String> {
        match id {
            ""=>None,
            "mandy"=>unsafe{self.original(base,data::MANDY_LABEL)},
            "vicki"=>unsafe{self.original(base,data::VICKI_LABEL)},
            _=>actor(id).map(|a|locale_name(a,lucia))
        }
    }
    unsafe fn begin(&mut self,base:usize,ids:[&str;2]) {
        let Some(lucia)= (unsafe{self.original(base,data::LUCIA_LABEL)})else{return};
        self.lucia=lucia;
        self.pair=[0,1].map(|i|{
            let from=if i==0 {self.lucia.as_str()}else{localized_jason(&self.lucia)};
            unsafe{self.actor_name(base,ids[i],&self.lucia)}.map(|to|(from.to_string(),to))
        });
        self.changed=0;
    }
    unsafe fn label(&mut self,base:usize,label:u32) {
        // A label can disappear during level streaming. Keep the restoration record
        // until a live entry reappears; a new pointer then invalidates stale state.
        let Some(e)=(unsafe{entry(base,label)})else{return};
        let Some(now)=mem::u64(e+8).map(|p|p as usize)else{return};
        let old=self.puts.remove(&label).filter(|p|p.entry==e && p.ours==now);
        let original=old.as_ref().map_or(now,|p|p.original);
        let Some(text)=old.as_ref().map(|p|p.text.clone()).or_else(||read_words(now))else{return};
        let mut pairs=Vec::new();
        if data::LUCIA_NAMES.binary_search(&label).is_ok() {
            if let Some((a,b))=&self.pair[0] {
                pairs.push((a.as_str(),b.as_str()));
                if data::LU_SHORT.binary_search(&label).is_ok(){pairs.push((short_lucia(&self.lucia),b.as_str()))}
            }
        }
        if data::JASON_NAMES.binary_search(&label).is_ok() {
            if let Some((a,b))=&self.pair[1] {pairs.push((a.as_str(),b.as_str()));}
        }
        if let Some(new)=rename(&text,&pairs) {
            if let Some(p)=self.keep(&new) {
                if p==now || write_ptr(e+8,p) {
                    self.puts.insert(label,Put{entry:e,original,ours:p,text});self.changed+=1;return
                }
            }
        }
        if let Some(old)=old {
            // Never restore an unverified stale pointer. Retain original text in
            // our process-lifetime arena if the game's previous buffer was freed.
            let restore=if read_words(original).as_deref()==Some(text.as_str()){Some(original)}else{self.keep(&text)};
            if !restore.is_some_and(|p|write_ptr(e+8,p)){self.puts.insert(label,old);}
        }
    }
    unsafe fn frame(&mut self,base:usize,keys:[u64;2],ids:[&str;2]) {
        if self.labels.is_empty() || self.keys!=keys {
            self.keys=keys;self.at=0;self.labels.clear();self.pair=[None,None];
            if keys[0]!=0{self.labels.extend_from_slice(data::LUCIA_NAMES);}
            if keys[1]!=0{self.labels.extend_from_slice(data::JASON_NAMES);}
            self.labels.extend(self.puts.keys().copied());self.labels.sort_unstable();self.labels.dedup();
        }
        if self.labels.is_empty(){return}
        let lock:unsafe extern "win64" fn(usize)=unsafe{std::mem::transmute(base+LOCK)};
        let unlock:unsafe extern "win64" fn(usize)=unsafe{std::mem::transmute(base+UNLOCK)};
        unsafe{lock(base+TEXT_LOCK)};
        if self.at==0 {self.pair=[None,None];if keys!=[0,0]{unsafe{self.begin(base,ids)}}else{self.changed=0;}}
        let end=(self.at+16).min(self.labels.len());
        for i in self.at..end{let label=self.labels[i];unsafe{self.label(base,label)};}
        unsafe{unlock(base+TEXT_LOCK)};
        self.at=end;
        if self.at>=self.labels.len(){
            self.at=0;
            if self.reported!=Some((keys,self.changed)){
                self.reported=Some((keys,self.changed));
                crate::log(&format!("Identity names: keys={keys:016x?} changed={} tracked={}",self.changed,self.puts.len()));
            }
            if keys==[0,0]&&self.puts.is_empty(){self.labels.clear();}
        }
    }
}

pub(crate) fn tick(keys:[u64;2]) {
    let base=BASE.load(Acquire);
    if base==0{return}
    let ids=current_ids(keys);
    // No writes to settings, voice, save data, models or wardrobe registries.
    if let Ok(mut last)=LAST_KEYS.lock() {
        if *last!=keys{*last=keys;crate::log(&format!("Identity: active display identity {} / {}",ids[0],ids[1]));}
    }
    if MAP.load(Acquire) {
        let mut plan=[letter(ids[0]),letter(ids[1])];
        // Never point to another changed lead's original marker.
        for i in 0..2 {if keys[1-i]!=0&&MARKERS[1-i].contains(&plan[i]){plan[i]=0;}}
        for i in 0..2 {LETTERS[i].store(plan[i],Relaxed);}
    }
    if NAMES.load(Acquire) {if let Ok(mut state)=TEXTS.lock(){unsafe{state.get_or_insert_with(Texts::default).frame(base,keys,ids)}}}
    if PHONE.load(Acquire) {if let Ok(mut state)=PICS.lock(){unsafe{state.get_or_insert_with(Pics::default).frame(base,ids)}}}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn opt_in_is_independent_and_defaults_off() {
        assert_eq!(config(""),Config::default());
        assert_eq!(config("names=ON\nphone=off\nmap=1\nunknown=yes"),Config{names:true,phone:false,map:true});
        assert_eq!(config("names=bad"),Config::default());
    }
    #[test] fn names_do_not_cascade_or_touch_tokens_or_other_words() {
        assert_eq!(rename("Lucia / Jason / Mandy ~BLIP_PICKER_LUCIA~",&[("Lucia","Mandy"),("Jason","Lucia")]).as_deref(),Some("Mandy / Lucia / Mandy ~BLIP_PICKER_LUCIA~"));
        assert_eq!(rename("Luciana",&[("Lucia","Mandy")]),None);
        assert_eq!(rename("~sl:Lucia~",&[("Lucia","Mandy")]),None);
        assert_eq!(rename("给露西娅打电话",&[("露西娅","曼迪")]).as_deref(),Some("给曼迪打电话"));
        assert_eq!(rename("LUCIA / lucia",&[("Lucia","Mandy")]).as_deref(),Some("MANDY / mandy"));
    }
    #[test] fn native_phone_and_map_keep_unrelated_keys() {
        assert_eq!(phone_targets(["mandy",""]),[MANDY_PIC,MANDY_PIC,MANDY_PIC,0,0]);
        assert_eq!(phone_targets(["vicki",""])[0],VICKI_PIC);
        assert_eq!(phone_targets(["__missing",""]),[0;5]);
        let m=letter("mandy");
        assert_ne!(m,0);
        assert_eq!(map_name(MAP_DICT,MARKERS[0][0],[m,0]),m);
        assert_eq!(map_name(42,MARKERS[0][0],[m,0]),MARKERS[0][0]);
        assert_eq!(map_name(MAP_DICT,0x4db7_80e3,[m,0]),0x4db7_80e3);
        assert_eq!(map_name(MAP_DICT,MARKERS[1][0],[m,0]),MARKERS[1][0]);
    }
    #[test] fn label_tables_sorted_and_actor_ids_unique() {
        for a in [data::LUCIA_NAMES,data::JASON_NAMES,data::LU_SHORT] {assert!(a.windows(2).all(|v|v[0]<v[1]));}
        let mut ids=std::collections::HashSet::new();
        for a in data::ACTORS {assert!(ids.insert(a.id),"{}",a.id);}
        assert!(actor("baelux").is_some());assert!(actor("roxy").is_some());
    }
}

