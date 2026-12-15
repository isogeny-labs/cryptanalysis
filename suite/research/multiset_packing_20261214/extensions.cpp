constexpr int D=100;
#include "restricted.hpp"
constexpr int L=7475;
long long counts[8192];
vector<int> cand[13];
void extend(int s,Col &v,int start){
    if(cache[s].d<0)cache[s].setup(s);
    if(cache[s].cost(v))return;
    counts[s]++;
    cout<<s;
    for(int p:v)cout<<' '<<p;
    cout<<'\n';
    for(int i=start;i<13;i++)if(!(L>>i&1)){
        int k=0;
        for(int p:v)k+=mask[p]>>i&1;
        if(k==1)extend(s|(1<<i),v,i+1);
        if(!k)for(int p:cand[i])if(!(mask[p]&s)){
            v.push_back(p);
            extend(s|(1<<i),v,i+1);
            v.pop_back();
        }
    }
}
#include <sstream>
int main(int argc,char**argv){
    assert(argc==2);
    for(int i=1;i<13;i++)for(int j=1;j<13;j++)if(i*j%13==1)inv[i]=j;
    for(int p=0;p<N;p++){
        cin>>mask[p];
        for(int &x:z[p])cin>>x;
        assert(cin);
        for(int i=0;i<13;i++)if(mask[p]>>i&1)cand[i].push_back(p);
    }
    for(int t=-1;t<13;t++)if(t<0||(L>>t&1)){
        int scope=t<0?L:L^(1<<t);
        ifstream f(string(argv[1])+"/"+to_string(scope));
        string line;
        while(getline(f,line)&&f.peek()!=EOF){
            istringstream is(line);
            Col v;
            int p;
            while(is>>p)v.push_back(p);
            extend(scope,v,0);
        }
        for(int i=0;i<8192;i++)if((i&L)==scope&&counts[i])
            cerr<<t<<" "<<(i^scope)<<" "<<counts[i]<<endl;
    }
}
