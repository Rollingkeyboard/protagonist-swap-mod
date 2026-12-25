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
// A game handle is never written to disk. Only replay keys on the original body.
inline bool replay(Ped p,const Record& r,uint64_t epoch){
 auto ready=[&]{return safe(p)&&model(p)==r.model&&integratedRequest(10)==r.model&&
  integratedRequest(12)==epoch&&integratedRequest(13)==r.look;};
 Record now;
 if(!ready()||!readPlayer(p,r.model,r.look,now))return false;
 if(now.checksum==r.checksum)return true;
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
   if(!same){extra=k.item;break;}
  }
  lastItem=extra;
  ok=extra&&ready()&&pedWornRemove(p,extra)&&ready()&&readPlayer(p,r.model,r.look,now);
 }
 ok=ok&&now.checksum==r.checksum;
 if(!ok){
  char msg[180];
  std::snprintf(msg,sizeof msg,"BodyMix Lite 2.6.7: key replay incomplete last=%08x have=%llu want=%llu",lastItem,now.count,r.count);
  integratedLog(msg);
 }
 if(!ok&&ready()&&!outfitApply(p,backup))integratedLog("BodyMix Lite 2.6.7: rollback failed");
 outfitRelease(backup);
 return ok;
}
}
