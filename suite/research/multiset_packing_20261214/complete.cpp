constexpr int D=45;
#include "restricted.hpp"
int score(const Col& v){
    int m=0;
    for(int p:v)m|=mask[p];
    if(cache[m].d<0)cache[m].setup(m);
    return cache[m].cost(v);
}

int main(int argc,char**argv){
    assert(argc==6);
    mt19937 rand(stoi(argv[1]));
    for(int i=1;i<13;i++)for(int j=1;j<13;j++)if(i*j%13==1)inv[i]=j;
    int first=stoi(argv[4])+1;
    Col cols[58];
    for(int i=0;i<N;i++){
        int j;
        cin>>mask[i]>>j;
        for(int &x:z[i])cin>>x;
        string rest;getline(cin,rest);
        assert(cin);
        cols[j].push_back(i);
    }
    int best=100000;
    int costs[58]={},total=0;
    for(int j=first;j<58;j++)total+=costs[j]=score(cols[j]);
    for(int it=0;it<stoi(argv[2])&&total;it++){
        int x=first+rand()%(58-first),y=rand()%(59-first);
        if(y)y+=first-1;
        if(rand()%4)while(!costs[x])x=first+rand()%(58-first);
        if(x==y)continue;
        int bits=mask[cols[x][rand()%cols[x].size()]],last=0;
        while(last!=bits){
            last=bits;
            for(int j:{x,y})for(int p:cols[j])if(mask[p]&bits)bits|=mask[p];
        }
        Col a,b;
        for(int p:cols[x])((bits&mask[p])?b:a).push_back(p);
        for(int p:cols[y])((bits&mask[p])?a:b).push_back(p);
        if(!y){
            int scope=0;
            for(int p:b)scope|=mask[p];
            if(scope!=8191)continue;
        }
        int ca=score(a),cb=y?score(b):0,delta=ca+cb-costs[x]-costs[y];
        double temp=1.0+38*pow(1.-(it%200000)/200000.,3);
        if(delta>0&&double(rand())/rand.max()>=exp(-delta/temp))continue;
        total+=delta;
        cols[x]=a;cols[y]=b;costs[x]=ca;costs[y]=cb;
        if(total<best){
            best=total;
            ofstream out(argv[3]);
            for(int j=0;j<58;j++){
                out<<int(j>stoi(argv[5]));
                for(int p:cols[j])out<<' '<<p;
                out<<'\n';
            }
            if(best<600)cout<<it<<' '<<best<<endl;
        }
    }
    cout<<"best "<<best<<endl;
}
