// Search in arrays of memberships, with row zero holding independent omissions.
constexpr int D=45;
#include "../multiset_packing_20261214/restricted.hpp"
#include <sstream>
using Row=array<int,13>;
int active(const Row &r){
    int s=0;
    for(int i=0;i<13;i++)if(r[i]>=0)s|=1<<i;
    return s;
}
int score(const Row &r){
    int s=active(r);
    Col v;
    int used=0;
    for(int i=0;i<13;i++)if(r[i]>=0 && !(used>>i&1)){
        int p=r[i];
        int hit=s&mask[p];
        for(int b=hit;b;b&=b-1)if(r[__builtin_ctz(b)]!=p)return 9999;
        v.push_back(p);
        used|=hit;
    }
    if(cache[s].d<0)cache[s].setup(s);
    return cache[s].cost(v);
}
int main(int argc,char **argv){
    assert(argc==7);
    ifstream raw(argv[1]),in(argv[2]);
    mt19937 rng(stoi(argv[3]));
    int first=stoi(argv[4]),steps=stoi(argv[5]);
    for(int i=1;i<13;i++)for(int j=1;j<13;j++)if(i*j%13==1)inv[i]=j;
    for(int p=0;p<N;p++){
        int drop;
        raw>>mask[p]>>drop;
        for(int &v:z[p])raw>>v;
        assert(raw);
    }
    Row rows[58];
    int costs[58]{},total=0;
    for(int j=0;j<58;j++){
        string line;
        getline(in,line);
        istringstream fields(line);
        rows[j].fill(-1);
        int p;
        fields>>p;
        while(fields>>p)for(int i=0;i<13;i++)if(mask[p]>>i&1){
            assert(rows[j][i]<0);
            rows[j][i]=p;
        }
        if(j>=first){
            total+=costs[j]=score(rows[j]);
            if(costs[j])cerr<<j<<' '<<active(rows[j])<<' '<<costs[j]<<endl;
        }
    }
    int best=total;
    for(int it=0;it<steps && total;it++){
        int x=first+rng()%(58-first),y=rng()%5?first+rng()%(58-first):0;
        if(rng()%3)while(!costs[x])x=first+rng()%(58-first);
        if(x==y)continue;
        int bit=1<<(rng()%13),old=0;
        if(rng()%2)while(bit!=old){
            old=bit;
            for(int t=0;t<13;t++)if(bit>>t&1)for(int j:{x,y}){
                int p=rows[j][t];
                if(p>=0)bit|=mask[p];
            }
        }
        Row a=rows[x],b=rows[y];
        for(int k=bit;k;k&=k-1)swap(a[__builtin_ctz(k)],b[__builtin_ctz(k)]);
        if(!y && active(b)!=8191)continue;
        int ca=score(a);
        if(ca==9999)continue;
        int cb=y?score(b):0;
        if(cb==9999)continue;
        int delta=ca+cb-costs[x]-costs[y];
        double temp=0.6+26*pow(1.-(it%200000)/200000.,3);
        if(delta>0 && double(rng())/rng.max()>=exp(-delta/temp))continue;
        rows[x]=a;rows[y]=b;
        costs[x]=ca;costs[y]=cb;total+=delta;
        if(total<best){
            best=total;
            ofstream out(argv[6]);
            for(auto &r:rows){
                for(int t=0;t<13;t++)out<<(t?" ":"")<<r[t];
                out<<'\n';
            }
        }
    }
    cout<<best<<endl;
}
