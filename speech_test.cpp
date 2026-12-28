#include "integrated.cpp"
// Standalone speech test: clean-body bridge is deliberately unavailable.
extern "C" int bodymix_clean_observe(uint64_t,const uint32_t*,uint32_t){return 0;}
extern "C" int bodymix_clean_candidates(uint64_t,uint32_t*,uint32_t){return 0;}
extern "C" int bodymix_clean_confirm(uint64_t,const uint32_t*,uint32_t){return 0;}
extern "C" int bodymix_clean_ready(uint64_t,uint32_t*,uint32_t){return 0;}
extern "C" uint64_t bodymix_clean_epoch(){return 0;}

#include <cassert>
int main(){
 using namespace pickup::speech;
 ownerA=45;ownerB=60;
 const uint64_t p[]={45,60,100},npc[]={45,61,0},conv[]={24,45,60,1},zero=0,one=1;
 observe(ids[0],p,3,&zero);observe(ids[0],npc,3,&one);
 observe(ids[2],conv,4,nullptr);
 observe(ids[3],nullptr,0,nullptr);
 observe(ids[2],conv,2,nullptr);
 assert(count(0,0)==1&&count(1,0)==1&&count(0,2)==1&&count(1,2)==0);
 assert(unmatched==2&&rejected[0]==1&&rejected[1]==0);
}
