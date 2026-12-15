// Enumerate every affine frame. Memoize the support of each affine interpolant.
#include <array>
#include <cassert>
#include <iostream>
#include <vector>
using namespace std;
using Row = array<int,10>;
using Frame = array<int,4>;

int main(){
    int n;
    cin >> n;
    assert(n>=4 && n<=57);
    vector<Row> data(n);
    vector<int> weight(n);
    for(int i=0;i<n;i++){
        auto &p=data[i];
        p[0]=1;
        for(int k=1;k<=3;k++){
            cin >> p[k];
            assert(cin && p[k]>=0 && p[k]<13);
            weight[i]+=p[k]!=0;
        }
        int m=4;
        for(int j=1;j<=3;j++)for(int k=j;k<=3;k++)p[m++]=p[j]*p[k]%13;
    }
    int inv[13]={};
    for(int i=1;i<13;i++)for(int j=1;j<13;j++)if(i*j%13==1)inv[i]=j;
    vector<array<int,6>> cache(13*13*13*13);
    int valid=0, best=100000, ties=0, total=0;
    Frame chosen{};
    for(int a=0;a<n;a++)for(int b=a+1;b<n;b++)
    for(int c=b+1;c<n;c++)for(int d=c+1;d<n;d++){
        total++;
        Frame frame{a,b,c,d};
        Row m[4]={data[a],data[b],data[c],data[d]};
        int j=0;
        for(;j<4;j++){
            int i=j;
            while(i<4 && !m[i][j])i++;
            if(i==4)break;
            swap(m[i],m[j]);
            int scale=inv[m[j][j]];
            for(int k=j;k<10;k++)m[j][k]=scale*m[j][k]%13;
            for(int r=0;r<4;r++)if(r!=j && m[r][j]){
                int h=13-m[r][j];
                for(int k=j;k<10;k++)m[r][k]=(m[r][k]+h*m[j][k])%13;
            }
        }
        if(j!=4)continue;
        valid++;
        int cost=n*(n-1)/2+n-4;
        for(int i=0;i<n;i++)cost+=weight[i];
        for(int i:frame)cost-=weight[i];
        for(int k=4;k<10;k++){
            int u=m[0][k],v=m[1][k],w=m[2][k],z=m[3][k];
            int &s=cache[((u*13+v)*13+w)*13+z][k-4];
            if(!s){
                s=(u!=0)+(v!=0)+(w!=0)+(z!=0);
                for(auto &p:data)s+=(u+v*p[1]+w*p[2]+z*p[3])%13!=p[k];
            }
            cost+=s;
        }
        if(cost<best){best=cost;chosen=frame;ties=0;}
        if(cost==best)ties++;
    }
    assert(ties>0);
    cout << total << ' ' << valid << ' ' << ties << ' ' << best;
    for(int x:chosen)cout << ' ' << x;
    cout << '\n';
}
