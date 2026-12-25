#include "integrated.cpp"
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
