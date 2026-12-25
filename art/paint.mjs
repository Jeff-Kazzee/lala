// Original landscape in the blue-green (qinglu) manner, drawn stroke by stroke. Deterministic.
// Composed as a handscroll: 3200 x 400 units, shown at under half size across the top of the window.
let seed=77, fine=1; const R=()=>{seed|=0;seed=seed+0x6D2B79F5|0;let t=Math.imul(seed^seed>>>15,1|seed);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296};
const r=(a,b)=>a+(b-a)*R(), f=n=>Math.round(n*fine)/fine, lerp=(a,b,t)=>a+(b-a)*t;
const cr=(P,n=5)=>{const o=[];for(let i=0;i<P.length-1;i++){const a=P[Math.max(0,i-1)],b=P[i],c=P[i+1],d=P[Math.min(P.length-1,i+2)];for(let k=0;k<n;k++){const t=k/n,t2=t*t,t3=t2*t;o.push([0,1].map(j=>.5*(2*b[j]+(c[j]-a[j])*t+(2*a[j]-5*b[j]+4*c[j]-d[j])*t2+(3*b[j]-a[j]-3*c[j]+d[j])*t3)))}}o.push(P.at(-1));return o};
const D=p=>"M"+p.map(q=>f(q[0])+" "+f(q[1])).join("L");
// a brush stroke: a filled shape whose width swells and dries along its length
export function brush(P,w,{taper=.18,dry=.35,n=3}={}){const c=cr(P,n),L=[],Q=[];const ph=r(0,9);c.forEach((p,i)=>{const t=i/(c.length-1),a=c[Math.max(0,i-1)],b=c[Math.min(c.length-1,i+1)];let dx=b[0]-a[0],dy=b[1]-a[1];const l=Math.hypot(dx,dy)||1;dx/=l;dy/=l;const e=Math.min(1,t/taper,(1-t)/taper);const ww=w*.5*(.15+.85*Math.sqrt(Math.max(0,e)))*(1-dry*.5+dry*.5*Math.sin(ph+t*9))*(1+r(-.12,.12));L.push([p[0]-dy*ww,p[1]+dx*ww]);Q.push([p[0]+dy*ww,p[1]-dx*ww])});return D(L.concat(Q.reverse()))+"Z"}
const S=(d,fill,o=1,x="")=>`<path d="${d}" fill="${fill}"${o<1?` opacity="${o}"`:""}${x}/>`;

function lobe(x,yb,w,h,g,ink,o=1,folds=4,lean=0){
  const yt=yb-h, k=()=>r(-.03,.03)*w;
  const P=[[x-w*.04,yb],[x+w*.05+k(),yb-h*.34],[x+w*.1+k(),yb-h*.66],[x+w*.2+k()+lean*.5,yt+h*.11],[x+w*.36+lean,yt+h*.015],[x+w*.55+lean,yt+r(-.01,.03)*h],[x+w*.74+lean*.8,yt+h*.09],[x+w*.88+k(),yb-h*.62],[x+w*.95+k(),yb-h*.3],[x+w*1.05,yb]];
  const c=cr(P,6).map(p=>[p[0]+r(-.7,.7),p[1]+r(-.6,.6)]);
  let s=S(D(c)+"Z",`url(#${g})`,o);
  const L=c.slice(0,Math.floor(c.length*.42)), Rr=c.slice(Math.floor(c.length*.58)).reverse();
  for(let i=1;i<=folds;i++){const t=i/(folds+1)+r(-.05,.05),pts=[];const st=r(.02,.12),en=r(.45,.86);for(let j=0;j<=5;j++){const v=lerp(1-st,1-en,j/5);const a=L[Math.floor(v*(L.length-1))],b=Rr[Math.floor(v*(Rr.length-1))];pts.push([lerp(a[0],b[0],t+Math.sin(j*1.3+i)*.03),lerp(a[1],b[1],t)+(j===0?h*.03:0)])}
    s+=S(brush(pts,w*r(.09,.16),{taper:.4}),i%2?"var(--fold-lt)":"var(--fold-dk)",.3*o); s+=S(brush(pts.map(p=>[p[0]+w*.02,p[1]]),r(1,2),{taper:.35}),ink,.42*o)}
  s+=S(brush(c.filter((_,i)=>i%4===0||i===c.length-1),2.3,{taper:.3,n:4,dry:.8}),ink,.72*o);
  return {s,c};
}
function moss(c,n,o=.75){let s="";for(let i=0;i<n;i++){const p=c[Math.floor(r(.3,.74)*c.length)];const a=p[0]+r(-5,5),b=p[1]+r(0,10),q=r(1.2,2.9);s+=`<ellipse cx="${f(a)}" cy="${f(b)}" rx="${f(q*1.25)}" ry="${f(q)}"/>`}return `<g fill="var(--moss)" opacity="${o}">${s}</g>`}
function pine(x,y,h,lean=1){let s="";const T=[[x,y],[x+lean*h*.08,y-h*.3],[x-lean*h*.05,y-h*.6],[x+lean*h*.13,y-h*.95]];s+=S(brush(T,h*.075,{taper:.1}),"var(--bark)",.95);
  const pads=[[.13,.95,.3],[-.2,.74,.28],[.3,.66,.3],[-.3,.5,.25],[.24,.42,.22]];
  for(const[a,b,w]of pads){const cx=x+lean*a*h,cy=y-b*h,W=w*h;s+=S(brush([[x+lean*h*.02,y-b*h*.94],[cx,cy+W*.12]],h*.03),"var(--bark)",.9);s+=`<ellipse cx="${f(cx)}" cy="${f(cy)}" rx="${f(W)}" ry="${f(W*.3)}" fill="var(--pine)" opacity=".62"/>`;let st="";for(let i=0;i<20;i++){const t=r(-1,1),px=cx+t*W,py=cy+W*.16*(1-t*t)*.4,an=-Math.PI/2+t*.9+r(-.25,.25),l=W*r(.24,.42);st+=`M${f(px)} ${f(py)}l${f(Math.cos(an)*l)} ${f(Math.sin(an)*l*.9)}`}s+=`<path d="${st}" stroke="var(--pine-dk)" stroke-width="${f(Math.max(.8,h*.013))}" stroke-linecap="round" opacity=".85"/>`}
  return s}
const mist=(x,y,w,h,o)=>`<ellipse cx="${x}" cy="${y}" rx="${w}" ry="${h}" fill="var(--mist)" opacity="${o}" filter="url(#soft)"/>`;
function range(list,g,ink,o,folds,mossN){return list.map(([x,yb,w,h])=>{const parts=[];const n=w>120?4:3;const order=[[.5,.62,.5],[-.02,.74,.5],[.24,1,.54],[.58,.44,.46]].slice(0,n);for(const[a,b,c]of order){const q=lobe(x+a*w,yb,w*c,h*b*r(.94,1.05),g,ink,o,folds,r(-6,6));parts.push(q.s+(mossN?moss(q.c,mossN):""))}return parts.join("")}).join("")}

let bg="";
bg+=`<rect width="3200" height="400" fill="url(#sky)"/>`;
bg+=`<circle cx="1846" cy="112" r="40" fill="var(--orb)" opacity=".92"/>`;
// far range: only a breath of colour
bg+=`<g>${range([[40,268,250,92],[300,268,280,128],[560,268,240,104],[800,268,250,170],[1560,268,260,120],[1960,268,270,150],[2480,268,260,140]],"gFar","var(--ink)",.55,2,0)}</g>`;
bg+=mist(420,258,560,34,.85)+mist(1800,260,420,26,.8);
// Three hill groups. Narrow windows hide the west group, phones the middle one too, so the title keeps clear sky.
const hills=(cls,mid,near,back,front)=>`<g class="${cls}">${range(mid,"gMid","var(--ink)",1,4,7)}${back.map(p=>pine(...p)).join("")}${mist(...hazes[cls])}${range(near,"gNear","var(--ink)",1,3,10)}${front.map(p=>pine(...p)).join("")}</g>`;
const hazes={west:[1200,262,420,30,.95],mid:[2300,264,300,24,.9],east:[3080,262,240,28,.9]};
bg+=hills("west",[[930,272,210,176],[1120,272,230,212],[1340,272,210,168]],[[1010,286,190,82],[1300,288,170,66]],[[1236,72,38,-1],[1010,112,40,1],[1430,128,38,1]],[[1080,232,56,1],[1146,246,40,-1]]);
bg+=hills("mid",[[2150,272,220,186],[2330,272,200,136]],[[2210,288,200,86]],[[2262,106,42,1]],[[2290,226,58,-1],[2360,246,40,1]]);
bg+=hills("east",[[2990,272,240,150]],[[3040,292,210,84]],[],[[3150,226,52,-1]]);
bg+=mist(1500,284,900,14,.8);
// lake
bg+=`<rect y="272" width="3200" height="128" fill="url(#lake)"/>`;
let rip="";for(let i=0;i<74;i++){const y=280+Math.pow(R(),1.2)*108,d=(y-272)/128,l=lerp(80,330,d)*r(.6,1.2),x=r(-60,3160),a=lerp(1,4,d);rip+=S(brush([[x,y],[x+l*.3,y+r(-a,a)],[x+l*.62,y+r(-a,a)],[x+l,y+r(-a,a)]],lerp(1.6,2.8,d),{taper:.45,dry:.9}),"var(--ripple)",f(r(.18,.5)))}
bg+=rip;

// pavilion on the water: home
function lantern(x,y,k=1,cls=""){return `<g transform="translate(${x} ${y}) scale(${k})" class="lan ${cls}"><circle r="46" fill="url(#glow)" class="glow"/><path d="M0-22V-13" stroke="var(--ink)" stroke-width="1.2"/><path d="${"M-7-11C-15-7-15 8-7 12H7C15 8 15-7 7-11Z"}" class="shade"/><path d="M-3.4-11C-7-5-7 7-3.4 12M3.4-11C7-5 7 7 3.4 12M0-11V12" stroke="var(--ink)" stroke-width=".8" fill="none" opacity=".5"/><path d="M-6-13.500h12v3h-12zM-6 11.500h12v3h-12z" fill="var(--gold)"/><path d="M0 14.500v9M-2 15v7M2 15v7" stroke="var(--verm)" stroke-width="1"/></g>`}
function pav(x,y,k){let s=`<g transform="translate(${x} ${y}) scale(${k})">`;
  for(const px of[-92,-48,0,48,92])s+=S(brush([[px,2],[px+r(-1,1),46]],6,{taper:.05}),"var(--bark)",.9);
  s+=`<path d="M-112-6H112L118 6H-118Z" fill="var(--deck)"/>`+S(brush([[-120,6],[0,8],[120,6]],3),"var(--ink)",.6);
  for(const px of[-80,-30,30,80])s+=S(brush([[px,-4],[px,-78]],7,{taper:.04,dry:.2}),"var(--verm-dk)");
  s+=S(brush([[-104,-26],[104,-26]],2.4,{taper:.05}),"var(--verm-dk)")+S(brush([[-104,-16],[104,-16]],1.6,{taper:.05}),"var(--verm-dk)");for(let i=-100;i<=100;i+=12)if(Math.abs(i)>14)s+=`<path d="M${i}-26V-5" stroke="var(--verm-dk)" stroke-width="1.6"/>`;
  s+=`<path d="M-74-80H74V-70H-74Z" fill="var(--gold)" opacity=".85"/>`;
  const roof=(w,h,yy)=>{let q=`<path d="M${-w} ${yy-9}C${-w*.78} ${yy-2} ${-w*.56} ${yy-h*.5} ${-w*.34} ${yy-h}H${w*.34}C${w*.56} ${yy-h*.5} ${w*.78} ${yy-2} ${w} ${yy-9}C${w*.8} ${yy+7} ${w*.4} ${yy+5} 0 ${yy+5}C${-w*.4} ${yy+5} ${-w*.8} ${yy+7} ${-w} ${yy-9}Z" fill="url(#roof)"/>`;for(let i=-6;i<=6;i++)q+=S(brush([[i/6*w*.32,yy-h+2],[i/6*w*.5,yy-h*.45],[i/6*w*.82,yy+1]],1.5),"var(--ink)",.42);q+=S(brush([[-w,yy-9],[-w*.7,yy+3],[0,yy+5],[w*.7,yy+3],[w,yy-9]],3,{taper:.12}),"var(--ink)",.8);q+=S(brush([[-w*.36,yy-h],[0,yy-h-2],[w*.36,yy-h]],5,{taper:.1}),"var(--ink)",.85);return q};
  s+=roof(138,44,-78);for(const px of[-34,34])s+=S(brush([[px,-120],[px,-146]],5,{taper:.05}),"var(--verm-dk)");s+=roof(88,40,-144)+`<path d="M0-204c5 6 5 11 0 16-5-5-5-10 0-16Z" fill="var(--gold)"/>`;
  s+=lantern(-118,-62,.8,"on soft")+lantern(118,-62,.8,"on soft");return s+"</g>"}
const pavilion=pav(2770,306,.9);

// crane
function feather(x,y,a,l,w,fill){const c=Math.cos(a),n=Math.sin(a),p=(u,v)=>`${f(x+c*u-n*v)} ${f(y+n*u+c*v)}`;return `<path d="M${p(0,-w*.3)}C${p(l*.4,-w)} ${p(l*.85,-w*.8)} ${p(l,0)}C${p(l*.8,w*.6)} ${p(l*.35,w*.7)} ${p(0,w*.3)}Z" fill="${fill}" stroke="var(--ink)" stroke-width=".7" stroke-opacity=".55"/>`}
function wing(sx,sy,wx,wy,tx,ty,base,shade){let s="";for(let i=0;i<9;i++){const t=i/8;s+=feather(lerp(sx,wx,t),lerp(sy,wy,t),Math.PI*(1.04-.0*t)+t*.32+base,lerp(40,54,t),6,"var(--ink)")}for(let i=0;i<10;i++){const t=i/9;s+=feather(lerp(wx,tx,t*.85),lerp(wy,ty,t*.85),Math.PI*1.12+t*.62+base,lerp(56,50,t),5.6,shade)}for(let i=0;i<9;i++){const t=i/8;s+=feather(lerp(sx,wx,t),lerp(sy,wy,t),Math.PI*1.03+t*.35+base,lerp(20,28,t),6,shade)}s+=S(brush([[sx+4,sy+4],[wx+2,wy],[tx,ty]],10,{taper:.25,dry:.1}),shade)+S(brush([[sx+7,sy+2],[wx+6,wy-1],[tx+1,ty-1]],1.5),"var(--ink)",.6);return s}
const crane=`<g class="crane"><g transform="translate(716 118) rotate(-8) scale(.74)">${wing(26,-6,58,-50,52,-112,.18,"var(--feather-sh)")}${S(brush([[-34,6],[-70,11],[-116,15]],3.2,{taper:.1}),"var(--ink)",.9)}${S(brush([[-34,9],[-72,16],[-112,22]],2.8,{taper:.1}),"var(--ink)",.8)}<path d="M-46 4C-24-13 18-15 46-5C54-1 52 8 40 12C10 21-26 17-46 4Z" fill="var(--feather)" stroke="var(--ink)" stroke-width=".8" stroke-opacity=".5"/>${S(brush([[40,1],[62,1],[84,-9],[106,-12]],9,{taper:.05,dry:.1}),"var(--ink)")}<ellipse cx="107" cy="-13" rx="7" ry="5" fill="var(--feather)" stroke="var(--ink)" stroke-width=".7"/><path d="M102-17C106-20 111-19 112-15Z" fill="var(--verm)"/>${S(brush([[112,-13],[124,-12],[136,-10]],3.4,{taper:.7,dry:.1}),"var(--gold)")}<circle cx="110" cy="-13.500" r="1" fill="var(--ink)"/>${wing(6,-4,8,-54,-18,-112,-.06,"var(--feather)")}</g></g>`;

const stop=(o,v,a=1)=>`<stop offset="${o}" stop-color="var(--${v})"${a<1?` stop-opacity="${a}"`:""}/>`;
const lg=(id,...s)=>`<linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1">${s.join("")}</linearGradient>`;
export const defs=`<defs>${lg("sky",stop(0,"sky1"),stop(.4,"sky2"),stop(.68,"sky3"))}${lg("lake",stop(0,"lake1"),stop(.3,"lake2"),stop(1,"water"))}${lg("gFar",stop(0,"far1"),stop(.55,"far2"),stop(1,"far2",0))}${lg("gMid",stop(0,"mid1"),stop(.22,"mid2"),stop(.56,"mid3"),stop(.86,"mid4"),stop(1,"mid4",.2))}${lg("gNear",stop(0,"near1"),stop(.5,"near2"),stop(1,"near3"))}${lg("roof",stop(0,"mid1"),stop(1,"near1"))}<filter id="soft" x="-20%" y="-150%" width="140%" height="400%"><feGaussianBlur stdDeviation="18"/></filter><filter id="silk" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".011 .02" numOctaves="3" seed="4" result="a"/><feColorMatrix in="a" type="matrix" values="0 0 0 0 1  0 0 0 0 .96  0 0 0 0 .84  1.5 0 0 0 -.62"/></filter><filter id="weave" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".55 .9" numOctaves="2" seed="9"/><feColorMatrix type="matrix" values="0 0 0 0 .16  0 0 0 0 .1  0 0 0 0 .16  0 .9 0 0 -.42"/></filter></defs>`;
export const glowDef=`<defs><radialGradient id="glow"><stop offset="0" stop-color="var(--glow)" stop-opacity=".85"/><stop offset=".35" stop-color="var(--glow)" stop-opacity=".3"/><stop offset="1" stop-color="var(--glow)" stop-opacity="0"/></radialGradient></defs>`;
export const scene=bg+`<rect width="3200" height="400" filter="url(#silk)" opacity="var(--stain)"/><rect width="3200" height="400" filter="url(#weave)" opacity=".34"/>`+glowDef+pavilion+crane;

export function boat(id,label,x,y,k,cls){fine=10;let s="";
  s+=S(brush([[-74,20],[-20,24],[40,22],[86,18]],3,{taper:.5}),"var(--ripple)",.7)+S(brush([[-50,30],[0,33],[56,29]],2.4,{taper:.5}),"var(--ripple)",.5)+S(brush([[-96,14],[-80,18],[-58,18]],2),"var(--ripple)",.5);
  s+=`<path d="M-54 14C-30 26 34 26 60 12L48 22C20 34-24 32-44 24Z" fill="var(--ink)" opacity=".16"/>`;
  s+=`<path class="hull" d="M-68-9C-52 6-32 15 0 15C34 15 58 5 76-17C56-5 32 0 0 0C-30 0-52-3-68-9Z" fill="var(--hull)"/>`+S(brush([[-68,-9],[-40,-1],[0,1],[40,-3],[76,-17]],2.6),"var(--ink)",.8)+S(brush([[-52,1],[0,9],[52,0]],1.3),"var(--ink)",.45);
  s+=`<path d="M-32 0C-34-30 16-32 18-1Z" fill="var(--mat)"/>`;for(let i=0;i<5;i++)s+=S(brush([[-28+i*10,-1],[-24+i*8.5,-18],[-15+i*4.500,-24]],1.2),"var(--ink)",.45);s+=S(brush([[-32,0],[-30,-19],[-8,-25],[13,-19],[18,-1]],2.2),"var(--ink)",.75);
  s+=S(brush([[44,-4],[46,-36],[45,-66]],3,{taper:.05}),"var(--bark)")+S(brush([[43,-63],[54,-67],[66,-63]],2.2),"var(--bark)");
  s+=`<path class="beam" d="M58 20C56 34 60 46 64 58C70 46 72 34 70 18Z" fill="var(--glow)" opacity=".5"/>`;
  s+=lantern(65,-40,.95);
  return `<g class="boat ${cls}" id="b-${id}" data-task="${id}" tabindex="0" role="button" aria-label="${label}" style="--x:${x}px;--y:${y}px;--k:${k}"><g class="bob"><rect x="-84" y="-76" width="176" height="112" fill="transparent"/>${s}</g><text class="tag" x="4" y="${f(50)}" text-anchor="middle">${label.split(",")[0]}</text></g>`}
