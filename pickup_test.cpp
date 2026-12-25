#define TEST_PICKUP
#include "pickup.cpp"
#include <cassert>
int main(){
 using namespace pickup;
 Piece p{};p.category=0x9925C067;p.item=1234;p.hasKey=1;
 memcpy(p.key,&p.item,4);p.key[11]=255;
 assert(valid(p)&&kind(p.category)==1);
 for(auto id:{0x95460bfdb3907738ULL,0x63073d1ee4a0783aULL}){
  assert(allow(id,true,true,true));
  assert(!allow(id,true,true,false));
  assert(!allow(id,false,true,true));
  assert(!allow(id,true,false,true));
 }
 assert(!allow(0,true,true,true));
 Seen s{{},p,{},500,{}};
 assert(lost(s,700,25,false,{}));
 assert(!lost(s,700,0,false,{}));
 assert(!lost(s,700,25,true,{}));
 assert(!lost(s,700,25,false,{6,0,0,0}));
 assert(!lost(s,1400,25,false,{}));
 p.category=0xD49A5421;assert(valid(p)&&kind(p.category)==2);
 p.key[11]=0;assert(!valid(p));
 p.key[11]=255;p.category=0x119F1244;assert(!valid(p));
 assert(supported(0x95460bfdb3907738ULL)&&supported(0x63073d1ee4a0783aULL)&&!supported(0));
}
