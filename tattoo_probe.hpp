#pragma once
// Read-only diagnosis of the native tattoo studio. No grant, catalogue mutation,
// removal, equip, save, or look replay. Keys come from the native metadata audit.
namespace tattoo_probe {
constexpr uint64_t Mandy=0x95460bfdb3907738ULL;
constexpr uint32_t shop=0x3c360116;
constexpr uint32_t ids[]={0xa28df068,0xbdee046e,0x2fa07e25,0x487e402d,0x4a020d97,0x4e39964c,0x5c7532c3,0x7800e9da};
struct Gate {
 uint64_t last{},events{}; bool initialized{},free{}; unsigned samples{};
 bool ready(uint64_t now,bool roam,uint64_t e){
  if(samples>=12 || (initialized && now-last<2000))return false;
  if(initialized&&free==roam&&events==e)return false;
  return true;
 }
 void commit(uint64_t now,bool roam,uint64_t e){initialized=true;last=now;free=roam;events=e;++samples;}
};
#ifndef BODYMIX_TATTOO_TEST
inline void tick(Ped p,uint64_t model){
 static Gate gate;static Ped prior{};static bool unavailable=false;static uint64_t nextPoll=0;
 const uint64_t now=GetTickCount64();
 if(now<nextPoll)return;nextPoll=now+2000;
 if(model!=Mandy||integratedRequest(10)!=Mandy||!integratedRequest(18)||!safe(p)||state.temp.valid())return;
 if(prior!=p){gate=Gate{};prior=p;}
 const bool roam=integratedRequest(11)==Mandy;
 const auto event=integratedRequest(14);
 if(!gate.ready(now,roam,event))return;
 if(!slot_pedWornKeys||!slot_itemInfoHas||!slot_itemCount||!slot_shopItems){
  if(!unavailable){integratedLog("BodyMix 2.7.8.7 Tattoo Probe: optional native SDK missing; no changes made");unavailable=true;}return;
 }
 static VhWornKey worn[512]{};
 const int n=pedWornKeys(p,worn,512);
 if(n<16||n>512)return; // wait for a complete player look
 static uint32_t offered[8192]{};
 const int m=shopItems(shop,offered,4096);
 gate.commit(now,roam,event);
 char line[256];
 std::snprintf(line,sizeof line,"BodyMix 2.7.8.7 Tattoo Probe: sample=%u state=%s worn=%d shop=%08x entries=%d (read only)",gate.samples,roam?"free":"activity",n,shop,m);
 integratedLog(line);
 for(auto id:ids){
  int present=0,asset=0;uint32_t category=0,pack=0,catalogCategory=0;
  for(int i=0;i<n;i++)if(worn[i].item==id){++present;category=worn[i].category;asset=worn[i].hasKey; if(asset)std::memcpy(&pack,worn[i].key+4,4);}
  int offeredCount=m>=0&&m<=4096?0:-1;
  if(offeredCount>=0)for(int i=0;i<m;i++)if(offered[i*2]==id){++offeredCount;catalogCategory=offered[i*2+1];}
  const int known=itemInfoHas(id)?1:0;
  // itemCount is only meaningful for an item the native catalogue knows.
  const int owned=known?itemCount(p,id):-1;
  std::snprintf(line,sizeof line,"Tattoo Probe: %s item=%08x worn=%d category=%08x asset=%d pack=%08x catalogue=%d owned=%d shop=%d shopCategory=%08x",id==ids[0]||id==ids[1]?"original":"control",id,present,category,asset,pack,known,owned,offeredCount,catalogCategory);
  integratedLog(line);
 }
 if(gate.samples==1){
  // Full worn key/category map once, for cases where the native item id is an alias.
  for(int i=0;i<n;i++){
   uint32_t pack=0;if(worn[i].hasKey)std::memcpy(&pack,worn[i].key+4,4);
   std::snprintf(line,sizeof line,"Tattoo Probe: worn[%d] item=%08x category=%08x asset=%u pack=%08x",i,worn[i].item,worn[i].category,worn[i].hasKey,pack);integratedLog(line);
  }
 }
}
#endif
}