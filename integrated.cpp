#define NOMINMAX
#include <natives.h>
// Resolve SDK imports only after Darner has loaded ViceHook.
#define SDK(X) X(scriptRegister) X(scriptWait) X(nativeInit) X(nativePush64) X(nativeCall) X(nativeExists) X(spawnPed) X(worldGetAll) X(pedWornKeys) X(outfitSave) X(outfitApply) X(outfitRelease) X(pedWornEquip) X(pedWornRemove)
#define SLOT(n) extern "C" { decltype(&n) slot_##n asm("__imp_" #n) = nullptr; }
SDK(SLOT)
static uint64_t (WINAPI *integratedRequest)(unsigned);
static void (*integratedLog)(const char*);
#include "story.cpp"
#include "wardrobe.hpp"
#include "pickup.cpp"
extern "C" int startBodyMix(decltype(integratedRequest) request,decltype(integratedLog) logger){
 auto vh=GetModuleHandleW(L"ViceHook.dll");
 if(!vh)return 0;
 if(GetModuleHandleW(L"BodyMixStory.asi")||GetModuleHandleW(L"BodyMixPickup.asi"))return -2;
 HMODULE self{};
 if(!GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS|GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    reinterpret_cast<LPCWSTR>(&startBodyMix),&self))return -1;
#define LINK(n) slot_##n=reinterpret_cast<decltype(&n)>(GetProcAddress(vh,#n)); if(!slot_##n)return -1;
 SDK(LINK)
 integratedRequest=request;integratedLog=logger;
 wardrobe::initFolder(self);
 slot_scriptRegister(self,pickup::loop);
 return 1;
}
