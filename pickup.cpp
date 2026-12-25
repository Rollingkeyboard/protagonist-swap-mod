#include <natives.h>
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <vector>
namespace pickup {
using Time=ULONGLONG;
using Piece=VhWornKey;
int kind(uint32_t id){
 switch(id){
 case 0x9925C067:case 0x1D79B81C:case 0xF9C3EB12:return 1;
 case 0xD49A5421:case 0xBE054C73:case 0x1C1DD8CE:case 0x7A4CDFC3:case 0xBD36AE49:case 0x3599A872:return 2;
 default:return 0;
 }
}
bool valid(const Piece& p){
 return kind(p.category)&&p.hasKey&&p.item&&p.key[11]==255&&!memcmp(p.key,&p.item,4);
}
struct Seen{Ped owner;Piece piece;Vector3 where;Time when;Entity hat;};
struct Drop{Seen from;Entity object;Time until;};
float distance2(Vector3 a,Vector3 b){
 float x=a.x-b.x,y=a.y-b.y,z=a.z-b.z;return x*x+y*y+z*z;
}
bool supported(uint64_t model){return model==0x95460bfdb3907738ULL||model==0x63073d1ee4a0783aULL;}
bool lost(const Seen& s,Time now,int count,bool occupied,Vector3 pos){
 return valid(s.piece)&&count>=4&&!occupied&&now-s.when<=850&&distance2(pos,s.where)<=16.f;
}
bool allow(uint64_t id,bool alive,bool foot,bool api){
 return supported(id)&&alive&&foot&&api;
}
#ifndef TEST_PICKUP
static Entity crowd[768];
static Piece pieces[512];
static std::vector<Seen> recent;
static std::vector<Drop> drops;
static bool hatRef,hatSwitch;
struct Worn { uint32_t hat,glasses; };
bool exists(Entity p){return p.valid()&&ENTITY::DOES_ENTITY_EXIST(p);}
Vector3 at(Entity p){return ENTITY::GET_ENTITY_COORDS(p,FALSE);}
uint64_t model(Entity p){return vh::invoke<uint64_t>(0x6DEF2C9A2589560Cull,p);}
void log(const char* action,const Piece& p){
 char buf[160];std::snprintf(buf,sizeof buf,"BodyMixPickup: %s %s item=%08x category=%08x",action,kind(p.category)==1?"hat":"glasses",p.item,p.category);integratedLog(buf);
}
void remember(Seen s,Entity obj,Time now){
 for(auto& d:drops)if(d.from.owner==s.owner&&d.from.piece.item==s.piece.item)return;
 if(drops.size()>=32)drops.erase(drops.begin());
 drops.push_back({s,obj,now+25000});log(obj.valid()?"ground object":"slot lost near NPC",s.piece);
}
void observe(Ped npc,Vector3 pos,Time now){
 int n=pedWornKeys(npc,pieces,512);
 if(n<4||n>512)return;
 static unsigned tracked=0;
 for(int k=1;k<=2;k++){
  const Piece* cur=nullptr;bool occupied=false;
  for(int j=0;j<n;j++)if(kind(pieces[j].category)==k){
   occupied=true;if(valid(pieces[j])){cur=&pieces[j];break;}
  }
  auto i=std::find_if(recent.begin(),recent.end(),[&](const Seen& s){return s.owner==npc&&kind(s.piece.category)==k;});
  Entity hat{};
  if(k==1&&hatRef&&(cur||i!=recent.end()))hat=PED::_GET_PED_LAST_DROPPED_HAT(npc);
  if(i!=recent.end()){
   bool dropped=k==1&&hat!=i->hat&&exists(hat)&&!ENTITY::IS_ENTITY_ATTACHED(hat)&&distance2(pos,at(hat))<16;
   if(dropped||lost(*i,now,n,occupied,pos)){
    auto old=*i;old.where=dropped?at(hat):pos;
    remember(old,dropped?hat:Entity{},now);
    recent.erase(i);continue;
   }
   if(cur)*i={npc,*cur,pos,now,hat};
  }else if(cur){
   recent.push_back({npc,*cur,pos,now,hat});
   if(tracked<25){++tracked;log("tracking",*cur);}
  }
 }
}
void scan(Ped player,Vector3 here,Time now){
 recent.erase(std::remove_if(recent.begin(),recent.end(),[&](const Seen& s){return now-s.when>850;}),recent.end());
 int n=std::min(768,worldGetAll(VH_WORLD_PEDS,crowd,768));
 std::vector<std::pair<float,int>> nearby;
 for(int i=0;i<n;i++){
  auto npc=crowd[i];if(npc==player||!exists(npc))continue;
  auto d=distance2(here,at(npc));if(d<=144.f)nearby.emplace_back(d,i);
 }
 std::sort(nearby.begin(),nearby.end());
 int count=0;
 for(auto pair:nearby){
  auto p=crowd[pair.second];if(PED::IS_PED_A_PLAYER(p)||!PED::IS_PED_HUMAN(p))continue;
  observe(p,at(p),now);if(++count==12)break;
 }
 for(auto& d:drops)if(d.object.valid()){
  if(!exists(d.object)||ENTITY::IS_ENTITY_ATTACHED(d.object))d.until=0;
  else d.from.where=at(d.object);
 }
 drops.erase(std::remove_if(drops.begin(),drops.end(),[&](const Drop& d){return now>=d.until;}),drops.end());
}

void loop(){
 hatRef=nativeExists(0x625203BDE08EB185ULL);
 hatSwitch=nativeExists(0x109F8E3B535BA223ULL);
 const bool loot=nativeExists(0x1BAF6545A8D34CFDULL);
 const bool task=nativeExists(0x0742F4121381B7F0ULL);
 integratedLog("BodyMixPickup 2: native only");
 Ped last{};uint64_t prior=0;Time next=0,report=0;
 Worn prev{};bool ready=false;int state=-1;
 for(;;){
  WAIT(0);
  storyTick();
  auto p=PLAYER::PLAYER_PED_ID();
  if(!exists(p)||!GetModuleHandleW(L"protagonist-swap.dll")){
   last={};continue;
  }
  auto id=model(p);
  if(last!=p||prior!=id){
   recent.clear();drops.clear();ready=false;state=-1;next=report=0;
   last=p;prior=id;
   char text[128];std::snprintf(text,sizeof text,"BodyMixPickup 2: model=%016llx mode=%s hatAPI=%d lootAPI=%d taskAPI=%d",
    (unsigned long long)id,supported(id)?"native":"observe",hatSwitch,loot,task);integratedLog(text);
  }
  if(ENTITY::IS_ENTITY_DEAD(p)||PED::IS_PED_IN_ANY_VEHICLE(p,0,0,0)){
   recent.clear();drops.clear();ready=false;continue;
  }
  if(allow(id,true,true,hatSwitch))PLAYER::_SET_PLAYER_CAN_PICKUP_HAT(PLAYER::GET_PLAYER_INDEX(),TRUE);
  auto now=GetTickCount64();if(now<next)continue;next=now+160;
  auto here=at(p);scan(p,here,now);
  int n=pedWornKeys(p,pieces,512);
  if(n>=4&&n<=512){
   Worn w{};
   for(int i=0;i<n;i++){
    int k=kind(pieces[i].category);
    if(k==1)w.hat=pieces[i].item;
    if(k==2)w.glasses=pieces[i].item;
   }
   if(!ready||w.hat!=prev.hat||w.glasses!=prev.glasses){
    char buf[128];std::snprintf(buf,sizeof buf,"BodyMixPickup 2: worn hat=%08x glasses=%08x",w.hat,w.glasses);
    integratedLog(buf);prev=w;ready=true;
   }
  }
  Entity target=loot?PED::GET_LOOTING_PICKUP_TARGET_ENTITY(p):Entity{};
  int flags=(exists(target)?1:0)|(task&&TASK::IS_PED_RUNNING_TASK_ITEM_INTERACTION(p,FALSE)?2:0);
  const Drop* nearest=nullptr;float dist=1e8f;
  for(auto& d:drops){
   if(d.object.valid()&&target==d.object)flags|=4;
   auto r=distance2(here,d.from.where);if(r<dist){dist=r;nearest=&d;}
  }
  if(state!=flags||(nearest&&now>=report)){
   char buf[200];std::snprintf(buf,sizeof buf,"BodyMixPickup 2: lootTarget=%d itemTask=%d hatTarget=%d nearest=%s meters=%.1f",
    flags&1,(flags>>1)&1,(flags>>2)&1,nearest?(nearest->object.valid()?"object":"estimated"):"none",nearest?std::sqrt(dist):-1.f);
   integratedLog(buf);state=flags;report=now+1200;
  }
 }
}
#endif
}
