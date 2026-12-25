#ifndef NOMINMAX
#define NOMINMAX
#endif
#ifndef BODYMIX_TEST
#include <natives.h>
#endif
#include <algorithm>
#include <cmath>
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
void place(Ped p){
 ENTITY::SET_ENTITY_VISIBLE(p,TRUE);
 ENTITY::SET_ENTITY_COORDS(p,state.position,FALSE,FALSE,FALSE,FALSE,-1.f);
 ENTITY::SET_ENTITY_HEADING(p,state.heading);
}
void releaseTemp(){
 Ped p=state.temp;
 if(exists(p)&&p!=me()&&p!=story(state.pc))ENTITY::DELETE_ENTITY(reinterpret_cast<Any>(&p));
 state={};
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
 if(me()==state.temp){
  if(!safe(state.temp))return 6;
  if(ENTITY::IS_ENTITY_DEAD(p))return 6;
  place(p);
  if(!control(p))return 6;
  place(p);
  int maxhp=ENTITY::GET_ENTITY_MAX_HEALTH(p,FALSE);
  if(maxhp>0&&state.hp>0)ENTITY::SET_ENTITY_HEALTH(p,std::min(maxhp,state.hp),Entity{},FALSE,FALSE);
 }
 WAIT(150);
 if(!exists(p)||me()!=p||story(state.pc)!=p)return 6;
 auto end=ENTITY::GET_ENTITY_COORDS(p,FALSE);
 float dx=end.x-state.position.x,dy=end.y-state.position.y,dz=end.z-state.position.z;
 bool nearby=dx*dx+dy*dy+dz*dz<=9.f;
 releaseTemp();
 return nearby&&model(p)==target?3:5;
}
unsigned run(Api call,uint64_t target){
 if(state.temp.valid()){
  if(!exists(state.temp) && me()!=state.temp){state={};return 5;}
  return back(target);
 }
 Ped old=me();
 if(!safe(old)||!call||call(1)!=target)return 4;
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
 if(!safe(old)||story(pc)!=old||model(temp)!=current||api()!=call||call(1)!=target){releaseTemp();return 4;}
 ENTITY::SET_ENTITY_VISIBLE(temp,TRUE);
 if(!control(temp)){
  if(me()==old && story(pc)==old){releaseTemp();return 4;}
  return 6;
 }
 if(!safe(temp)||story(pc)!=old||api()!=call||call(1)!=target)return back(target);
 vh::invoke<void>(0x093C2D7884DFB077ull,pc);
 for(int i=0;i<40&&exists(story(pc));i++)WAIT(50);
 return back(target);
}
#ifndef BODYMIX_TEST
void storyTick(){
 auto call=api();
 auto key=call(0);
 if(key)call(run(call,key));
}
#endif
}
