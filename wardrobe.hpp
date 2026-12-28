#pragma once
#include "look_store.hpp"
namespace wardrobe {
inline void report(const char* action,uint64_t id,uint64_t sig){
 char msg[180];
 std::snprintf(msg,sizeof msg,"BodyMix Lite 2.7.8.7 wardrobe: %s model=%016llx keys=%016llx",action,id,sig);
 integratedLog(msg);
}
struct Snapshot {
 Record data{};
 uint32_t handle{};
 void clear(uint32_t keep=0){
  if(handle&&handle!=keep)outfitRelease(handle);
  handle=0;data=Record{};
 }
};
struct Profile {
 Snapshot current,previous,staged;
 uint64_t events{},quiet{},look{},refusedSignature{};
 bool initialized{},fallback{};
 void open(uint64_t id,uint64_t preset){
  current.clear();previous.clear();staged.clear();
  initialized=true;look=preset;quiet=events=refusedSignature=0;fallback=false;
  if(readDisk(id,look,false,current.data))report("disk current loaded",id,current.data.checksum);
  if(readDisk(id,look,true,previous.data)){
   report("disk previous loaded",id,previous.data.checksum);
   if(!current.data.count)std::swap(current,previous);
  }
 }
 void commit(Snapshot next,bool recovery=false){
  if(current.data.checksum!=next.data.checksum){
   previous.clear(next.handle);previous=current;
  }else current.clear(next.handle);
  current=next;
  if(!persist(current.data,recovery))report("disk save failed",current.data.model,current.data.checksum);
 }
};
enum Target { Idle, Staged, Current, Previous, Blocked };
struct Tracker {
 Profile profiles[2]{};
 Ped player{};
 uint64_t modelId{},build{},candidate{},since{},next{},verify{};
 unsigned tries{};
 Target target=Idle;
 bool applied{},manual{},dirty{},samePedRefresh{},activitySuspended{},nativeMode{};
 void start(Target t){
  target=t;tries=0;applied=false;verify=0;
 }
};
inline bool tick(Ped p,uint64_t id){
 static Tracker t;
 const auto now=GetTickCount64();
 if(now<t.next)return false;
 t.next=now+300;
 if((id!=0x95460bfdb3907738ULL&&id!=0x63073d1ee4a0783aULL)||state.temp.valid()){
  t.modelId=0;return false;
 }
 if(ENTITY::IS_ENTITY_DEAD(p)||(CAM::IS_SCREEN_FADED_OUT()&&!integratedRequest(11))){
  t.modelId=0;return false;
 }
 if(integratedRequest(10)!=id)return false;
 // Native mission/activity outfits take priority. Never save or apply a personal
 // outfit during the activity, including pending recovery, manual requests or retries.
 if(integratedRequest(11)!=id){
  if(!t.activitySuspended)report("activity: personal look suspended",id,0);
  t.activitySuspended=true;t.since=0;t.manual=false;return false;
 }
 const bool resumed=t.activitySuspended;t.activitySuspended=false;
 auto epoch=integratedRequest(12),look=integratedRequest(13);
 const bool native=integratedRequest(18)!=0;
 bool vicki=id==0x63073d1ee4a0783aULL;
 auto& s=t.profiles[vicki];
 auto events=integratedRequest(vicki?15:14);
 if(resumed||t.player!=p||t.modelId!=id||t.build!=epoch||!s.initialized||s.look!=look||t.nativeMode!=native){
  t.samePedRefresh=!(t.player!=p)&&t.modelId==id&&s.initialized&&s.look==look;
  if(!s.initialized||s.look!=look)s.open(id,look);
  s.staged.clear();s.fallback=false;s.events=events;s.quiet=resumed?now+4000:0;
  t.player=p;t.modelId=id;t.build=epoch;t.manual=false;t.nativeMode=native;
  t.candidate=t.since=0;t.dirty=false;s.refusedSignature=0;
  if(native)report("Native Wardrobe: automatic replay disabled",id,s.current.data.checksum);
  t.start(!native&&s.current.data.count?Current:Idle);
  if(resumed){t.samePedRefresh=false;report("activity ended: personal look waits for stable free roam",id,s.current.data.checksum);}
 }
 auto changed=events^s.events;s.events=events;
 if(changed&0xfffffffcULL){
  if(now>=s.quiet)report("preview holding snapshot",id,s.current.data.checksum);
  s.quiet=now+8000;
 }
 if((changed>>32)&&t.target==Blocked&&(events&3)==3&&now<s.quiet)t.start(Idle);
 if((changed>>32)&&t.target==Idle){
  s.fallback=(events&3)==2;
  if(!s.fallback){
   t.dirty=true;t.since=0;s.staged.clear();
   if(!native&&now<s.quiet&&safe(p)&&integratedRequest(11)==id){
    Record staged;
    if(readPlayer(p,id,look,staged)&&!losesCoverage(s.current.data,staged)&&integratedRequest(vicki?15:14)==events){
     auto h=outfitSave(p);
     if(h){s.staged={staged,h};report("player style staged",id,staged.checksum);}
    }
   }
  }
 }
 if(now<s.quiet||!safe(p)){t.since=0;return false;}
 if(integratedRequest(16)==id){
  if(native&&s.current.data.count&&integratedRequest(11)==id){
    t.start(Current);t.manual=true;report("manual native backup requested",id,s.current.data.checksum);
   }else if(s.previous.data.count&&integratedRequest(11)==id){
   t.start(Previous);t.manual=true;report("manual previous requested",id,s.previous.data.checksum);
  }else report("previous unavailable",id,0);
 }
 Record live;
 if(!readPlayer(p,id,look,live)){t.since=0;return false;}
 auto sig=live.checksum;
 if(t.candidate!=sig||!t.since){t.candidate=sig;t.since=now;return false;}
 if(now-t.since<1500)return false;
 // All snapshot writes share this readback check. A capture never dresses a ped.
 auto captureLive=[&](){
  if(integratedRequest(11)!=id)return false;
  auto h=outfitSave(p);
  if(!h){t.next=now+5000;return false;}
  Record check;
  if(!readPlayer(p,id,look,check)||sig!=check.checksum||events!=integratedRequest(vicki?15:14)
     ||integratedRequest(12)!=epoch||integratedRequest(10)!=id||integratedRequest(11)!=id){
   outfitRelease(h);t.since=0;return false;
  }
  s.staged.clear(h);s.commit({live,h});t.dirty=false;
  report("captured",id,sig);return false;
 };
 // Native wardrobe authority: never enter the legacy restore machine unless
 // the player explicitly asked for Restore Last Look. The coverage check
 // protects the backup only; it has no effect on the player's real clothing.
 if(native&&!t.manual){
  if(t.target!=Idle)t.start(Idle);
  if(s.fallback||now-t.since<3000||sig==s.current.data.checksum)return false;
  if(losesCoverage(s.current.data,live)){
   if(s.refusedSignature!=sig){s.refusedSignature=sig;report("native coverage change: kept game look; backup protected",id,sig);}
   return false;
  }
  s.refusedSignature=0;
  return captureLive();
 }
 if(s.fallback&&t.target==Idle){
  s.fallback=false;
  t.start(s.staged.handle?Staged:s.current.data.count?Current:Blocked);
  report("preset blocked",id,sig);
 }
 if(t.target==Blocked)return false;
 if(t.target!=Idle){
  if(now<t.verify)return false;
  auto& wanted=t.target==Current?s.current:t.target==Staged?s.staged:s.previous;
  if(sig==wanted.data.checksum){
   auto h=wanted.handle?wanted.handle:outfitSave(p);
   if(!wanted.handle&&h)report("session handle refreshed",id,sig);
   if(t.target==Staged){
    s.staged={};s.commit({live,h});
   }else if(t.target==Previous){
    if(t.manual){
     std::swap(s.current,s.previous);s.current.handle=h;
    }else{
     s.current.clear(h);s.current=s.previous;s.current.handle=h;s.previous={};
    }
    if(!persist(live,!t.manual))report("disk save failed",id,sig);
    report("previous restored",id,sig);
   }else s.current.handle=h;
   s.staged.clear(h);t.manual=false;t.start(Idle);t.dirty=false;
   report("verified",id,sig);return false;
  }
  // An epoch change on the same player (for example a preview model rebuild)
  // must not undo a native hat/glasses pickup or remove known outer garments.
  if(t.target==Current&&!t.manual&&!t.tries&&t.samePedRefresh&&sameExceptPickup(live,wanted.data)){
   t.start(Idle);t.dirty=true;t.samePedRefresh=false;
   report("kept live pickup accessory change",id,sig);return false;
  }
  if(losesCoverage(live,wanted.data)){
   t.manual=false;t.start(Blocked);
   report("restore refused: would remove clothing coverage",id,sig);return false;
  }
  if(t.tries>=2){
   if(native){t.manual=false;t.start(Blocked);}
   else if(t.target==Staged&&s.current.data.count)t.start(Current);
   else if(t.target!=Previous&&s.previous.data.count)t.start(Previous);
   else if(t.manual&&s.current.data.count){t.manual=false;t.start(Current);}
   else t.start(Blocked);
   report(t.target==Blocked?"restore failed; snapshots protected":"trying backup",id,sig);
   return false;
  }
  if(integratedRequest(11)!=id)return false;
  if(integratedRequest(18)!=0&&!t.manual){t.start(Idle);return false;}
  ++t.tries;
  // A handle may expire at a checkpoint even though the record is intact.
  // A successful return with a mismatched readback also requires key replay.
  if(wanted.handle&&t.tries==1){
   t.applied=outfitApply(p,wanted.handle);
   if(!t.applied)report("handle failed; retrying same look by key",id,wanted.data.checksum);
  }else{
   if(wanted.handle){
    auto stale=wanted.handle;wanted.handle=0;
    outfitRelease(stale);
   }
   report("replaying saved keys",id,wanted.data.checksum);
   t.applied=replay(p,wanted.data,epoch);
  }
  t.verify=GetTickCount64()+2000;
  report(t.applied?"apply requested":"apply failed",id,wanted.data.checksum);
  return true;
 }
 if(integratedRequest(11)!=id||now-t.since<3000)return false;
 if(sig==s.current.data.checksum&&!t.dirty)return false;
 if(losesCoverage(s.current.data,live)){
  t.start(Current);t.samePedRefresh=false;
  report("snapshot refused: clothing coverage lost; recovery queued",id,sig);return false;
 }
 return captureLive();
}
}
