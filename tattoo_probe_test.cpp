#include <cstdint>
#include <cassert>
#define BODYMIX_TATTOO_TEST
#include "tattoo_probe.hpp"
int main(){using namespace tattoo_probe; Gate g; assert(g.ready(100,true,0));g.commit(100,true,0);assert(!g.ready(2100,true,0));assert(!g.ready(900,false,1));assert(g.ready(2100,false,1));g.commit(2100,false,1);assert(g.ready(4100,true,1));g.commit(4100,true,1);g.samples=12;assert(!g.ready(9000,false,2));assert(ids[0]==0xa28df068&&ids[1]==0xbdee046e&&shop==0x3c360116);}