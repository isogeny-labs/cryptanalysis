// No curve inputs or inverse lookup. Read only aggregate counts.
import {readFileSync,writeFileSync} from "node:fs";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
const r=2147505293n, unit=10n**12n;
const raw=readFileSync("pairs.txt","utf8");
assert.equal(createHash("sha256").update(raw).digest("hex"),"18e8505658aa038a4b940f7cad05023ed62c3cc05f6eebb129e4ce61453500cc");
const range=n=>Array.from({length:n+1},(_,i)=>i);
const sum=a=>a.reduce((x,y)=>x+y,0);
function C(n,k){
  if(k<0||k>n)return 0;
  let t=1;
  for(let i=1;i<=k;i++){t=t*(n+1-i)/i;assert(Number.isSafeInteger(t));}
  return t;
}
const H=[16,0,8,4,6,4,5]; // 16 times the maximal mass used for each active weight
for(const [m,L] of [[4,4],[6,8]]){
  const n=C(L,m-1);
  const maxima=range(L).map(g=>Math.max(...range(g).map(a=>
    4*(n-C(g,m-1))+sum(range(m-1).map(k=>k%2?C(a,k)*C(g-a,m-1-k)*H[k+1]:0)))));
  assert.equal(Math.max(...maxima),H[m]*n);
  console.log("anchor",m,"denominator",16*n,"maxima",maxima.join(" "));
}
function quota(nums){
  const B=nums.length-1, rates=nums.map(BigInt);
  const f=Array(B+1).fill(0n); f[0]=unit;
  for(let t=1;t<=200000;t++){
    for(let d=B;d>0;d--){
      assert(f[d-1]>=f[d]);
      f[d]+=rates[d]*(f[d-1]-f[d])/r;
    }
    if(f[B]*100n>=99n*unit)return [t,String(f[B])];
  }
  throw Error("quota above cap");
}
const output=["m,B,d,minimum_forced,noncoordinate_d1,projection_only,active_only"];
for(const cell of raw.trim().split(/(?=^m=)/m)){
  const {m,B,D,distinct:T,rows:N,isolated:U}=Object.fromEntries(
    Array.from(cell.matchAll(/(\w+)=(\d+)/g),a=>[a[1],Number(a[2])]));
  const u=cell.trim().split("\n").slice(2).map(s=>Number(s.split(",")[1])).sort((a,b)=>a-b);
  assert.equal(u.length,B); assert.equal(sum(u),m*U);
  assert.equal(N,2**m*C(B,m));assert.equal(B*D,N*m);
  const prefix=[0];
  for(const a of u)prefix.push(a+prefix.at(-1));
  const num=[0];let hyper=Infinity;
  for(let d=1;d<=B;d++){
    const projection=T-sum(range(m).map(k=>k?C(B-d,k)*2**k:0));
    let worst=Infinity;
    for(let s=d;s<=B;s++){
      const n=[],inside=[];
      for(let k=0;k<=m;k++){
        const outer=C(B-s,m-k)*2**(m-k);
        n[k]=C(s,k)*2**k*outer;
        const short=sum(range(k).map(a=>a>0 && a>=k-d?C(s-d,a)*2**a:0));
        inside[k]=k?Math.min(n[k]*H[k]/16,outer*short):n[k];
        assert(Number.isSafeInteger(inside[k]));
      }
      assert.equal(sum(n),N);
      let block=T-sum(inside);
      for(let j=1;j<=m;j++){
        const allowance=sum(range(m).map(k=>Math.max(0,k-j)*n[k]+Math.min(k,j)*inside[k]));
        block=Math.max(block,Math.ceil((prefix[s]-allowance)/j));
      }
      if(d===1 && s>1)hyper=Math.min(hyper,block);
      worst=Math.min(block,worst);
    }
    const value=Math.max(worst,projection);
    assert(value>0 && value<=T);
    num.push(value);
    output.push([m,B,d,value,d===1?hyper:"",projection,worst].join(","));
  }
  console.log("m",m,"B",B,"D",D,"hyper",hyper,"Umin",u[0],"quota,lower/1e12",quota(num).join(" "));
}
writeFileSync("rates.csv",output.join("\n")+"\n");
