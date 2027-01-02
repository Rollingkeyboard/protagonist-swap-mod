#include <natives.h>
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <vector>
#include <atomic>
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

// ViceHook callbacks may run concurrently. No game calls, I/O or pointer
// dereferences through native arguments here. Only count observed script calls.
namespace speech {
constexpr uint64_t ids[]={0xD72BDB9D71FB0122ULL,0x9C643B9A8D1B2E3BULL,
 0xBBC6A9186A260B43ULL,0x1CEEAF1D4D21C514ULL,0x907E26F2862D0F19ULL};
static std::atomic<uint64_t> ownerA{},ownerB{};
static std::atomic<unsigned> events[2][5]{},rejected[2]{},unmatched{};
static decltype(&hudSubtitleCount) subtitles=nullptr;
void observe(uint64_t id,const uint64_t* args,int n,const uint64_t* result){
 for(int i=0;i<5;i++)if(id==ids[i]){
  const int start=i==2?1:0;
  if(!args||n<start+2){++unmatched;return;}
  const int side=args[start]==ownerA.load()&&args[start+1]==ownerB.load()?0:1;
  ++events[side][i];
  if(i==0&&result&&uint32_t(result[0])==0)++rejected[side];
  return;
 }
}
void init(){
 auto h=GetModuleHandleW(L"ViceHook.dll");
 auto watch=reinterpret_cast<decltype(&nativeWatch)>(GetProcAddress(h,"nativeWatch"));
 subtitles=reinterpret_cast<decltype(&hudSubtitleCount)>(GetProcAddress(h,"hudSubtitleCount"));
 int mask=0;
 if(watch)for(int i=0;i<5;i++)if(watch(ids[i],observe))mask|=1<<i;
 char msg[110];
 std::snprintf(msg,sizeof msg,"Dialogue: watchMask=%02x subtitleCounter=%d",mask,subtitles!=nullptr);
 integratedLog(msg);
}
unsigned count(int side,int i){return events[side][i].load();}
}
// Read only the two dialogue shortcuts. No input suppression or speech writes.
void dialogueTick(Ped p,uint64_t id){
 speech::ownerA.store(p.a);speech::ownerB.store(p.b);
 static auto readPad=reinterpret_cast<decltype(&getPadState)>(
    GetProcAddress(GetModuleHandleW(L"ViceHook.dll"),"getPadState"));
 if(!readPad)return;
 VhPad pad{};
 if(!readPad(&pad))return;
 static WORD previous=0;
 const WORD held=pad.rightTrigger>30?(pad.buttons&0x5000):0;
 WORD press=held&~previous;previous=held;
 static Time until=0,next=0;
 static int last=-1;
 static Ped owner{};
 const auto now=GetTickCount64();
 if(!press&&(!until||now<next))return;
 if(press){owner=p;until=now+10000;last=-1;}
 if(owner!=p){until=0;return;}
 next=now+50;
 static const bool any=nativeExists(0xA05C61368D6F8DCAULL);
 static const bool ambient=nativeExists(0x66F840526F8D374BULL);
 static const bool scripted=nativeExists(0x338F7B0B33655E72ULL);
 static const bool disabled=nativeExists(0x95D3C0006CD3D2F6ULL);
 static const bool name=nativeExists(0xAB0564C417F0A05FULL);
 int a=any?int(!!AUDIO::IS_ANY_SPEECH_PLAYING(p)):-1;
 int b=ambient?int(!!AUDIO::IS_AMBIENT_SPEECH_PLAYING(p)):-1;
 int c=scripted?int(!!AUDIO::IS_SCRIPTED_SPEECH_PLAYING(p)):-1;
 int d=disabled?int(!!AUDIO::IS_AMBIENT_SPEECH_DISABLED(p)):-1;
 int flags=81+a+3*b+9*c+27*d;
 bool end=now>=until;
 static const bool haveLine=nativeExists(0x897996699400483DULL);
 const unsigned line=haveLine?unsigned(AUDIO::_GET_LAST_PLAYED_SPEECH_FOR_PED(p)):0u;
 const int subs=speech::subtitles?speech::subtitles():-1;
 static unsigned priorLine=0,priorCount=0;
 static int priorSubs=-1;
 unsigned count=0;
 for(int side=0;side<2;side++)for(int i=0;i<5;i++)count+=speech::count(side,i);
 if(!press&&!end&&last==flags&&priorLine==line&&priorSubs==subs&&priorCount==count)return;
 priorSubs=subs;priorLine=line;priorCount=count;
 last=flags;
 const char* event=press?(press==0x5000?"RT+A+X":press==0x1000?"RT+A":"RT+X"):end?"end":"state";
 char buf[220];
 std::snprintf(buf,sizeof buf,"Dialogue: %s model=%016llx any=%d ambient=%d scripted=%d disabled=%d voiceHash=%08x",
  event,(unsigned long long)id,a,b,c,d,name?unsigned(AUDIO::GET_AMBIENT_VOICE_NAME_HASH(p)):0u);
 integratedLog(buf);
 char detail[320];
 std::snprintf(detail,sizeof detail,
  "Dialogue: lastSpeech=%08x subs=%d play/create/join/disable/stop/reject player=%u/%u/%u/%u/%u/%u other=%u/%u/%u/%u/%u/%u short=%u",
  line,subs,speech::count(0,0),speech::count(0,1),speech::count(0,2),speech::count(0,3),speech::count(0,4),speech::rejected[0].load(),
  speech::count(1,0),speech::count(1,1),speech::count(1,2),speech::count(1,3),speech::count(1,4),speech::rejected[1].load(),speech::unmatched.load());
 integratedLog(detail);
 if(end)until=0;
}
// Observe game script calls without changing their results, arguments, targets,
// or task state. NativeWatch excludes the plugin's own native calls.
namespace focus {
constexpr uint64_t TargetQuery=0x6637598F5199C222ULL,DisablePreset=0xBDA0EE0E3985B6EFULL;
static std::atomic<int> player{-1};
static std::atomic<unsigned> targetQueries{},targetHits{},presetDisables{};
static unsigned watchMask=0;
void observe(uint64_t id,const uint64_t* args,int n,const uint64_t* result){
 if(!args||n<2||int(uint32_t(args[0]))!=player.load(std::memory_order_relaxed))return;
 if(id==TargetQuery){++targetQueries;if(result&&uint32_t(result[0]))++targetHits;}
 if(id==DisablePreset)++presetDisables;
}
void init(){
 auto watch=reinterpret_cast<decltype(&nativeWatch)>(GetProcAddress(GetModuleHandleW(L"ViceHook.dll"),"nativeWatch"));
 if(watch&&nativeExists(TargetQuery)&&watch(TargetQuery,observe))watchMask|=1;
 if(watch&&nativeExists(DisablePreset)&&watch(DisablePreset,observe))watchMask|=2;
 char line[160];std::snprintf(line,sizeof line,"Story Interaction: guard v1; script focus watch mask=%u; no forced task resets",watchMask);integratedLog(line);
}
void tick(Ped p,uint64_t id,unsigned activity){
 static Ped prior{};static unsigned lastActivity=99;static int lastFlags=-1;static Time next=0,report=0;
 if(!supported(id)){prior={};lastActivity=99;player.store(-1,std::memory_order_relaxed);return;}
 const auto now=GetTickCount64();
 const bool changed=prior!=p||activity!=lastActivity;
 if(changed){prior=p;lastFlags=-1;next=0;}
 lastActivity=activity;
 if(activity==3&&!changed){player.store(-1,std::memory_order_relaxed);return;}
 if(now<next)return;next=now+50;
 const int index=PLAYER::GET_PLAYER_INDEX();
 player.store(index,std::memory_order_relaxed);
 static const bool hasFree=nativeExists(0xF8F71B7DE5AE4019ULL);
 static const bool hasScenario=nativeExists(0x7D37D33C55ECA06BULL);
 static const bool hasItem=nativeExists(0x0742F4121381B7F0ULL);
 static const bool hasStill=nativeExists(0x1070FE7F53D6DAC1ULL);
 static const bool hasPlaying=nativeExists(0x93551A734004CA67ULL);
 static const auto padRead=reinterpret_cast<decltype(&getPadState)>(GetProcAddress(GetModuleHandleW(L"ViceHook.dll"),"getPadState"));
 VhPad pad{};const bool hasPad=padRead&&padRead(&pad);
 const int free=hasFree?int(!!PLAYER::_IS_PLAYER_FREE_FOCUSING(index)):-1;
 const int scenario=hasScenario?int(!!TASK::IS_PED_ACTIVE_IN_SCENARIO(p,FALSE)):-1;
 const int item=hasItem?int(!!TASK::IS_PED_RUNNING_TASK_ITEM_INTERACTION(p,FALSE)):-1;
 const int still=hasStill?int(!!TASK::IS_PED_STILL(p)):-1;
 const int playing=hasPlaying?int(!!PLAYER::IS_PLAYER_PLAYING(index)):-1;
 const int lt=hasPad?int(pad.leftTrigger>30):-1,rt=hasPad?int(pad.rightTrigger>30):-1;
 // Record changes rather than every frame; a periodic sample proves the fiber
 // is alive even when the mission keeps its visible prompt but won't advance.
 const int flags=(free+1)|((scenario+1)<<2)|((item+1)<<4)|((still+1)<<6)|((playing+1)<<8)|((lt+1)<<10)|((rt+1)<<12);
 if(changed||flags!=lastFlags||now>=report){
  char line[320];std::snprintf(line,sizeof line,"Story Interaction: model=%016llx activity=%u hatOverride=%s freeFocus=%d scenario=%d itemTask=%d still=%d playing=%d padLT=%d padRT=%d scriptTargetQueries=%u hits=%u presetDisables=%u watchMask=%u",
   (unsigned long long)id,activity,activity==3?"allowed":"suspended",free,scenario,item,still,playing,lt,rt,
   targetQueries.load(),targetHits.load(),presetDisables.load(),watchMask);
  integratedLog(line);integratedRequest(22);lastFlags=flags;report=now+2000;
 }
}
}
void loop(){
 speech::init();focus::init();
 hatRef=nativeExists(0x625203BDE08EB185ULL);
 hatSwitch=nativeExists(0x109F8E3B535BA223ULL);
 const bool loot=nativeExists(0x1BAF6545A8D34CFDULL);
 const bool task=nativeExists(0x0742F4121381B7F0ULL);
 integratedLog("BodyMixPickup 2: native only");
 Ped last{};uint64_t prior=0;Time next=0,report=0;
 Worn prev{};bool ready=false;int state=-1;
 for(;;){
  WAIT(0);
  // Sample on the game thread before any mod feature potentially changes
  // the player. Unknown/active/settling all suspend optional interaction writes.
  const auto activity=unsigned(integratedRequest(21));
  storyTick();
  auto p=PLAYER::PLAYER_PED_ID();
  if(!exists(p)||!GetModuleHandleW(L"protagonist-swap.dll")){
   last={};continue;
  }
  auto id=model(p);
  focus::tick(p,id,activity);
  dialogueTick(p,id);
  tattoo_probe::tick(p,id);
  clean_body::tick(p,id);
  if(wardrobeReady&&wardrobe::tick(p,id)) continue;
  if(!wardrobeReady&&supported(id)&&!::state.temp.valid()&&safe(p))integratedRequest(17);
  if(last!=p||prior!=id){
   recent.clear();drops.clear();ready=false;state=-1;next=report=0;
   last=p;prior=id;
   char text[128];std::snprintf(text,sizeof text,"BodyMixPickup 2: model=%016llx mode=%s hatAPI=%d lootAPI=%d taskAPI=%d",
    (unsigned long long)id,supported(id)?"native":"observe",hatSwitch,loot,task);integratedLog(text);
  }
  if(ENTITY::IS_ENTITY_DEAD(p)||PED::IS_PED_IN_ANY_VEHICLE(p,0,0,0)){
   recent.clear();drops.clear();ready=false;continue;
  }
  // Do NOT reassert a pickup permission while a story script owns interaction.
  // Do not write FALSE either: let the mission determine its own permissions.
  if(activity!=3){recent.clear();drops.clear();ready=false;continue;}
  if(allow(id,true,true,hatSwitch))PLAYER::_SET_PLAYER_CAN_PICKUP_HAT(PLAYER::GET_PLAYER_INDEX(),TRUE);
  if(!wornKeysReady)continue;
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
