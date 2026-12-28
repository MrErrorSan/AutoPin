const q=(s,r=document)=>r.querySelector(s),qa=(s,r=document)=>[...r.querySelectorAll(s)];
let jump=()=>{};
const desk=q('.desk'),stage=q('.stage');
const part=x=>Math.max(0,Math.min(1,x)),ease=(a,b,x)=>{const t=part((x-a)/(b-a));return t*t*(3-2*t)};
// Draws the two monitors at one point of the story. t counts screens scrolled.
const T={out:.5,switch:[1.3,1.8],open:[2.35,2.6],click:3,chat:3.2,shut:[3.6,3.8],drag:[4.2,4.9],drop:4.95,back:[5.6,6.1],said:6.25};
function draw(d,t){
  const pinned=t<.75||t>=T.click,x1=ease(...T.switch,t),x2=ease(...T.back,t),left=x1-x2,right=t>=T.chat?0:x1;
  const slide=(m,v)=>q(m+' .track',d).style.transform=`translateX(calc(${-100*v}% - ${16*v}px))`;
  slide('.left',left);slide('.right',right);
  const mail=q('.mail',d),m=ease(.3,.55,t);mail.style.opacity=m;mail.style.transform=`scale(${.92+.08*m})`;
  const up=t<1?1-ease(.1,.45,t):ease(...T.open,t)*(1-ease(...T.shut,t));
  q('.app',d).style.transform=`translateY(${(1-up)*130}%)`;q('.app',d).style.visibility=up?'':'hidden';d.dataset.app=up?'up':'away';d.dataset.pin=pinned?'all':'manual';
  d.classList.toggle('pop',t>=T.chat&&t<T.shut[0]);d.classList.toggle('glow',t>=T.chat);d.classList.toggle('said',t>=T.said);
  // Music: a window on the left until it is dragged, then one that floats over both monitors.
  const from=q('.left .music',d),float=q(':scope>.music',d),moved=t>=T.drag[0]-.05;from.style.visibility=moved?'hidden':'';float.hidden=!moved;
  d.classList.toggle('held',moved&&t<T.drop);d.classList.toggle('dropped',t>=T.drop);d.classList.toggle('kept',t>=T.back[0]);
  if(moved){
    const D=d.getBoundingClientRect(),k=D.width/d.offsetWidth,S=q('.right .scr',d).getBoundingClientRect(),L=q('.left .scr',d).getBoundingClientRect(),w=from.offsetWidth,h=from.offsetHeight,m=ease(...T.drag,t);
    const ax=(L.left-D.left)/k+from.offsetLeft+q('.left .scr',d).clientLeft,ay=(L.top-D.top)/k+from.offsetTop+q('.left .scr',d).clientTop,bx=(S.left-D.left+S.width/2)/k-w/2,by=(S.bottom-D.top)/k-h-(innerWidth>820?34:12);
    float.style.width=w+'px';float.style.transform=`translate(${ax+(bx-ax)*m}px,${ay+(by-ay)*m-Math.sin(m*Math.PI)*40}px)`;
  }
}
// On a phone the monitors are equal and upright, and the app sits below them. z: 0 on the landing, 1 in the story.
const small=()=>innerWidth<=820;
function phone(z){
  const app=q('.app',desk),home=small()?desk:q('.right .scr',desk);if(app.parentNode!==home)home.append(app);
  if(!small())return;
  const H=stage.clientHeight&&q('.first').clientHeight||innerHeight,hello=q('.hello'),a=H-hello.offsetTop-hello.offsetHeight-32,b=Math.min(640,H-56-Math.max(...qa('.steps li').map(l=>l.offsetHeight))-34);
  desk.style.cssText=`height:${a+(b-a)*z}px`;
}
if(document.documentElement.classList.contains('move')){
  const hello=q('.hello'),steps=qa('.steps li'),keys=q('.keys'),arrow=q('.arrow'),ptr=q('.ptr'),story=q('.story');
  const rip=q('.rip'),STEP=.8,END=6.8,PACE=1;let direct=false;
  // The picture follows the scroll, but never faster than PACE. So a hard flick still plays every step, and the page grows
  // under the picture until the story is told. Links that jump down the page skip this.
  let t=null,last=0,wait;
  const tell=now=>{
    wait=null;
    const box=story.getBoundingClientRect(),view=stage.offsetHeight,goal=Math.min(END,Math.max(0,-box.top/(view*STEP)));
    const dt=Math.min(.05,(now-last)/1000||0);last=now;
    if(t===null||direct)t=goal;else t=goal>t?Math.min(goal,t+PACE*(1+.35*Math.min(2,Math.max(0,goal-t-1)))*dt):Math.max(goal,t-3*dt);
    if(t!==goal)soon();
    const grown=story.offsetHeight-view*(1+END*STEP);
    if(!direct&&t<END-.15&&box.top<0&&box.bottom<view*3&&box.bottom>0&&grown<view*14)story.style.height=story.offsetHeight+view*3-box.bottom+'px';
    const h=stage.clientHeight,wide=!small();
    if(wide)phone(0);
    draw(desk,t);
    if(wide){const band=Math.min(230,Math.max(150,h*.235)),full=h-64-12,z=ease(.05,T.out,t),k=1-.15*z,small=(h-64-band-52)/.85;desk.style.top='auto';desk.style.height=full+(small-full)*z+'px';desk.style.transform=`translateY(${-40*z}px) scale(${k})`}else phone(ease(.05,T.out,t));
    const o=1-ease(.02,.32,t);hello.style.opacity=o;hello.style.visibility=o?'':'hidden';hello.style.transform=`translateY(${wide?-40*(1-o):0}px)`;
    const n=t<.36?-1:t<1.15?0:t<2.35?1:t<3.75?2:t<5.45?3:4;steps.forEach((s,i)=>s.classList.toggle('on',i===n));
    const fwd=t>1.15&&t<2.25,rev=t>5.45;keys.classList.toggle('on',fwd||rev);keys.classList.toggle('down',(t>1.24&&t<1.5)||(t>5.55&&t<5.8));if(fwd||rev)arrow.textContent=rev?'←':'→';
    const r=desk.getBoundingClientRect(),k=r.width/desk.offsetWidth,spot=(e,x,y)=>{const b=e.getBoundingClientRect();return[(b.left-r.left+b.width*x)/k,(b.top-r.top+b.height*y)/k]};
    const pin=spot(q('.app .all'),.62,.55),grip=spot(q('.left .music>header'),.45,.4),W=r.width/k,Y=r.height/k;
    let p;if(t<3.7){const c=ease(2.5,2.92,t);p=[pin[0]-(1-c)*W*.3,pin[1]-(1-c)*Y*.35]}
    else if(t<T.drag[0]-.05){const c=ease(3.8,4.08,t);p=[grip[0]+(1-c)*W*.12,grip[1]-(1-c)*Y*.25]}
    else p=spot(q('.desk>.music>header'),.45,.4);
    ptr.style.opacity=(t>2.45&&t<3.55)||(t>3.8&&t<5.2)?1:0;const press=(t>T.click-.03&&t<T.click+.1)||(t>4.12&&t<T.drop);ptr.style.transform=`translate(${p[0]-5}px,${p[1]-4}px) scale(${press?.8:1})`;
    const one=t>=T.click&&t<3.6,two=t>=4.12&&t<5.3;if(one||two){const[x,y]=one?pin:spot(q('.left .music>header'),.45,.4);rip.style.transform=`translate(${x}px,${y}px)`}rip.classList.toggle('go',one||two);
  };
  // Jumping to a section skips the story.
  jump=()=>{direct=true;setTimeout(()=>direct=false,1500)};
  function soon(){wait??=requestAnimationFrame(tell)}
  addEventListener('scroll',soon,{passive:true});
  qa('a[href^="#"]').forEach(a=>a.addEventListener('click',()=>jump()));addEventListener('resize',soon);tell(performance.now());
  const watch=new IntersectionObserver(l=>l.forEach(e=>e.isIntersecting&&e.target.classList.add('seen')),{threshold:.5});qa('[data-watch]').forEach(e=>watch.observe(e));
}else{
  phone(0);draw(desk,.01);
  qa('.steps li').forEach((li,i)=>{const s=document.createElement('div'),d=desk.cloneNode(true);d.style.cssText='';s.className='still';d.setAttribute('aria-hidden','true');s.append(d);li.append(s);draw(d,[.9,2.1,3.5,5.2,6.6][i])});
}
qa('.cmd button').forEach(b=>b.onclick=async()=>{try{await navigator.clipboard.writeText(b.previousElementSibling.textContent);b.textContent='Copied'}catch{getSelection().selectAllChildren(b.previousElementSibling);b.textContent='Press Ctrl+C'}setTimeout(()=>b.textContent='Copy',2000)});

// Points the download links straight at the latest setup. Without an answer they open the release page.
fetch('https://api.github.com/repos/MrErrorSan/AutoPin/releases/latest').then(r=>r.ok?r.json():Promise.reject()).then(release=>{
  const setup=release.assets.find(a=>a.name.endsWith('.exe'));if(!setup)return;
  qa('[data-download]').forEach(a=>{
    a.href=setup.browser_download_url;
    // The file downloads, and the page shows what to do next.
    a.addEventListener('click',()=>setTimeout(()=>{jump();q('#install').scrollIntoView()},300));
  });
  q('[data-size]').textContent=`${Math.round(setup.size/1e6)} MB`;q('[data-file]').textContent=setup.name;
}).catch(()=>{});
