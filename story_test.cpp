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
static Vector3 pos[4]={{},{123,-456,31,0},{123,-456,31,0},{123,-456,31,0}};
static bool frozen=false, autoReturn=false,wet=false, still=true, collision=true, available=true;
static int ticks=0,driftAt=-1,collisionAt=-1,requests=0;
void integratedLog(const char*){}
bool nativeExists(uint64_t){return available;}
void waitTick(){
 if(player.id!=3)return;
 ++ticks;
 if(ticks==driftAt)pos[3]={-1100,812,-23,0};
 if(ticks==collisionAt)collision=true;
}
#define WAIT(ms) waitTick()
namespace TASK{bool IS_PED_STILL(Ped){return still;}}
namespace PLAYER {Ped PLAYER_PED_ID(){return player;} int GET_PLAYER_INDEX(){return 0;}}
namespace ENTITY{
 bool DOES_ENTITY_EXIST(Ped p){return p.valid();}
 bool IS_ENTITY_DEAD(Ped){return false;}
 Vector3 GET_ENTITY_COORDS(Ped p,int){return pos[p.id];}
 bool HAS_COLLISION_LOADED_AROUND_ENTITY(Ped p){return p.id!=3||collision;}
 bool IS_ENTITY_IN_WATER(Ped p){return wet||pos[p.id].z<0;}
 bool IS_ENTITY_IN_AIR(Ped){return false;}
 void FREEZE_ENTITY_POSITION(Ped,int value){frozen=value;}
 void SET_ENTITY_VELOCITY(Ped,Vector3 v){assert(v.z==0);}
 float GET_ENTITY_HEADING(Ped){return 0;}
 int GET_ENTITY_HEALTH(Ped){return 70;}
 int GET_ENTITY_MAX_HEALTH(Ped,int){return 100;}
 void SET_ENTITY_HEALTH(Ped,int hp,Entity,int,int){assert(hp==70);}
 void SET_ENTITY_VISIBLE(Ped,int){}
 void SET_ENTITY_COORDS(Ped p,Vector3 v,int,int,int,int,float){pos[p.id]=v;}
 void SET_ENTITY_HEADING(Ped,float){}
 void DELETE_ENTITY(Any a){auto p=*reinterpret_cast<Ped*>(a);assert(p.id==2&&p!=player&&p!=lead);deleted++;}
}
namespace PERSCHAR{
 Entity _CREATE_PERSISTENT_CHARACTER(unsigned){return {4};}
 bool _IS_PERSISTENT_CHARACTER_VALID(Entity){return true;}
 Ped _GET_PERSCHAR_PED_INDEX(Entity){return lead;}
 void _FORCE_SPAWN_PERSCHAR(Entity){if(respawn){lead={3};pos[3]={-600,750,-10,0};if(autoReturn)player=lead;}}
}
namespace CAM{bool IS_SCREEN_FADED_OUT(){return false;}}
namespace STREAMING{void REQUEST_COLLISION_AT_COORD(Vector3 v){assert(v.x==123&&v.y==-456&&v.z==31);++requests;}bool IS_PLAYER_SWITCH_IN_PROGRESS(){return false;}}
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

 player=lead={1};wrong=false;autoReturn=true;driftAt=18;ticks=0;
 assert(run(request,vicki)==3&&player==lead&&!frozen);
 assert(pos[3].x==123&&pos[3].y==-456&&pos[3].z==31&&ticks>40);
 player=lead={1};driftAt=6;ticks=0;collision=false;collisionAt=21;
 assert(run(request,vicki)==3&&ticks>=55&&!frozen&&pos[3].x==123);
 player=lead={1};collision=false;collisionAt=-1;ticks=0;
 assert(run(request,vicki)==7&&!frozen&&ticks==181);
 player=lead={1};collision=true;wet=true;
 assert(run(request,vicki)==4&&player.id==1);wet=false;
 still=false;assert(run(request,vicki)==4);still=true;
 available=false;assert(run(request,vicki)==4);available=true;
 autoReturn=false;driftAt=19;ticks=0;
 assert(run(request,vicki)==3&&pos[3].z==31&&!frozen&&requests>0);
}
