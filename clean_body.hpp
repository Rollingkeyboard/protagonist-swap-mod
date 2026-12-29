#pragma once
// Clean Body, game-thread/fiber bridge. The Rust side validates default
// components from immutable preset data; the SDK checks native catalogue
// membership and uses the game's own worn-item removal. No new catalogue or
// inventory entries and no direct save-file manipulation.
extern "C" int bodymix_clean_observe(uint64_t,const uint32_t*,uint32_t);
extern "C" int bodymix_clean_candidates(uint64_t,uint32_t*,uint32_t);
extern "C" int bodymix_clean_confirm(uint64_t,const uint32_t*,uint32_t);
extern "C" int bodymix_clean_ready(uint64_t,uint32_t*,uint32_t);
extern "C" uint64_t bodymix_clean_epoch();
extern "C" int bodymix_clean_scene_due(uint64_t);
namespace clean_body {
constexpr uint64_t Mandy=0x95460bfdb3907738ULL,Vicki=0x63073d1ee4a0783aULL;
constexpr unsigned Limit=32;
inline bool eligible(Ped p,uint64_t key){return (key==Mandy||key==Vicki)&&integratedRequest(10)==key&&(integratedRequest(11)==key||bodymix_clean_scene_due(key))&&integratedRequest(18)&&!state.temp.valid()&&safe(p)&&model(p)==key;}
inline void tick(Ped p,uint64_t key){
 static Ped last{};static uint64_t prior{},epoch{},next{};static bool attempted=false,diagnosed=false,sceneWasActive=false;
 const auto now=GetTickCount64();if(now<next)return;next=now+1000;
 if(!eligible(p,key))return;
 const auto generation=bodymix_clean_epoch();
 if(p!=last||key!=prior||generation!=epoch){last=p;prior=key;epoch=generation;attempted=false;diagnosed=false;sceneWasActive=false;next=now+2000;return;}
 // A verified native scene may re-dress the same Mandy ped. Recheck only
 // the independently approved original tattoo IDs, not her outfit.
 const bool sceneActive=key==Mandy&&bodymix_clean_scene_due(key)!=0;
 if(attempted&&key==Mandy&&!sceneActive&&!sceneWasActive)return;
 if(key==Mandy&&attempted)next=now+3000;
 // Vicki's built-in keys may return on a native dress without a new ped.
 // Poll only worn IDs at low frequency; never replay an appearance snapshot.
 if(key==Vicki&&attempted)next=now+3000;
 if(!slot_pedWornKeys||!slot_itemInfoHas||!slot_pedWornRemove){if(!diagnosed){integratedLog("BodyMix 2.7.8.7 Clean Body: SDK unsupported; no changes");diagnosed=true;}return;}
 static VhWornKey worn[512]{};
 if(key==Vicki){
  const int total=pedWornKeys(p,worn,512);if(total<16||total>512)return;
  uint32_t pairs[1024]{};unsigned valid=0;
  for(int i=0;i<total;i++)if(worn[i].hasKey){pairs[valid*2]=worn[i].item;pairs[valid*2+1]=worn[i].category;++valid;}
  if(!bodymix_clean_observe(key,pairs,valid))return;
 }
 uint32_t cand[Limit]{},approved[Limit]{},ids[Limit]{};
 const int n=bodymix_clean_candidates(key,cand,Limit);if(n<0||n>int(Limit))return;
 // The controls are known retail tattoo IDs from the native catalogue audit.
 // FALSE for every ID on an unsupported SDK must not authorize any removal.
 if(!itemInfoHas(0x487e402d)||!itemInfoHas(0x4a020d97)){if(!diagnosed){integratedLog("BodyMix 2.7.8.7 Clean Body: native catalogue controls failed; no changes");diagnosed=true;}return;}
 unsigned count=0;
 for(int i=0;i<n;i++){
  const bool catalog=itemInfoHas(cand[i])!=0;
  if(!catalog)approved[count++]=cand[i];
  if(key==Vicki&&!diagnosed){
   char line[180];std::snprintf(line,sizeof line,"BodyMix 2.7.8.7 Clean Body: Vicki fixed original item=%08x native_catalogue=%u",cand[i],unsigned(catalog));integratedLog(line);
  }
 }
 if(key==Vicki)diagnosed=true;
 if(!bodymix_clean_confirm(key,approved,count))return;
 const int ready=bodymix_clean_ready(key,ids,Limit);if(ready<0||ready>int(Limit))return;
 // Mandy waits for native BASE in normal play. A verified native scene
 // can recheck confirmed original IDs without changing the registry. Vicki's
 // exact live proof authorizes removal independently.
 if(!ready){attempted=true;return;}
 const int total=pedWornKeys(p,worn,512);if(total<16||total>512)return;
 const bool alreadyClean=attempted;
 if(key==Mandy)attempted=true;
 bool foundOriginal=false;
 for(int i=0;i<ready;i++){
  if(!eligible(p,key)||bodymix_clean_epoch()!=generation)return;
  bool found=false;for(int j=0;j<total;j++)if(worn[j].item==ids[i]&&worn[j].hasKey){found=true;break;}
  if(!found)continue;
  if(key==Vicki&&alreadyClean&&!foundOriginal)integratedLog("BodyMix 2.7.8.7 Clean Body: Vicki original reappeared after native dress; exact cleanup");
  foundOriginal=true;
  const bool ok=pedWornRemove(p,ids[i])!=0;
  char line[192];std::snprintf(line,sizeof line,"BodyMix 2.7.8.7 Clean Body: native visual remove model=%016llx item=%08x result=%s",(unsigned long long)key,ids[i],ok?"removed":"unconfirmed");integratedLog(line);
 }
 if(!eligible(p,key)||bodymix_clean_epoch()!=generation)return;
 const int after=pedWornKeys(p,worn,512);if(after<16||after>512)return;
 unsigned remaining=0;for(int i=0;i<ready;i++)for(int j=0;j<after;j++)if(worn[j].item==ids[i]){++remaining;break;}
 if(!alreadyClean||foundOriginal||remaining){
  char line[192];std::snprintf(line,sizeof line,"BodyMix 2.7.8.7 Clean Body: visual readback model=%016llx remaining_originals=%u",(unsigned long long)key,remaining);integratedLog(line);
 }
 if(key==Vicki){attempted=remaining==0;next=GetTickCount64()+(remaining?5000:3000);}
 if(key==Mandy){sceneWasActive=sceneActive;if(sceneActive&&remaining)attempted=false;}
}
}
