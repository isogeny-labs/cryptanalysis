// Search in arrays of memberships, with row zero holding independent omissions.
constexpr int D=45;
#include "../multiset_packing_20261214/restricted.hpp"
#include <sstream>
namespace low {
constexpr int D=100;
#include "../multiset_packing_20261214/restricted.hpp"
}
using Row=array<int,13>;
int active(const Row &r){
    int s=0;
    for(int i=0;i<13;i++)if(r[i]>=0)s|=1<<i;
    return s;
}
int score(const Row &r,bool nine){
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
    if(nine){
        int missing=8-__builtin_popcount(s&7475);
        if(missing<=1 && __builtin_popcount(s&716)>2*missing)return 9999;
        if(low::cache[s].d<0)low::cache[s].setup(s);
        return low::cache[s].cost(v)?9999:0;
    }
    if(cache[s].d<0)cache[s].setup(s);
    return cache[s].cost(v);
}
int main(int argc,char **argv){
    assert(argc==7);
    ifstream hi(string(argv[1])+"/ten"),lo(string(argv[1])+"/nine"),in(argv[2]);
    mt19937 rng(stoi(argv[3]));
    int k=stoi(argv[4]),steps=stoi(argv[5]);
    for(int i=1;i<13;i++)for(int j=1;j<13;j++)if(i*j%13==1)inv[i]=low::inv[i]=j;
    for(int p=0;p<N;p++){
        int drop;
        hi>>mask[p]>>drop;
        lo>>low::mask[p];
        for(int &v:z[p])hi>>v;
        for(int &v:low::z[p])lo>>v;
        assert(hi&&lo&&mask[p]==low::mask[p]);
    }
    Row rows[58];
    int costs[58]{},total=0;
    for(int j=0;j<58;j++){
        for(int &v:rows[j])in>>v;
        assert(in);
        if(j)total+=costs[j]=score(rows[j],j<=k);
        if(costs[j])cerr<<j<<' '<<active(rows[j])<<' '<<costs[j]<<endl;
    }
    assert(total<9999);
    int best=total;
    for(int it=0;it<steps && total;it++){
        int x=1+rng()%57,y=rng()%8?rng()%58:0;
        if(rng()%2)while(!costs[x])x=k+1+rng()%(57-k);
        if(x==y)continue;
        int bit=1<<(rng()%13),old=0;
        if(rng()%3==0)bit|=1<<(rng()%13);
        Row a=rows[x],b=rows[y];
        int mode=rng()%4;
        if(mode)while(bit!=old){
            old=bit;
            for(int t=0;t<13;t++)if(bit>>t&1)for(int j:{x,y}){
                int p=rows[j][t];
                if(p<0)continue;
                int hit=mask[p];
                if(mode==1)hit&=active(rows[j]);
                if(mode==2)hit&=active(rows[x])&active(rows[y]);
                bit|=hit;
            }
        }
        for(int u=bit;u;u&=u-1)swap(a[__builtin_ctz(u)],b[__builtin_ctz(u)]);
        if(a==rows[x] || (!y&&active(b)!=8191))continue;
        int ca=score(a,x<=k);
        if(ca==9999)continue;
        int cb=y?score(b,y<=k):0;
        if(cb==9999)continue;
        int delta=ca+cb-costs[x]-costs[y];
        double temp=0.8+(17+5*(stoi(argv[3])%4))*pow(1.-(it%500000)/500000.,3);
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
