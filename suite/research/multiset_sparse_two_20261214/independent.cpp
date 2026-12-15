// Independent enumeration on determinant sites using reciprocal vectors.
#include <array>
#include <cassert>
#include <iostream>
#include <vector>
using namespace std;
using V = array<int,3>;
V sub(V x,V y){
    for(int i=0;i<3;++i)x[i]-=y[i];
    return x;
}
V cross(V a,V b){
    return {a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]};
}
int dot(V a,V b){return a[0]*b[0]+a[1]*b[1]+a[2]*b[2];}
int mod(int x){return (x%13+13)%13;}
int main(){
    int n;
    while(cin>>n){
        vector<V> p(n);
        for(auto &v:p)for(auto &c:v)cin>>c;
        int valid=0,best=100000,ties=0;
        array<int,4> winner{};
        for(int d=3;d<n;d++)for(int c=2;c<d;c++)
        for(int b=1;b<c;b++)for(int a=0;a<b;a++){
            V x=sub(p[b],p[a]),y=sub(p[c],p[a]),z=sub(p[d],p[a]);
            V r=cross(y,z),s=cross(z,x),t=cross(x,y);
            int det=mod(dot(x,r));
            if(!det)continue;
            valid++;
            int inv=1;
            while(inv*det%13!=1)inv++;
            int cost=n*(n-1)/2;
            for(int k=0;k<n;k++)if(k!=a && k!=b && k!=c && k!=d){
                cost++;
                for(int v:p[k])cost+=v!=0;
            }
            for(int i=0;i<3;i++)for(int j=i;j<3;j++){
                auto q=[&](int k){return p[k][i]*p[k][j];};
                V slope{};
                for(int l=0;l<3;l++){
                    int value=(q(b)-q(a))*r[l]+(q(c)-q(a))*s[l]+(q(d)-q(a))*t[l];
                    slope[l]=mod(inv*value);
                    cost+=slope[l]!=0;
                }
                int intercept=mod(q(a)-dot(slope,p[a]));
                cost+=intercept!=0;
                for(int k=0;k<n;k++)cost+=(q(k)-intercept-dot(slope,p[k]))%13!=0;
            }
            array<int,4> f{a,b,c,d};
            if(cost<best){best=cost;ties=0;winner=f;}
            if(cost==best){ties++;winner=min(winner,f);}
        }
        cout<<valid<<' '<<ties<<' '<<best;
        for(int x:winner)cout<<' '<<x;
        cout<<'\n';
    }
}
