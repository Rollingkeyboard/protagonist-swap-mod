#pragma once
#include <cstring>
#include <string>
namespace wardrobe {
inline std::wstring folder;
inline void initFolder(HMODULE mod){
 wchar_t path[4096]{};
 auto n=GetModuleFileNameW(mod,path,4096);
 if(!n||n>=4096)return;
 std::wstring file(path,n);
 folder=file.substr(0,file.find_last_of(L"\\/")+1)+L"BodyMixLooks";
}
struct Record {
 uint64_t version=0x314b4f4f4c584d42ULL,model{},look{},count{};
 VhWornKey pieces[128]{};
 uint64_t checksum{};
};
inline uint64_t digest(const Record& r){
 auto p=reinterpret_cast<const unsigned char*>(&r);
 uint64_t h=14695981039346656037ULL;
 for(size_t i=0;i<offsetof(Record,checksum);i++)h=(h^p[i])*1099511628211ULL;
 return h;
}
inline bool validKey(const VhWornKey& k){
 return k.hasKey==1&&k.item&&k.key[11]==255&&!memcmp(k.key,&k.item,4);
}
inline bool readPlayer(Ped p,uint64_t id,uint64_t look,Record& r){
 r=Record{};r.model=id;r.look=look;
 int n=pedWornKeys(p,r.pieces,128);
 if(n<16||n>128)return false;
 r.count=n;
 for(int i=0;i<n;++i){
  auto& k=r.pieces[i];
  if(!validKey(k)){k.hasKey=0;memset(k.key,0,sizeof k.key);}
 }
 std::sort(r.pieces,r.pieces+n,[](auto& a,auto& b){return memcmp(&a,&b,sizeof a)<0;});
 r.checksum=digest(r);
 return true;
}
inline std::wstring pathFor(uint64_t id,uint64_t look,bool previous){
 return folder+(id==0x95460bfdb3907738ULL?L"\\Mandy-":L"\\Vicki-")+std::to_wstring(look)+(previous?L".previous":L".current");
}
inline bool readDisk(uint64_t id,uint64_t look,bool prev,Record& r){
 if(folder.empty())return false;
 auto f=CreateFileW(pathFor(id,look,prev).c_str(),GENERIC_READ,FILE_SHARE_READ,nullptr,OPEN_EXISTING,0,nullptr);
 if(f==INVALID_HANDLE_VALUE)return false;
 Record x;DWORD n{};
 bool ok=GetFileSize(f,nullptr)==sizeof x&&ReadFile(f,&x,sizeof x,&n,nullptr)&&n==sizeof x;
 CloseHandle(f);
 if(!ok||x.version!=Record{}.version||x.model!=id||x.look!=look||x.count<16||x.count>128||x.checksum!=digest(x))return false;
 for(unsigned i=0;i<x.count;i++)if(x.pieces[i].hasKey&&!validKey(x.pieces[i]))return false;
 r=x;return true;
}
inline bool writeOne(const Record& r,bool prev){
 if(folder.empty())return false;
 CreateDirectoryW(folder.c_str(),nullptr);
 auto dest=pathFor(r.model,r.look,prev);
 auto temp=dest+L"."+std::to_wstring(GetCurrentProcessId())+L".tmp";
 HANDLE f=CreateFileW(temp.c_str(),GENERIC_WRITE,0,nullptr,CREATE_ALWAYS,FILE_ATTRIBUTE_NORMAL,nullptr);
 if(f==INVALID_HANDLE_VALUE)return false;
 DWORD n{};
 bool ok=WriteFile(f,&r,sizeof r,&n,nullptr)&&n==sizeof r&&FlushFileBuffers(f);
 CloseHandle(f);
 if(ok&&MoveFileExW(temp.c_str(),dest.c_str(),MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH))return true;
 DeleteFileW(temp.c_str());return false;
}
inline bool persist(const Record& r,bool recovering=false){
 Record old;
 if(readDisk(r.model,r.look,false,old)){
  if(old.checksum==r.checksum)return true;
  if(!recovering&&!writeOne(old,true))return false;
 }
 return writeOne(r,false);
}
inline bool contains(const Record& r,const VhWornKey& k){
 for(unsigned i=0;i<r.count;i++)if(!memcmp(&r.pieces[i],&k,sizeof k))return true;
 return false;
}
 // Only known outer-garment categories count; skin, underwear and accessories do not.
 inline unsigned clothingCategory(uint32_t c){
  switch(c){
   case 0x1B3E549C:case 0xD0C4E8D3:case 0xC4F25EB5:
   case 0xB7174333:case 0x2530336D:case 0x1D36A415:
   case 0x3F50F104:case 0xCDC8E407:case 0xC18815D6:
   case 0x690FFEE0:case 0x2CAA4535:case 0x332E92D8:
   case 0x70D4BE6A:case 0x0818A780:case 0x7C3C43E7:
   case 0xB82D0DBA:case 0xAD664D61:case 0x53D302D9:
   case 0xE06D30CE:case 0xECE2D351:case 0x9DEBFCC2:
   case 0x485EE834:case 0x52B16A2E:case 0x995B4F19:
   case 0xAC641C9A:case 0x69BE105F:case 0x58FED40C:return 1;
   case 0x1D4C528A:case 0xC9A23663:case 0xAED56539:
   case 0x917311A8:case 0x49C12CE0:case 0xF5D208E9:
   case 0xA0E3AB7F:case 0xDAB87ACE:case 0xFC364CF7:return 2;
   case 0xE067789F:case 0xF6DA9DB6:case 0x98647411:
   case 0x596DBAB8:case 0xF6D4976D:
   case 0x1FA32872:case 0x12E116B2:case 0xDBF778A1:return 3;
   default:return 0;
  }
 }
 inline unsigned coverage(const Record& r){
  unsigned m=0;for(unsigned i=0;i<r.count;i++)if(r.pieces[i].item)m|=clothingCategory(r.pieces[i].category);return m;
 }
 inline bool losesCoverage(const Record& from,const Record& to){
  return (coverage(from)&~coverage(to))!=0;
 }
 inline bool pickupAccessory(uint32_t c){
  switch(c){
   case 0x9925C067:case 0x1D79B81C:case 0xF9C3EB12:
   case 0xD49A5421:case 0xBE054C73:case 0x1C1DD8CE:
   case 0x7A4CDFC3:case 0xBD36AE49:case 0x3599A872:return true;
   default:return false;
  }
 }
 inline bool sameExceptPickup(const Record& a,const Record& b){
  for(unsigned i=0;i<a.count;i++)if(!pickupAccessory(a.pieces[i].category)&&!contains(b,a.pieces[i]))return false;
  for(unsigned i=0;i<b.count;i++)if(!pickupAccessory(b.pieces[i].category)&&!contains(a,b.pieces[i]))return false;
  return true;
 }
// A game handle is never written to disk. Only replay keys on the original body.
inline bool replay(Ped p,const Record& r,uint64_t epoch){
 auto ready=[&]{return safe(p)&&model(p)==r.model&&integratedRequest(10)==r.model&&
  integratedRequest(11)==r.model&&integratedRequest(12)==epoch&&integratedRequest(13)==r.look;};
 Record now;
 if(!ready()||!readPlayer(p,r.model,r.look,now))return false;
 if(now.checksum==r.checksum)return true;
 if(losesCoverage(now,r)){integratedLog("BodyMix Wardrobe Fix: unsafe replay refused (coverage loss)");return false;}
 for(unsigned i=0;i<r.count;i++)if(!contains(now,r.pieces[i])&&!validKey(r.pieces[i]))return false;
 auto backup=outfitSave(p);
 if(!backup)return false;
 bool ok=true;
 uint32_t lastItem=0;
 for(unsigned i=0;i<r.count&&ok;i++){
  auto& k=r.pieces[i];
  if(contains(now,k))continue;
  lastItem=k.item;
  // ViceHook reports success without equipping an already worn item ID.
  // For a different pack variant replace only that item in the same slot.
  for(unsigned j=0;j<now.count;j++){
   const auto& old=now.pieces[j];
   if(old.item!=k.item)continue;
   ok=old.category==k.category&&validKey(old)&&!contains(r,old)&&ready()&&pedWornRemove(p,k.item);
   break;
  }
  ok=ok&&ready()&&validKey(k)&&pedWornEquip(p,k.key)&&ready()&&readPlayer(p,r.model,r.look,now);
 }
 // Remove only keyed extras after all desired items have loaded. Never strip a ped.
 for(int n=0;ok&&now.checksum!=r.checksum&&n<32;n++){
  for(unsigned i=0;i<r.count;i++)if(!contains(now,r.pieces[i]))ok=false;
  if(!ok)break;
  uint32_t extra=0;
  for(unsigned i=0;i<now.count;i++){
   auto& k=now.pieces[i];
   if(contains(r,k)||!validKey(k))continue;
   bool same=false;
   for(unsigned j=0;j<r.count;j++)if(r.pieces[j].item==k.item)same=true;
   if(!same && !(clothingCategory(k.category)&~coverage(r))){extra=k.item;break;}
  }
  lastItem=extra;
  ok=extra&&ready()&&pedWornRemove(p,extra)&&ready()&&readPlayer(p,r.model,r.look,now);
 }
 ok=ok&&now.checksum==r.checksum;
 if(!ok){
  char msg[180];
  std::snprintf(msg,sizeof msg,"BodyMix Lite 2.6.9.2: key replay incomplete last=%08x have=%llu want=%llu",lastItem,now.count,r.count);
  integratedLog(msg);
 }
 if(!ok&&ready()&&!outfitApply(p,backup))integratedLog("BodyMix Lite 2.6.9.2: rollback failed");
 outfitRelease(backup);
 return ok;
}
}
