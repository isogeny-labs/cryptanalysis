constexpr int D=100;
#include "../multiset_packing_20261214/restricted.hpp"
constexpr int L=7475;
Col cand[13],support;
int base;
bool projection;
long long hits[8192],tested;
void extend(int s,int next){
    Test &t=cache[s];
    if(t.d<0)t.setup(s);
    if(t.cost(support))return;
    ++hits[s];
    if(projection || (s&588)){
        cout<<s;
        for(int p:support)cout<<' '<<p;
        cout<<'\n';
    }
    for(int j=next;j<10;j++)if(588>>j&1){
        int k=0;
        for(int p:support)k+=mask[p]>>j&1;
        if(k==1)extend(s|(1<<j),j+1);
        if(!k)for(int p:cand[j])if(!(mask[p]&s)){
            support.push_back(p);
            extend(s|(1<<j),j+1);
            support.pop_back();
        }
    }
}
void walk(int todo,int met){
    if(!todo){
        if(met==3){
            ++tested;
            extend(base,projection?13:0);
        }
        return;
    }
    for(int p:cand[__builtin_ctz(todo)]){
        int z=mask[p]&base;
        if(z&~todo)continue;
        int flags=(__builtin_popcount(mask[p]&4130)>=2 && (z&4130)?1:0)
                 |(__builtin_popcount(mask[p]&2320)>=2 && (z&2320)?2:0);
        support.push_back(p);
        walk(todo^z,met|flags);
        support.pop_back();
    }
}
int main(int argc,char**argv){
    assert(argc==3 || argc==4);
    projection=argc==4;
    for(int a=1;a<13;a++)for(int b=1;b<13;b++)if(a*b%13==1)inv[a]=b;
    for(int i=0;i<N;i++){
        cin>>mask[i];
        for(auto &x:z[i])cin>>x;
        assert(cin);
        for(int j=0;j<13;j++)if(mask[i]>>j&1)cand[j].push_back(i);
    }
    int id=0;
    for(int s=0;s<=L;s++)if((s&L)==s && __builtin_popcount(s)==6){
        if(id++%stoi(argv[2])!=stoi(argv[1]))continue;
        base=s|128;
        tested=0;
        walk(base,0);
        cerr<<base<<" dim "<<cache[base].d<<" tried "<<tested<<" base "<<hits[base]<<endl;
        for(int t=1;t<=588;t++)if((t&588)==t&&hits[base|t])cerr<<t<<" "<<hits[base|t]<<endl;
    }
}
