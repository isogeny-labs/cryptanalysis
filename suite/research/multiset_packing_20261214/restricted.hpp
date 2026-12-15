// Eliminate the omitted sites, then check for forced zero heights.
#include <algorithm>
#include <array>
#include <cassert>
#include <cmath>
#include <fstream>
#include <iostream>
#include <random>
#include <vector>
using namespace std;
constexpr int N=295;
using V=array<int,D>;
using Col=vector<int>;
int mask[N],inv[13];
V z[N];
struct Test {
    int d=-1;
    vector<V> weights;
    void setup(int scope){
        V piv[D]{};
        for(int p=0;p<N;p++)if(!(scope&mask[p])){
            V a=z[p];
            for(int j=0;j<D;j++){
                int c=a[j]%13;
                if(!c)continue;
                if(!piv[j][j]){
                    for(int k=j;k<D;k++)piv[j][k]=a[k]*inv[c]%13;
                    break;
                }
                for(int k=j+1;k<D;k++)a[k]+=(13-c)*piv[j][k];
            }
        }
        d=0;
        for(int j=0;j<D;j++)if(!piv[j][j])d++;
        if(!d)return;
        weights.resize(N);
        for(int p=0;p<N;p++)if(scope&mask[p]){
            V a=z[p];
            int r=0;
            for(int j=0;j<D;j++){
                int c=a[j]%13;
                if(!piv[j][j])weights[p][r++]=c;
                else if(c)for(int k=j+1;k<D;k++)a[k]+=(13-c)*piv[j][k];
            }
        }
    }
    int cost(const Col &v)const{
        if(!d)return 0;
        int a[D][14]{};
        for(int j=0;j<int(v.size());j++)for(int i=0;i<d;i++)a[i][j]=weights[v[j]][i];
        int h=0,cols=v.size();
        for(int j=0;j<cols;j++){
            int i=h;
            while(i<d&&!a[i][j])i++;
            if(i==d)continue;
            swap(a[h],a[i]);
            for(i=0;i<d;i++)if(i!=h&&a[i][j]){
                int c=13-a[i][j]*inv[a[h][j]]%13;
                for(int k=j;k<cols;k++)a[i][k]=(a[i][k]+c*a[h][k])%13;
            }
            h++;
        }
        // A singleton row in reduced echelon form forces a zero.
        int bad=0;
        for(int i=0;i<h;i++){
            int nz=0;
            for(int j=0;j<cols;j++)nz+=a[i][j]!=0;
            bad+=nz==1;
        }
        return bad?100+10*bad+max(0,d-cols):0;
    }
};
Test cache[8192];
