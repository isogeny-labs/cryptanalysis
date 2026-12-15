// Alternate calculation from the serial replay. All count arithmetic uses BigInt.
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const read=f=>readFileSync(f,'utf8').trim().split('\n');
const lines=read('replay.txt'), audit=read('rates.csv').slice(1);
const r=2147505293n,S=10n**11n;
const max=(x,y)=>x>y?x:y, min=(x,y)=>x<y?x:y;
const quotas=[5091,1352,1852,1839];
let C=[[1n]];
for(let n=1;n<=220;n++){
  let row=[1n];
  for(let j=1;j<=Math.min(n,6);j++)row[j]=(C[n-1][j]??0n)+C[n-1][j-1];
  C.push(row);
}
const choose=(n,k)=>C[n][k]??0n;
const pow=k=>1n<<BigInt(k);
const ball=(n,a,b)=>{
  let v=0n;
  for(let i=Math.max(1,a);i<=b;i++)v+=choose(n,i)*pow(i);
  return v;
};
for(const quota of quotas){
 const h=Object.fromEntries(lines.shift().split(' ').map(x=>x.split('=')));
 const m=+h.m,B=+h.B,T=BigInt(h.distinct),D=BigInt(h.D),N=BigInt(h.rows);
 assert.equal(lines.shift(),'x,isolated,paired');
 const col=lines.splice(0,B).map(v=>BigInt(v.split(',')[1])).sort((a,b)=>Number(a-b));
 assert(4n*col[0]>=D && 8n*T>=5n*N);
 assert(N===pow(m)*choose(B,m) && D*BigInt(B)===N*BigInt(m));
 const f=[0n];
 for(let d=1;d<=B;d++){
   let all=T, noncoord=T;
   for(let s=d;s<=B;s++){
     let free=T,need=col.slice(0,s).reduce((a,b)=>a+b);
     const cap=[];
     for(let k=0;k<=m;k++){
       const mult=pow(m-k)*choose(B-s,m-k);
       const inside=k===0?mult:mult*min(choose(s,k)*[1n,0n,2n,2n,6n,8n,20n][k],ball(s-d,k-d,k));
       free-=inside;
       need-=BigInt(k)*inside;
       cap.push(mult*pow(k)*choose(s,k)-inside);
     }
     // Put as many isolated incidences as possible inside, then fill
     // the remaining outside rows in descending order of active weight.
     let used=0n;
     for(let k=m;k>=1 && need>0n;k--){
       const count=min((need+BigInt(k-1))/BigInt(k),cap[k]);
       used+=count; need-=BigInt(k)*count;
     }
     assert(need<=0n);
     const bound=max(used,free);all=min(all,bound);
     if(s>1)noncoord=min(noncoord,bound);
   }
   const [a,b,j,exact,nc]=audit.shift().split(',');
   assert(+a===m && +b===B && +j===d);
   if(d===1)assert.equal(noncoord,BigInt(nc));
   f[d]=max(all,T-ball(B-d,1,m));
   assert.equal(f[d],BigInt(exact));
   assert(32n*f[d]*BigInt(B)>=N*BigInt(d));
 }
 let prev=Array(B+1).fill(S),next=prev.slice();prev[0]=next[0]=0n;
 for(let t=0;t<quota;t++){
   for(let d=1;d<=B;d++){
     assert(prev[d]>=prev[d-1]);
     next[d]=((r-f[d])*prev[d]+f[d]*prev[d-1]+r-1n)/r;
   }
   [prev,next]=[next,prev];
 }
 assert(100n*prev[B]<=S);
 console.log('m='+m,'B='+B,'queries='+quota,'failure <= '+prev[B]+'/'+S,'all deficiency counts agree');
}
assert(!lines.length && !audit.length);
