#include <cassert>
#include <cstdint>
#include <cstdio>
#include <vector>
#include <algorithm>
struct Ped{int n;bool valid()const{return n!=0;}bool operator!=(const Ped& p)const{return n!=p.n;}};
struct VhWornKey{uint32_t item,category;uint8_t key[12];uint32_t hasKey;};
struct {Ped temp;} state{};
constexpr uint64_t M=0x95460bfdb3907738ULL,V=0x63073d1ee4a0783aULL;
uint64_t key=M,timeMs=0,epoch=1;bool native=true,roam=true,stable=true,catalog=true,baseReady=false,sceneActive=false;
uint64_t integratedRequest(unsigned op){if(op==10)return key;if(op==11)return roam?key:0;if(op==18)return native;return 0;}
uint64_t model(Ped){return key;}bool safe(Ped){return stable;}void integratedLog(const char*s){puts(s);}
#define GetTickCount64 fakeNow
uint64_t fakeNow(){return timeMs;}
std::vector<uint32_t> worn,confirmed;
unsigned removals=0;
int pedWornKeys(Ped,VhWornKey*out,int cap){if(worn.size()>unsigned(cap))return -1;for(unsigned i=0;i<worn.size();i++){out[i].item=worn[i];out[i].hasKey=1;}return worn.size();}
bool itemInfoHas(uint32_t id){return catalog&&(id==0x487e402d||id==0x4a020d97||id==55);}
bool pedWornRemove(Ped,uint32_t id){++removals;auto at=std::find(worn.begin(),worn.end(),id);if(at==worn.end())return false;worn.erase(at);return true;}
auto slot_pedWornKeys=pedWornKeys;auto slot_itemInfoHas=itemInfoHas;auto slot_pedWornRemove=pedWornRemove;
extern "C" int bodymix_clean_observe(uint64_t k,const uint32_t* pairs,uint32_t n){assert(k==V&&n>=16&&pairs[0]!=0);return 1;}
extern "C" int bodymix_clean_candidates(uint64_t k,uint32_t*out,uint32_t cap){assert(k==key&&cap>=3);out[0]=k==M?0xa28df068:0x56c8472f;out[1]=k==M?0xbdee046e:0x9349b1d7;out[2]=55;return 3;}
extern "C" int bodymix_clean_confirm(uint64_t k,const uint32_t*ids,uint32_t n){assert(k==key);confirmed.assign(ids,ids+n);return 1;}
extern "C" int bodymix_clean_ready(uint64_t k,uint32_t*out,uint32_t cap){assert(k==key&&cap>=confirmed.size());if(k==M&&!baseReady&&!sceneActive)return -1;std::copy(confirmed.begin(),confirmed.end(),out);return confirmed.size();}
extern "C" uint64_t bodymix_clean_epoch(){return epoch;}
extern "C" int bodymix_clean_scene_due(uint64_t k){return k==key&&sceneActive;}
#include "clean_body.hpp"
void tick(unsigned n=8){while(n--){timeMs+=1000;clean_body::tick({1},key);}}
void setup(uint32_t a,uint32_t b){worn={a,b,55,56};for(unsigned i=0;i<22;i++)worn.push_back(100+i);}
bool has(uint32_t id){return std::find(worn.begin(),worn.end(),id)!=worn.end();}
int main(){setup(0xa28df068,0xbdee046e);catalog=false;tick();assert(removals==0&&confirmed.empty());catalog=true;tick();assert(removals==0&&confirmed.size()==2);baseReady=true;roam=false;tick();assert(removals==0);roam=true;tick();assert(removals==2&&has(55)&&has(56)&&!has(0xa28df068)&&!has(0xbdee046e));tick(10);assert(removals==2);key=V;++epoch;baseReady=false;setup(0x56c8472f,0x9349b1d7);tick();assert(removals==4&&has(55)&&has(56)&&!has(0x56c8472f)&&!has(0x9349b1d7));tick(10);assert(removals==4);
 // Same ped, same epoch; native re-dress puts one default back.
 worn.push_back(0x56c8472f);roam=false;tick(12);assert(removals==4&&has(0x56c8472f));
 roam=true;tick(12);assert(removals==5&&!has(0x56c8472f)&&has(55)&&has(56));
 // New session with both defaults again, still without a verified BASE.
 ++epoch;setup(0x56c8472f,0x9349b1d7);tick(12);assert(removals==7&&has(55)&&has(56)&&!has(0x56c8472f)&&!has(0x9349b1d7));
 // Back to Mandy: BASE-first behavior not bypassed.
 key=M;++epoch;setup(0xa28df068,0xbdee046e);tick(12);assert(removals==7);baseReady=true;tick(12);assert(removals==9&&has(55)&&has(56));
 // Same Mandy ped: an ordinary out-of-roam change stays guarded, but a
 // verified native scene can use the existing exact-item native removal.
 worn.push_back(0xa28df068);roam=false;baseReady=false;tick(10);
 assert(removals==9&&has(0xa28df068));
 sceneActive=true;tick(10);assert(removals==10&&!has(0xa28df068)&&has(55)&&has(56));
 worn.push_back(0xbdee046e);tick(10);assert(removals==11&&!has(0xbdee046e)&&has(55)&&has(56));
 sceneActive=false;worn.push_back(0xa28df068);tick(10);
 assert(removals==11&&has(0xa28df068));
 puts("Clean Body SDK gate, native removal, redress, reload and verified scene regressions passed");}
