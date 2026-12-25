#define BODYMIX_TEST
#include <windows.h>
#include <cassert>
#include <cstdint>
using Any=uint64_t;
struct Entity{int id=0;bool valid()const{return id!=0;}bool operator==(Entity b)const{return id==b.id;}bool operator!=(Entity b)const{return id!=b.id;}};
using Ped=Entity;
struct Vector3{float x,y,z,w;};
constexpr uint64_t mandy=0x95460bfdb3907738ULL,vicki=0x63073d1ee4a0783aULL;
static Entity player{1},lead{1};
static bool spawn=true,hand=true,ret=true,respawn=true,inCar=false,stale=false,wrong=false;
static int removed=0,deleted=0;
static uint64_t WINAPI request(unsigned){return stale?0:vicki;}
#define GetModuleHandleW(x) ((HMODULE)1)
#define GetProcAddress(m,n) (&request)
#define WAIT(ms) ((void)0)
namespace PLAYER {Ped PLAYER_PED_ID(){return player;} int GET_PLAYER_INDEX(){return 0;}}
namespace ENTITY{
 bool DOES_ENTITY_EXIST(Ped p){return p.valid();}
 bool IS_ENTITY_DEAD(Ped){return false;}
 Vector3 GET_ENTITY_COORDS(Ped,int){return {1,2,3,0};}
 float GET_ENTITY_HEADING(Ped){return 0;}
 int GET_ENTITY_HEALTH(Ped){return 70;}
 int GET_ENTITY_MAX_HEALTH(Ped,int){return 100;}
 void SET_ENTITY_HEALTH(Ped,int hp,Entity,int,int){assert(hp==70);}
 void SET_ENTITY_VISIBLE(Ped,int){}
 void SET_ENTITY_COORDS(Ped,Vector3,int,int,int,int,float){}
 void SET_ENTITY_HEADING(Ped,float){}
 void DELETE_ENTITY(Any a){auto p=*reinterpret_cast<Ped*>(a);assert(p.id==2&&p!=player&&p!=lead);deleted++;}
}
namespace PERSCHAR{
 Entity _CREATE_PERSISTENT_CHARACTER(unsigned){return {4};}
 bool _IS_PERSISTENT_CHARACTER_VALID(Entity){return true;}
 Ped _GET_PERSCHAR_PED_INDEX(Entity){return lead;}
 void _FORCE_SPAWN_PERSCHAR(Entity){if(respawn)lead={3};}
}
namespace CAM{bool IS_SCREEN_FADED_OUT(){return false;}}
namespace STREAMING{bool IS_PLAYER_SWITCH_IN_PROGRESS(){return false;}}
namespace PED{
 bool IS_PED_IN_ANY_VEHICLE(Ped,int,int,int){return inCar;}
 bool IS_PED_FALLING(Ped){return false;}bool IS_PED_SWIMMING(Ped){return false;}
 bool IS_PED_RAGDOLL(Ped){return false;}bool IS_PED_IN_MELEE_COMBAT(Ped){return false;}
 bool IS_PED_SHOOTING(Ped){return false;}
}
namespace vh{
 template<typename T>T invoke(uint64_t id,Ped p){
 if(id==0x093C2D7884DFB077ull){assert(player.id==2);removed++;lead={};}
 return T(p.id==3&&!wrong?vicki:mandy);
 }
 template<typename T>T invoke(uint64_t,int,Ped p,int,int,int){
 if(p.id==2?hand:ret)player=p;return T(0);}
}
bool spawnPed(uint64_t,Vector3,float,Ped* out){*out={2};return spawn;}
#include "story.cpp"
int main(){
 inCar=true;assert(run(request,vicki)==4);inCar=false;
 spawn=false;assert(run(request,vicki)==4);spawn=true;
 stale=true;assert(run(request,vicki)==4);stale=false;
 hand=false;assert(run(request,vicki)==4);hand=true;
 assert(removed==0&&deleted==1);
 respawn=false;assert(run(request,vicki)==6&&player.id==2&&deleted==1);
 respawn=true;ret=false;assert(run(request,vicki)==6&&player.id==2&&deleted==1);
 ret=true;assert(run(request,vicki)==3&&player==lead&&deleted==2&&removed==1);
 assert(run(request,vicki)==3&&removed==1);
 player=lead={1};wrong=true;assert(run(request,vicki)==5&&player==lead&&deleted==3);
}
