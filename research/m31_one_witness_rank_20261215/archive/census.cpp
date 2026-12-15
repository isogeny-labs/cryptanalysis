// Forward-only census for the public M31 interval factor base.
// No target inputs. Each global sign pair is enumerated once.
#include <algorithm>
#include <array>
#include <cassert>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <vector>
using F=uint64_t;
constexpr F p=(1ULL<<31)-1, r=2147505293;
constexpr unsigned limit=256;
struct Point { F x=p,y=0; };
F mul(F a,F b){F z=a*b; F s=(z&p)+(z>>31);return s>=p?s-p:s;}
F sub(F a,F b){return a<b?a+p-b:a-b;}
F power(F x,F e){F y=1;for(;e;e>>=1,x=mul(x,x))if(e&1)y=mul(y,x);return y;}
Point neg(Point a){return {a.x,sub(0,a.y)};}
Point add(Point a,Point b){
  if(a.x==p)return b;
  if(b.x==p)return a;
  F u=sub(b.y,a.y),v=sub(b.x,a.x);
  if(v==0){
    if(u || a.y==0)return {};
    u=(3*mul(a.x,a.x)+2)%p; v=2*a.y%p;
  }
  F s=mul(u,power(v,p-2)), x=sub(sub(mul(s,s),a.x),b.x);
  return {x,sub(mul(s,sub(a.x,x)),a.y)};
}
F choose(unsigned n,unsigned k){F v=1;for(unsigned j=1;j<=k;j++)v=v*(n+1-j)/j;return v;}
struct Census{
  unsigned B,m;
  std::vector<Point> pts;
  std::vector<uint8_t> count;
  std::array<F,limit> uniq{};
  unsigned indices[6]{};
  F seen=0, zeros=0, unique=0;
  bool second=false;
  Census(unsigned b,unsigned k):B(b),m(k),count(p,0){
    assert(B<=limit && m<=6 && m>=2 && m<=B);
    for(F x=0;pts.size()<B;x++){
      F t=(mul(mul(x,x),x)+2*x+14)%p, y=power(t,(p+1)/4);
      if(mul(y,y)==t){assert(y);pts.push_back({x,y});}
    }
  }
  void visit(F x,unsigned j){
    if(!second){
      seen++;
      if(x==p){zeros++;return;}
      if(count[x]<2)count[x]++;
    }else if(x!=p && count[x]==1){
      unique++;
      for(unsigned k=0;k<m-1;k++)uniq[indices[k]]++;
      uniq[j]++;
    }
  }
  // The last summand contributes both signs. Batch-invert the distinct-x denominators.
  void finish(Point a,unsigned start){
    F prefix[limit],prod=1;
    for(unsigned j=start;j<B;j++){
      prefix[j]=prod;
      if(a.x!=p && a.x!=pts[j].x)prod=mul(prod,sub(pts[j].x,a.x));
    }
    prod=power(prod,p-2);
    for(unsigned j=B;j-->start;){
      Point b=pts[j];
      if(a.x==p || a.x==b.x){
        visit(add(a,b).x,j);visit(add(a,neg(b)).x,j);
      }else{
        F inv=mul(prefix[j],prod);
        prod=mul(prod,sub(b.x,a.x));
        for(F y:{b.y,sub(0,b.y)}){
          F s=mul(sub(y,a.y),inv);
          visit(sub(sub(mul(s,s),a.x),b.x),j);
        }
      }
    }
    assert(prod==1);
  }
  void walk(Point a,unsigned start,unsigned depth){
    if(depth==m-1){finish(a,start);return;}
    for(unsigned j=start;j<=B-(m-depth);j++){
      assert(depth<6);
      indices[depth]=j;
      walk(add(a,pts[j]),j+1,depth+1);
      if(depth)walk(add(a,neg(pts[j])),j+1,depth+1);
    }
  }
  void run(){
    walk({},0,0);
    assert(seen==(choose(B,m)<<(m-1)));
    second=true;
    walk({},0,0);
    F support=0,singles=0,check=0;
    for(auto n:count){support+=n!=0; singles+=n==1;}
    for(unsigned j=0;j<B;j++)check+=uniq[j];
    assert(singles==unique && check==m*unique);
    F D=choose(B-1,m-1)<<(m-1);
    F least=*std::min_element(uniq.begin(),uniq.begin()+B);
    double gamma=std::max(0.,2.*least/D-1.);
    std::cout<<std::setprecision(12)<<"m="<<m<<" B="<<B<<" last_x="<<pts.back().x
      <<"\nsigned_rows="<<2*seen<<" identity_rows="<<2*zeros
      <<" distinct_targets="<<2*support+(zeros>0)<<" isolated_rows="<<2*unique
      <<"\nrows_per_column="<<2*D<<" min_isolated_per_column="<<2*least
      <<" gamma_lower="<<gamma<<" escape_constant="<<gamma*seen/r
      <<"\ncolumn_x,isolated_signed_rows\n";
    for(unsigned j=0;j<B;j++)std::cout<<pts[j].x<<","<<2*uniq[j]<<"\n";
    std::cout<<std::flush;
  }
};
int main(){
  for(F d=2;d*d<=r;d++)assert(r%d);
  Point a{1,814455902},acc{};
  assert(mul(a.y,a.y)==17);
  for(F e=r;e;e>>=1,a=add(a,a))if(e&1)acc=add(acc,a);
  assert(acc.x==p);
  Census(128,4).run();
  Census(215,4).run();
  Census(36,6).run();
  return 0;
}
