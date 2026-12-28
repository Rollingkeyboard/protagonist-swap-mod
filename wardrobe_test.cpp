#define NOMINMAX
#include <windows.h>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <algorithm>
struct Ped {int v;bool valid()const{return v!=0;}bool operator!=(Ped b)const{return v!=b.v;}};
struct VhWornKey{uint32_t item,category;uint8_t key[12];uint32_t hasKey;};
struct {Ped temp;} state{};
constexpr uint64_t m=0x95460bfdb3907738ULL,v=0x63073d1ee4a0783aULL;
uint64_t id=m,epoch=0,timeMs=0,look=0;
bool mission=false,fade=false,fail=false;
namespace ENTITY {bool IS_ENTITY_DEAD(Ped){return false;}}
namespace CAM {bool IS_SCREEN_FADED_OUT(){return fade;}}
bool safe(Ped){return !fade;}
uint64_t events[2]{};
bool manual=false,nativeMode=false;
uint64_t integratedRequest(unsigned op){if(op==18)return nativeMode;if(op==16){if(!manual)return 0;manual=false;return id;}if(op==14||op==15)return events[op-14];return op==10?id:op==11?(mission?0:id):op==12?epoch:look;}
void integratedLog(const char* s){puts(s);}
#define GetTickCount64 fakeNow
uint64_t fakeNow(){return timeMs;}
unsigned part=10,tint=7,saves=0,calls=0,partCategory=1;
uint64_t model(Ped){return id;}
unsigned reject=0;
int pedWornKeys(Ped,VhWornKey* out,int){
 for(unsigned i=0;i<25;i++){
  auto& k=out[i];k.item=i?1000+i:part;k.category=i?i+1:partCategory;
  if(i||!part)continue;
  k.hasKey=1;memcpy(k.key,&part,4);k.key[5]=tint;k.key[11]=255;
 }
 return 25;
}
bool pedWornRemove(Ped,uint32_t i){
 if(i!=part)return false;
 part=0;return true;
}
bool pedWornEquip(Ped,const uint8_t* key){
 unsigned item;memcpy(&item,key,4);if(item==reject)return false;if(item==part)return true;
 part=item;tint=key[5];return true;
}
unsigned outfitSave(Ped){++saves;return part*100+tint;}
bool outfitApply(Ped,unsigned h){++calls;if(fail||h/100==reject)return false;part=h/100;tint=h%100;return true;}
void outfitRelease(unsigned){}
#include "wardrobe.hpp"
void run(int n=20){while(n--){timeMs+=300;wardrobe::tick({1},id);}}
int main(int argc,char** argv){setvbuf(stdout,nullptr,_IONBF,0);
 { using namespace wardrobe;
   Record clothed, stripped, dress;clothed.count=2;clothed.pieces[0].item=1;clothed.pieces[0].category=0x3F50F104;clothed.pieces[1].item=2;clothed.pieces[1].category=0x917311A8;
   stripped.count=1;stripped.pieces[0].item=3;stripped.pieces[0].category=0x768BC00A;
   dress.count=1;dress.pieces[0].item=4;dress.pieces[0].category=0xE067789F;
   assert(coverage(clothed)==3&&coverage(stripped)==0&&coverage(dress)==3);
   assert(losesCoverage(clothed,stripped)&&!losesCoverage(clothed,dress));
   auto accessorized=clothed;accessorized.count=3;accessorized.pieces[2].item=5;accessorized.pieces[2].category=0x9925C067;
   assert(sameExceptPickup(clothed,accessorized)&&!sameExceptPickup(clothed,stripped));
 }
 if(argc==3){
  wardrobe::folder=std::wstring(argv[2],argv[2]+strlen(argv[2]));
  std::string mode=argv[1];
  if(mode=="seed"){
   run();part=83;run();run(200);assert(saves==2);
   id=v;part=52;run();part=53;run();return 0;
  }
  if(mode=="native-read"){
   nativeMode=true;part=77;tint=6;run(65);assert(part==77&&tint==6&&calls==0);
   id=v;part=78;tint=5;run(60);assert(part==78&&tint==5&&calls==0);
   return 0;
  }
  part=77;
  if(mode=="fail")reject=83;
  if(mode=="corrupt"){
   auto f=_wfopen(wardrobe::pathFor(id,0,false).c_str(),L"wb");assert(f);fputs("bad",f);fclose(f);
  }
  run(65);
  if(mode=="read"){
   assert(part==83);manual=true;run();assert(part==10);
   manual=true;run();assert(part==83);
  }else assert(part==10);
  id=v;part=77;run(60);assert(part==53);
  return 0;
 }

 run();assert(saves==1);run(200);assert(saves==1); ++epoch;run();assert(calls==0);
 tint=3;run(31);assert(saves==2);
 ++epoch;tint=0;run();assert(tint==3&&calls==1);
 id=v;part=20;run();mission=true;part=99;run(35);
 fade=true;run(3);fade=false;run();assert(part==99);mission=false;run(40);assert(part==20);
 id=m;run();assert(part==10&&tint==3);
 ++epoch;fail=true;part=77;run(60);
 assert(calls==4&&part==10&&tint==3); // stale handle, current keys before previous
 ++epoch;fail=false;run();assert(part==10);
 mission=false;++look;part=41;run();assert(part==41);
 ++epoch;part=0;run();assert(part==41);

 for(auto character:{m,v}){
  id=character;++look;part=id==m?45:52;tint=2;run();
  auto &ev=events[id==v];
  unsigned old=part, count=saves;
  for(int i=0;i<5;++i){ev+=4;part=90+i;run(15);}
  assert(saves==count);
  ev+=0x100000002ULL;run(48);
  assert(part==old&&tint==2);
  ev+=4;run(5);tint=9;ev=((ev+0x100000000ULL)&~3ULL)|3;
  run(50);++epoch;tint=0;run();
  assert(part==old&&tint==9);
  ev+=4;run(2);
  tint=6;part=old+1;ev+=0x100000000ULL;run(2);
  part=75;tint=0;ev=((ev+0x100000000ULL)&~3ULL)|2;
  run(52);assert(part==old+1&&tint==6);
  ++epoch;tint=0;run();assert(part==old+1&&tint==6);
  // Same item, wrong variant. A failed handle must not select the older look.
  ++epoch;tint=1;fail=true;run(45);assert(part==old+1&&tint==6);
  ++epoch;part=80;fail=false;run();assert(part==old+1&&tint==6);
  // Both handle and current item unavailable. Use verified previous instead.
  reject=old+1;++epoch;part=88;run(65);assert(part==old&&tint==9);reject=0;
 }
 // Actual tracker regression: a stable stripped observation must restore, not save.
 id=m;++look;partCategory=0x3F50F104;part=51;tint=2;run(30);
 auto count=saves;auto applyCount=calls;
 part=0;run(50);
 assert(part==51&&calls==applyCount+1&&saves==count);
 // A new epoch preserving the same appearance must not apply at all.
 applyCount=calls;++epoch;run(30);assert(calls==applyCount); // A forced costume during a mission must never be overwritten or persisted.
 auto beforeApply=calls;auto beforeSave=saves;mission=true;++epoch;part=88;run(40);
 assert(part==88&&calls==beforeApply&&saves==beforeSave);
 ++epoch;part=89;run(40);assert(part==89&&calls==beforeApply&&saves==beforeSave);
 mission=false;run(45);assert(part==51&&saves==beforeSave);
 // Native mode: game-selected appearance survives a rebuild and fallback signal.
 nativeMode=true;++look;part=62;tint=4;run(35);auto nativeCalls=calls;
 ++epoch;part=63;tint=5;run(40);assert(part==63&&tint==5&&calls==nativeCalls);
 events[0]=((events[0]+0x100000000ULL)&~3ULL)|2;part=64;tint=6;run(40);assert(part==64&&calls==nativeCalls);
 events[0]=((events[0]+0x100000000ULL)&~3ULL)|3;run(40);
 manual=true;part=70;run(40);assert(part==64&&calls==nativeCalls+1);
 mission=true;++epoch;part=90;run(50);assert(part==90&&calls==nativeCalls+1);
 mission=false;run(50);assert(part==90&&calls==nativeCalls+1);
 // Reproduce the observed regression: a real outfit changes to an unclassified
 // garment or a temporarily stripped state. Native mode must not replay.
 for(auto character:{m,v}){
  id=character;++look;part=91;tint=4;partCategory=0x3F50F104;run(50);
  auto nCalls=calls;auto nSaves=saves;
  part=92;partCategory=0x768BC00A;run(90);assert(part==92&&calls==nCalls&&saves==nSaves);
  part=0;run(90);assert(part==0&&calls==nCalls&&saves==nSaves);
  part=93;partCategory=0x3F50F104;run(50);assert(part==93&&calls==nCalls&&saves==nSaves+1);
  manual=true;part=94;run(50);assert(part==93&&calls==nCalls+1);
 }
}

