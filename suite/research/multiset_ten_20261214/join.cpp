// Join covers by their first sixteen dependencies, checking the rest on hits.
#include <algorithm>
#include <array>
#include <cassert>
#include <cstdint>
#include <iostream>
#include <unordered_map>
#include <vector>
using namespace std;
constexpr int cap=45;
using Site=int;
using Path=array<int,14>;
int scope,weight,leftmask,d,n,mask[455],z[455][cap];
vector<Site> choices[13];
unordered_multimap<uint64_t,Path> index_;
long long hits=0,counts[2]={};

template<bool left>
void visit(int todo,Path &p,int depth){
    if(todo){
        for(auto i:choices[__builtin_ctz(todo)])if((mask[i]&todo)==mask[i]){
            p[depth]=i;
            visit<left>(todo^mask[i],p,depth+1);
        }
        return;
    }
    ++counts[left];
    p[depth]=-1;
    uint64_t code=0;
    for(int k=0;k<min(d,16);k++){
        int val=0;
        for(int j=0;j<depth;j++)val+=z[p[j]][k];
        code=13*code+(left?val:(13*13-val))%13;
    }
    if(!left){
        index_.emplace(code,p);
        return;
    }
    auto [start,end]=index_.equal_range(code);
    for(auto it=start;it!=end;it++){
        auto &q=it->second;
        bool ok=true;
        for(int k=16;k<d;k++){
            int val=0;
            for(int j=0;j<depth;j++)val+=z[p[j]][k];
            for(int j=0;q[j]>=0;j++)val+=z[q[j]][k];
            if(val%13){ok=false;break;}
        }
        if(!ok)continue;
        ++hits;
        cout<<scope<<" "<<weight;
        for(int j=0;j<depth;j++)cout<<" "<<p[j];
        for(int j=0;q[j]>=0;j++)cout<<" "<<q[j];
        cout<<"\n";
    }
}

int main(){
    cin>>scope>>weight>>leftmask>>d>>n;
    assert(d<=cap && n<=455);
    for(int i=0;i<n;i++){
        cin>>mask[i];
        if(!mask[i])continue;
        assert(!(mask[i]&leftmask) || !(mask[i]&~leftmask));
        for(int k=0;k<d;k++)cin>>z[i][k];
        for(int j=0;j<13;j++)if(mask[i]>>j&1)choices[j].push_back(i);
    }
    assert(cin);
    Path path{};
    visit<false>(scope^leftmask,path,0);
    visit<true>(leftmask,path,0);
    cerr<<scope<<' '<<weight<<' '<<d<<' '<<counts[1]<<' '<<counts[0]<<' '<<hits<<"\n";
}
