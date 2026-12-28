#ifndef NOMINMAX
#define NOMINMAX
#endif
#ifndef BODYMIX_TEST
#include <natives.h>
#endif
#include <algorithm>
#include <cmath>
#include <cstdio>
namespace {
using Api=uint64_t(WINAPI*)(unsigned);
Api api(){
#ifndef BODYMIX_TEST
 return integratedRequest;
#else
 auto m=GetModuleHandleW(L"protagonist-swap.dll");
 return m?reinterpret_cast<Api>(GetProcAddress(m,"BodyMixStoryV1")):nullptr;
#endif
}
Ped me(){return PLAYER::PLAYER_PED_ID();}
bool exists(Ped p){return p.valid()&&ENTITY::DOES_ENTITY_EXIST(p);}
uint64_t model(Ped p){return vh::invoke<uint64_t>(0x6DEF2C9A2589560Cull,p);}
Ped story(Entity pc){return PERSCHAR::_GET_PERSCHAR_PED_INDEX(pc);}
bool safe(Ped p){
 return exists(p)&&me()==p&&!ENTITY::IS_ENTITY_DEAD(p)&&!CAM::IS_SCREEN_FADED_OUT()
 && !STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS()&&!PED::IS_PED_IN_ANY_VEHICLE(p,0,0,0)
 && !PED::IS_PED_FALLING(p)&&!PED::IS_PED_SWIMMING(p)&&!PED::IS_PED_RAGDOLL(p)
 && !PED::IS_PED_IN_MELEE_COMBAT(p)&&!PED::IS_PED_SHOOTING(p);
}
bool control(Ped p){
 if(!exists(p))return false;
 if(me()!=p)vh::invoke<uint64_t>(0x0AB768C90340657Cull,PLAYER::GET_PLAYER_INDEX(),p,TRUE,FALSE,FALSE);
 for(int i=0;i<40&&me()!=p;i++)WAIT(50);
 return me()==p&&exists(p);
}
struct Recovery {
 Entity pc{};Ped temp{};Vector3 position{};float heading{};int hp{};
} state;
void tracePosition(const char* stage,Ped p){
 auto v=ENTITY::GET_ENTITY_COORDS(p,FALSE);
 char msg[260];
 std::snprintf(msg,sizeof msg,"Live Model Swap: %s origin=(%.2f %.2f %.2f) actual=(%.2f %.2f %.2f) collision=%d water=%d",
     stage,state.position.x,state.position.y,state.position.z,v.x,v.y,v.z,
     int(ENTITY::HAS_COLLISION_LOADED_AROUND_ENTITY(p)),int(ENTITY::IS_ENTITY_IN_WATER(p)));
 integratedLog(msg);
}
bool nearOrigin(Ped p){
 auto v=ENTITY::GET_ENTITY_COORDS(p,FALSE);
 float x=v.x-state.position.x,y=v.y-state.position.y,z=v.z-state.position.z;
 return x*x+y*y<=2.25f && std::abs(z)<=1.5f;
}
bool groundReady(Ped p){
 return ENTITY::HAS_COLLISION_LOADED_AROUND_ENTITY(p)&&!ENTITY::IS_ENTITY_IN_WATER(p)
        && !PED::IS_PED_SWIMMING(p)&&!PED::IS_PED_FALLING(p);
}
bool owns(Ped p){
 return exists(p)&&me()==p&&PERSCHAR::_IS_PERSISTENT_CHARACTER_VALID(state.pc)
    &&story(state.pc)==p&&!ENTITY::IS_ENTITY_DEAD(p)&&!PED::IS_PED_IN_ANY_VEHICLE(p,0,0,0)
    &&!STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS();
}
void place(Ped p){
 STREAMING::REQUEST_COLLISION_AT_COORD(state.position);
 ENTITY::SET_ENTITY_VELOCITY(p,Vector3{});
 ENTITY::SET_ENTITY_VISIBLE(p,TRUE);
 ENTITY::SET_ENTITY_COORDS(p,state.position,FALSE,FALSE,FALSE,FALSE,-1.f);
 ENTITY::SET_ENTITY_HEADING(p,state.heading);
}
void releaseTemp(){
 Ped p=state.temp;
 if(exists(p)&&p!=me()&&p!=story(state.pc))ENTITY::DELETE_ENTITY(reinterpret_cast<Any>(&p));
 state={};
}
// A story spawn may hand control back automatically or overwrite a teleport
// on a later frame. Check after yielding, not immediately after writing.
bool settle(Ped p){
 for(int attempt=0;attempt<3;++attempt){
  if(!owns(p))return false;
  ENTITY::FREEZE_ENTITY_POSITION(p,TRUE);
  int stable=0;
  for(int tick=0;tick<60&&owns(p);++tick){
   STREAMING::REQUEST_COLLISION_AT_COORD(state.position);
   if(!tick||!nearOrigin(p)||ENTITY::IS_ENTITY_IN_WATER(p))place(p);
   WAIT(50);
   if(!owns(p))break;
   stable=nearOrigin(p)&&groundReady(p)?stable+1:0;
   if(stable>=12)break;
  }
  if(exists(p)){
   ENTITY::FREEZE_ENTITY_POSITION(p,FALSE);
   if(owns(p))ENTITY::SET_ENTITY_VELOCITY(p,Vector3{});
  }
  if(!owns(p))return false;
  if(stable<12){tracePosition("ground timeout",p);continue;}
  for(int tick=0;tick<25;++tick){
   WAIT(50);
   if(!owns(p))return false;
   if(!nearOrigin(p)||!groundReady(p)){
    tracePosition("post-spawn drift",p);
    break;
   }
   if(tick==24)return true;
  }
 }
 return false;
}
unsigned back(uint64_t target){
 if(!PERSCHAR::_IS_PERSISTENT_CHARACTER_VALID(state.pc))return 6;
 Ped p=story(state.pc);
 if(!exists(p)&&me()==state.temp){
  for(int i=0;i<120&&me()==state.temp;i++){
   if(i%40==0)PERSCHAR::_FORCE_SPAWN_PERSCHAR(state.pc);
   WAIT(50);p=story(state.pc);if(exists(p))break;
  }
 }
 if(!exists(p)||p==state.temp|| (me()!=p&&me()!=state.temp))return 6;
 if(ENTITY::IS_ENTITY_DEAD(p))return 6;
 tracePosition("story spawn",p);
 if(me()==state.temp){
  if(!exists(state.temp)||ENTITY::IS_ENTITY_DEAD(state.temp)||PED::IS_PED_IN_ANY_VEHICLE(state.temp,0,0,0))return 6;
  place(p);
  if(!control(p))return 6;
 }
 if(!owns(p))return 6;
 // Remove the temporary ped before settling to avoid colliding with it.
 if(exists(state.temp)&&state.temp!=p&&state.temp!=me()){
  Ped tmp=state.temp;
  ENTITY::DELETE_ENTITY(reinterpret_cast<Any>(&tmp));
 }
 state.temp={};
 const int maxhp=ENTITY::GET_ENTITY_MAX_HEALTH(p,FALSE);
 if(maxhp>0&&state.hp>0)ENTITY::SET_ENTITY_HEALTH(p,std::min(maxhp,state.hp),Entity{},FALSE,FALSE);
 const bool settled=settle(p);
 const bool correct=owns(p)&&model(p)==target;
 if(exists(p))tracePosition(settled?"settled":"position not verified",p);
 state={};
 if(!settled)return 7;
 return correct?3:5;
}
unsigned run(Api call,uint64_t target){
 if(state.temp.valid()){
  if(!exists(state.temp) && me()!=state.temp){state={};return 5;}
  return back(target);
 }
 Ped old=me();
 if(!safe(old)||!call||call(1)!=target)return 4;
 for(auto hash:{0x294E68AB82610485ULL,0xAD4630A3414E9FF6ULL,0x53BB98DC221A3EDAULL,
                0x91692E90E3664484ULL,0x9D5FCC36F5C8DF0EULL,0x1070FE7F53D6DAC1ULL,
                0xB68DFF497791C813ULL,0xF9F5FD94F97BC258ULL}){
  if(!nativeExists(hash)){integratedLog("Live Model Swap: missing placement native");return 4;}
 }
 if(!groundReady(old)||!TASK::IS_PED_STILL(old)||ENTITY::IS_ENTITY_IN_AIR(old)){
  integratedLog("Live Model Swap: stand still on loaded dry ground");return 4;
 }
 auto pc=PERSCHAR::_CREATE_PERSISTENT_CHARACTER(0xD058819Fu);
 if(!pc.valid()||!PERSCHAR::_IS_PERSISTENT_CHARACTER_VALID(pc)||story(pc)!=old)return 4;
 const auto current=model(old);
 if(current==target)return 3;
 if(current!=0x95460bfdb3907738ULL&&current!=0x63073d1ee4a0783aULL)return 4;
 auto pos=ENTITY::GET_ENTITY_COORDS(old,FALSE);
 auto h=ENTITY::GET_ENTITY_HEADING(old);
 if(!std::isfinite(pos.x)||!std::isfinite(pos.y)||!std::isfinite(pos.z)||!std::isfinite(h))return 4;
 const int hp=ENTITY::GET_ENTITY_HEALTH(old);
 if(hp<=0)return 4;
 Ped temp{};
 auto spot=pos;spot.z+=0.5f;
 if(!spawnPed(current,spot,h,&temp)||!exists(temp)||temp==old)return 4;
 state={pc,temp,pos,h,hp};
 if(exists(old))tracePosition("before transfer",old);
 if(!safe(old)||!nearOrigin(old)||!groundReady(old)||!TASK::IS_PED_STILL(old)||!exists(temp)||!nearOrigin(temp)||story(pc)!=old||model(temp)!=current||api()!=call||call(1)!=target){releaseTemp();return 4;}
 ENTITY::SET_ENTITY_VISIBLE(temp,TRUE);
 if(!control(temp)){
  if(me()==old && story(pc)==old){releaseTemp();return 4;}
  return 6;
 }
 if(!safe(temp)||!nearOrigin(temp)||!groundReady(temp)||story(pc)!=old||api()!=call||call(1)!=target)return back(target);
 vh::invoke<void>(0x093C2D7884DFB077ull,pc);
 for(int i=0;i<40&&exists(story(pc));i++)WAIT(50);
 return back(target);
}
#ifndef BODYMIX_TEST
void storyTick(){
 auto call=api();
 if(!call)return;
 auto key=call(0);
 if(!key&&call(20)&&!state.temp.valid()){
  auto p=me();
  if(safe(p)&&groundReady(p)&&TASK::IS_PED_STILL(p)&&!ENTITY::IS_ENTITY_IN_AIR(p)){
   const auto current=model(p);
   if(current==0x95460bfdb3907738ULL||current==0x63073d1ee4a0783aULL)key=call(19);
  }
 }
 if(key)call(run(call,key));
}
#endif
}
