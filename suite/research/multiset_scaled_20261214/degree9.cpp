// Check the restricted columns of the degree-nine dual on every
// compatible pair of covers of the two large components.
#include <array>
#include <cassert>
#include <iostream>
#include <vector>
using namespace std;
constexpr int n=212, d=17;
using Column=array<int,d>;
using Cover=vector<int>;
int mask[n], inv[13];
Column weights[n];

void enumerate(int todo,int heavy,Cover &path,vector<Cover> &covers){
    if(!todo){
        for(int i:path)if(__builtin_popcount(mask[i]&heavy)>=2){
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
    int rows[d][8]{};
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
    for(int i=0;i<n;i++){
        cin>>mask[i];
        for(int &v:weights[i])cin>>v;
        assert(cin&&mask[i]);
    }
    vector<Cover> left,right;
    Cover path;
    enumerate(4131,4130,path,left);
    enumerate(3344,2320,path,right);
    long long count[3]={};
    for(auto &a:left)for(auto &b:right){
        int kind=test(a,b);
        count[kind]++;
        if(kind==2){
            for(int p:a)cout<<p<<' ';
            for(int p:b)cout<<p<<' ';
            cout<<'\n';
        }
    }
    cout<<left.size()<<" "<<right.size();
    for(auto x:count)cout<<" "<<x;
    cout<<'\n';
}
