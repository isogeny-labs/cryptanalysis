// Check the restricted columns of the degree-nine dual on every
// compatible pair of covers of the two large components.
#include <array>
#include <cassert>
#include <iostream>
#include <vector>
using namespace std;
int n,d;
constexpr int limit=295;
using Column=array<int,64>;
using Cover=vector<int>;
int full[limit],mask[limit], inv[13];
Column weights[limit];

void enumerate(int todo,int heavy,Cover &path,vector<Cover> &covers){
    if(!todo){
        for(int i:path)if(__builtin_popcount(full[i]&heavy)>=2){
            covers.push_back(path);
            return;
        }
        return;
    }
    for(int i=0;i<n;i++)if((mask[i]&(todo&-todo)) && !(mask[i]&~todo)){
        path.push_back(i);
        enumerate(todo^mask[i],heavy,path,covers);
        path.pop_back();
    }
}

int test(const Cover &a,const Cover &b){
    int m=a.size()+b.size();
    assert(m<=8);
    // Echelon rows, then remove pivots from earlier rows. One weight
    // forced to zero rules out a scaled indicator on this support.
    int rows[64][8]{};
    for(int j=0;j<m;j++){
        int p=j<int(a.size())?a[j]:b[j-a.size()];
        for(int k=0;k<d;k++)rows[k][j]=weights[p][k];
    }
    int h=0;
    for(int j=0;j<m;j++){
        int i=h;
        while(i<d && !rows[i][j])i++;
        if(i==d)continue;
        swap(rows[h],rows[i]);
        int scale=inv[rows[h][j]];
        for(int r=0;r<d;r++)if(r!=h&&rows[r][j]){
            int c=13-rows[r][j]*scale%13;
            for(int k=j;k<m;k++)rows[r][k]=(rows[r][k]+c*rows[h][k])%13;
        }
        h++;
    }
    if(h==m)return 0;
    for(int i=0;i<h;i++){
        int nonzero=0;
        for(int j=0;j<m;j++)nonzero+=rows[i][j]!=0;
        if(nonzero==1)return 1;
    }
    return 2;
}

int main(){
    for(int i=1;i<13;i++)for(int j=1;j<13;j++)if(i*j%13==1)inv[i]=j;
    int scope;
    cin>>n>>d>>scope;
    assert(n<=limit && d<=64);
    for(int i=0;i<n;i++){
        cin>>full[i];
        mask[i]=full[i]&scope;
        for(int j=0;j<d;j++)cin>>weights[i][j];
        assert(cin);
    }
    vector<Cover> left,right;
    Cover path;
    enumerate(scope&4131,4130,path,left);
    enumerate(scope&3344,2320,path,right);
    long long count[3]={};
    for(auto &a:left)for(auto &b:right){
        int kind=test(a,b);
        count[kind]++;
        if(kind==2){
            for(int p:a)cout<<p<<' ';
            for(int p:b)cout<<' '<<p;
            cout<<'\n';
        }
    }
    cout<<left.size()<<" "<<right.size();
    for(auto x:count)cout<<" "<<x;
    cout<<'\n';
}
