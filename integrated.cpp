#define NOMINMAX
#include <natives.h>
// Resolve SDK imports only after the host has loaded ViceHook.
#define SDK_CORE(X) X(scriptRegister) X(scriptWait) X(nativeInit) X(nativePush64) X(nativeCall) X(nativeExists) X(spawnPed) X(worldGetAll)
#define SDK_OPTIONAL(X) X(pedWornKeys) X(outfitSave) X(outfitApply) X(outfitRelease) X(pedWornEquip) X(pedWornRemove) X(itemInfoHas) X(itemCount) X(shopItems)
#define SLOT(n) extern "C" { decltype(&n) slot_##n asm("__imp_" #n) = nullptr; }
SDK_CORE(SLOT)
SDK_OPTIONAL(SLOT)
static bool wardrobeReady=false, wornKeysReady=false;
static uint64_t (WINAPI *integratedRequest)(unsigned);
static void (*integratedLog)(const char*);
#include "story.cpp"
#include "wardrobe.hpp"
#include "tattoo_probe.hpp"
#include "clean_body.hpp"
#include "pickup.cpp"
extern "C" int startBodyMix(decltype(integratedRequest) request,decltype(integratedLog) logger){
 auto vh=GetModuleHandleW(L"ViceHook.dll");
 if(!vh)return 0;
 if(GetModuleHandleW(L"BodyMixStory.asi")||GetModuleHandleW(L"BodyMixPickup.asi"))return -2;
 HMODULE self{};
 if(!GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS|GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    reinterpret_cast<LPCWSTR>(&startBodyMix),&self))return -1;
#define LINK(n) slot_##n=reinterpret_cast<decltype(&n)>(GetProcAddress(vh,#n)); if(!slot_##n)return -1;
 SDK_CORE(LINK)
#undef LINK
#define OPTIONAL(n) slot_##n=reinterpret_cast<decltype(&n)>(GetProcAddress(vh,#n));
 SDK_OPTIONAL(OPTIONAL)
#undef OPTIONAL
 wornKeysReady=slot_pedWornKeys!=nullptr;
 wardrobeReady=wornKeysReady&&slot_outfitSave&&slot_outfitApply&&slot_outfitRelease&&slot_pedWornEquip&&slot_pedWornRemove;
 integratedRequest=request;integratedLog=logger;
 if(wardrobeReady)wardrobe::initFolder(self);
 logger(wardrobeReady?"BodyMix Lite 2.6.9.2: full wardrobe SDK":wornKeysReady?"BodyMix Lite 2.6.9.2: partial wardrobe SDK; persistence disabled":"BodyMix Lite 2.6.9.2: compatibility SDK; persistence and worn-key observation disabled");
 slot_scriptRegister(self,pickup::loop);
 return wardrobeReady?1:2;
}
