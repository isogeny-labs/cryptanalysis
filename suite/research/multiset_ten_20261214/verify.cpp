// Independent exact verification. No synthesis code, floating point or solver.
#include <algorithm>
#include <array>
#include <cassert>
#include <iostream>
#include <string>
#include <unordered_map>
#include <vector>
using namespace std;
constexpr int n=295;
constexpr int X=4130,Y=2320; // fibers (1,5,12) and (4,8,11)
constexpr int first=X|1|8|64|128, large=X|Y|1|1024;
using Row=array<int,n>;
int masks[n],cost[n][13];
vector<Row> monomials;

int mod(int x){return (x%13+13)%13;}

void read_sites(){
    int p[n][3];
    for(int i=0;i<n;i++){
        for(int &v:p[i])cin>>v;
        cin>>masks[i];
        for(int &v:cost[i])cin>>v;
        assert(cin);
    }
    Row unit{};
    unit.fill(1);
    // Build all u^a v^b r^c of degree <= 10.
    Row u=unit;
    for(int a=0;a<=10;a++){
        Row v=u;
        for(int b=0;b<=10-a;b++){
            Row r=v;
            for(int c=0;c<=10-a-b;c++){
                monomials.push_back(r);
                for(int i=0;i<n;i++)r[i]=r[i]*p[i][2]%13;
            }
            for(int i=0;i<n;i++)v[i]=v[i]*p[i][1]%13;
        }
        for(int i=0;i<n;i++)u[i]=u[i]*p[i][0]%13;
    }
    assert(monomials.size()==286);
}

vector<Row> checks(int scope){
    vector<Row> rows=monomials;
    vector<int> pivots,free;
    for(int i=0;i<n;i++)if(masks[i]&scope){
        int h=pivots.size(),j=h;
        while(j<int(rows.size()) && !rows[j][i])j++;
        if(j==int(rows.size())){free.push_back(i);continue;}
        pivots.push_back(i);
        swap(rows[h],rows[j]);
        int inv=1;
        while(inv*rows[h][i]%13!=1)inv++;
        for(int k=i;k<n;k++)rows[h][k]=rows[h][k]*inv%13;
        for(int s=h+1;s<int(rows.size());s++){
            int f=13-rows[s][i];
            if(f!=13)for(int k=i;k<n;k++)rows[s][k]=(rows[s][k]+f*rows[h][k])%13;
        }
    }
    vector<Row> result;
    for(int col:free){
        Row r{};
        r[col]=1;
        for(int j=int(pivots.size())-1;j>=0;j--){
            int sum=0;
            for(int k=pivots[j]+1;k<n;k++)sum+=r[k]*rows[j][k];
            r[pivots[j]]=mod(-sum);
        }
        for(auto &m:monomials){
            int sum=0;
            for(int i=0;i<n;i++)sum+=m[i]*r[i];
            assert(sum%13==0);
        }
        result.push_back(r);
    }
    return result;
}

struct Bucket{
    int least=1000000;
    long long count=0;
};

struct Enumerator{
    const int scope;
    vector<Row> dual;
    vector<int> choices[13],path;
    int price[n]={};
    unordered_map<string,Bucket> table;
    long long left=0,right=0,hits=0;
    int least=1000000;
    explicit Enumerator(int s):scope(s),dual(checks(s)){
        for(int i=0;i<n;i++){
            assert(!(masks[i]&first) || !(masks[i]&~first));
            for(int t=0;t<13;t++)if(scope&masks[i]&(1<<t)){
                choices[t].push_back(i);
                price[i]+=cost[i][t];
            }
        }
    }
    void visit(int remaining,bool store,bool heavy,int total){
        if(remaining){
            int t=31-__builtin_clz(unsigned(remaining));
            for(int i:choices[t]){
                int m=masks[i]&scope;
                if(m&~remaining)continue;
                path.push_back(i);
                bool meets=__builtin_popcount(masks[i]&(store?X:Y))>=2;
                visit(remaining^m,store,heavy||meets,total+price[i]);
                path.pop_back();
            }
            return;
        }
        if(!heavy)return;
        string key;
        for(auto &v:dual){
            int sum=0;
            for(int i:path)sum+=v[i];
            key.push_back(char(mod(store?sum:-sum)));
        }
        if(store){
            left++;
            auto &b=table[key];
            b.count++;
            b.least=min(b.least,total);
        }else{
            right++;
            auto it=table.find(key);
            if(it==table.end())return;
            hits+=it->second.count;
            least=min(least,it->second.least+total);
        }
    }
};

int main(){
    read_sites();
    cout<<"mask,surplus,checks,left,right,matches,min_price\n";
    for(int s=1;s<8192;s++){
        int w=__builtin_popcount(s&(4|8|64|512))+2*bool(s&128)-2-2*__builtin_popcount(large&~s);
        if(w<=0)continue;
        Enumerator e(s);
        e.visit(s&first,true,false,0);
        e.visit(s&~first,false,false,0);
        assert(!e.hits || e.least>=10*w);
        cout<<s<<','<<w<<','<<e.dual.size()<<','<<e.left<<','<<e.right<<','<<e.hits<<','<<(e.hits?e.least:-1)<<'\n';
    }
}
