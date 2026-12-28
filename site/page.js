const q=(s,r=document)=>r.querySelector(s),qa=(s,r=document)=>[...r.querySelectorAll(s)];
const desk=q('.desk'),stage=q('.stage');
const part=x=>Math.max(0,Math.min(1,x)),ease=(a,b,x)=>{const t=part((x-a)/(b-a));return t*t*(3-2*t)};
// Draws the two monitors at one point of the story. t is the time in the story, in seconds.
const T={out:.5,switch:[1.1,1.7],gone:1.75,open:[2.15,2.4],pick:2.65,click:3.05,chat:3.25,shut:[3.55,3.75],grab:4,drag:[4.08,4.78],drop:4.82,back:[5.25,5.85],said:6.05};
// Where each step comes to rest: the landing, then the five steps.
const REST=[0,.95,2.1,3.5,5.1,6.3];
function draw(d,t){
  const pinned=t<.75||t>=T.click,x1=ease(...T.switch,t),x2=ease(...T.back,t),left=x1-x2,right=t>=T.chat?0:x1;
  const slide=(m,v)=>q(m+' .track',d).style.transform=`translateX(calc(${-100*v}% - ${16*v}px))`;
  slide('.left',left);slide('.right',right);
  const mail=q('.mail',d),m=ease(.3,.55,t);mail.style.opacity=m;mail.style.transform=`scale(${.92+.08*m})`;
  const up=t<1?1-ease(.1,.45,t):ease(...T.open,t)*(1-ease(...T.shut,t));
  q('.app',d).style.transform=`translateY(${(1-up)*130}%)`;q('.app',d).style.visibility=up?'':'hidden';d.dataset.app=up?'up':'away';d.dataset.pin=pinned?'all':'manual';d.dataset.pick=t<.75||t>=T.pick?'r':'l';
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
  const H=(stage.clientHeight&&q('.first').clientHeight||innerHeight)-(document.documentElement.classList.contains('seen')?36:0),hello=q('.hello'),a=H-hello.offsetTop-hello.offsetHeight-32,b=Math.min(640,H-56-Math.max(...qa('.steps li').map(l=>l.offsetHeight))-34);
  desk.style.cssText=`height:${a+(b-a)*z}px`;
}
let skip=()=>{};
if(document.documentElement.classList.contains('move')){
  const hello=q('.hello'),steps=qa('.steps li'),keys=q('.keys'),arrow=q('.arrow'),ptr=q('.ptr'),story=q('.story');
  const rip=q('.rip'),root=document.documentElement;
  // The story plays on the way down only, as far as the page is scrolled. Once it is out of view it folds back into the
  // starting screen, so on the way up the page is three plain sections. Nothing here scrolls the page to another section.
  const END=REST.at(-1);
  // Once one of these moves has begun it finishes, so no desktop or window stops halfway.
  const MOVES=[[.03,.55],[1,1.8],[2.13,3.3],[3.55,4.9],[5.15,END]];
  let t=0,goal=0,last=0,wait,rung=0,open=true,deepest=0,leaving=false,ended=0,off=false,settle;
  const extra=()=>story.offsetHeight-stage.offsetHeight,jumpTo=y=>scrollTo({top:y,behavior:'instant'});
  // Folding and unfolding cannot be seen: the picture is pinned, and what is below keeps its place.
  function fold(){if(!open)return;const y=scrollY-extra();open=false;root.classList.remove('wait');root.classList.add('folded');jumpTo(Math.max(0,y))}
  function unfold(){if(off||open||scrollY>0||t)return;open=true;deepest=0;root.classList.remove('folded')}
  function start(){t=goal=deepest=ended=0;soon()}
  // Each step takes an equal share of the scrolling, and the last quarter of it rests.
  const timeAt=x=>{const n=REST.length-1,i=Math.min(n-1,Math.floor(x*n)),v=REST[i]+(REST[i+1]-REST[i])*part((x*n-i)/.75);return MOVES.find(([a,b])=>v>a&&v<b)?.[1]??v};
  const tell=now=>{
    wait=null;
    const dt=Math.min(.05,(now-last)/1000||0);last=now;
    // The further behind the scrolling, the faster it plays.
    t=Math.min(goal,t+dt*Math.min(2.2,Math.max(1,(goal-t)*1.3)));
    if(t<goal)soon();
    if(t<END)ended=0;else if(!ended){ended=now;demo.hidden=false;root.classList.add('seen');tint();setTimeout(soon,420)}
    if(ended&&now-ended>400)root.classList.remove('wait');
    const h=stage.clientHeight,wide=!small();
    if(wide)phone(0);
    draw(desk,t);
    if(wide){const band=Math.min(230,Math.max(150,h*.235)),full=h-64-12,z=ease(.05,T.out,t),k=1-.15*z,small=(h-64-band-52)/.85;desk.style.top='auto';desk.style.height=full+(small-full)*z+'px';desk.style.transform=`translateY(${-40*z}px) scale(${k})`}else phone(ease(.05,T.out,t));
    const o=1-ease(.02,.32,t);hello.style.opacity=o;hello.style.visibility=o?'':'hidden';hello.style.transform=`translateY(${wide?-40*(1-o):0}px)`;
    const n=t<.36?-1:t<1?0:t<2.13?1:t<3.6?2:t<5.15?3:4;steps.forEach((s,i)=>{s.classList.toggle('on',i===n);s.classList.toggle('then',t>=[.36,T.gone,T.chat,T.drop,T.back[1]][i])});
    const fwd=t>1&&t<2.13,rev=t>5.15;keys.classList.toggle('on',fwd||rev);keys.classList.toggle('down',(t>1.04&&t<1.35)||(t>5.2&&t<5.45));if(fwd||rev)arrow.textContent=rev?'←':'→';
    const r=desk.getBoundingClientRect(),k=r.width/desk.offsetWidth,spot=(e,x,y)=>{const b=e.getBoundingClientRect();return[(b.left-r.left+b.width*x)/k,(b.top-r.top+b.height*y)/k]};
    const pick=spot(q('.app .r'),.55,.55),pin=spot(q('.app .all'),.62,.55),grip=spot(q('.left .music>header'),.45,.4),W=r.width/k,Y=r.height/k;
    const mix=(a,b,c)=>[a[0]+(b[0]-a[0])*c,a[1]+(b[1]-a[1])*c];
    const p=t<T.pick+.12?mix([pick[0]-W*.3,pick[1]-Y*.3],pick,ease(2.25,2.6,t)):t<3.58?mix(pick,pin,ease(2.78,3,t)):t<T.drag[0]-.05?mix([grip[0]+W*.12,grip[1]-Y*.25],grip,ease(3.65,3.94,t)):spot(q('.desk>.music>header'),.45,.4);
    const near=(x,d)=>t>x-.03&&t<x+d,press=near(T.pick,.1)||near(T.click,.1)||(t>T.grab&&t<T.drop);
    ptr.style.opacity=(t>2.2&&t<3.55)||(t>3.65&&t<5.12)?1:0;ptr.style.transform=`translate(${p[0]-5}px,${p[1]-4}px) scale(${press?.8:1})`;
    // A ring spreads from the spot of each press, and moves with a drag.
    const ring=t<T.pick||t>=T.drop?0:t<T.click?1:t<T.grab?2:3,c=[p,pick,pin,p][ring];
    rip.style.transform=`translate(${c[0]}px,${c[1]}px)`;
    if(ring!==rung){rip.classList.remove('go');if(ring){rip.offsetWidth;rip.classList.add('go')}rung=ring}
  };
  function soon(){wait??=requestAnimationFrame(tell)}

  // Someone who scrolls faster than the story can play waits at its last screen, not in an empty stretch.
  const begin=()=>{unfold();if(open&&!ended&&!off)root.classList.add('wait')};
  const follow=()=>{
    clearTimeout(settle);settle=setTimeout(rest,200);
    if(!open||leaving)return;
    if(scrollY>0)begin();
    const E=extra(),y=Math.min(scrollY,E);deepest=Math.max(deepest,y);
    if(goal&&(y<deepest-150||y<=0))return home();
    goal=Math.max(goal,timeAt(part(y/E)));soon();
  };
  // Scrolling up inside the story goes back to the starting screen.
  function home(){
    leaving=true;stage.animate({opacity:[1,0]},{duration:140,fill:'forwards'}).onfinish=e=>{leaving=false;if(off)fold();else jumpTo(0);start();requestAnimationFrame(()=>{e.target.cancel();stage.animate({opacity:[0,1]},220)})};
  }
  // Once the story has been seen, it can be switched off. A new visit or a refresh starts with it on.
  const demo=q('.demo');
  demo.onclick=()=>{
    off=!off;demo.classList.toggle('off',off);q('span',demo).textContent=off?'Play demo':'Pause demo';
    if(!off){scrollTo({top:0,behavior:'smooth'});unfold()}else if(open&&goal&&!past()){if(!leaving)home()}else{fold();start()}
  };
  // White over the dark parts of the page, dark over the light ones.
  const tint=()=>{const y=innerHeight-demo.offsetHeight/4-parseFloat(getComputedStyle(demo).bottom);demo.classList.toggle('ink',['.real','.inst'].some(s=>{const b=q(s).getBoundingClientRect();return b.height&&b.top<=y&&b.bottom>y&&getComputedStyle(q(s)).color!=='rgb(255, 255, 255)'}))};
  const past=()=>stage.getBoundingClientRect().bottom<=q('.top').offsetHeight;
  function rest(){if(past()){fold();start()}unfold()}
  let before=scrollY;
  addEventListener('scroll',()=>{if(open&&scrollY<before&&past()){fold();start()}before=scrollY;follow();if(!demo.hidden)tint()},{passive:true});
  addEventListener('resize',soon);
  for(const e of['wheel','touchstart'])addEventListener(e,begin,{passive:true});
  // Links, Tab and End go straight there, past the story.
  addEventListener('click',e=>{if(e.target.closest('a[href^="#"]'))fold()});
  addEventListener('keydown',e=>{if(e.key==='Tab'||e.key==='End'){fold();clearTimeout(settle);settle=setTimeout(rest,400)}});
  skip=fold;follow();t=goal;tell(performance.now());
  const watch=new IntersectionObserver(l=>l.forEach(e=>e.isIntersecting&&e.target.classList.add('seen')),{threshold:.5});qa('[data-watch]').forEach(e=>watch.observe(e));
}else{
  phone(0);draw(desk,.01);
  qa('.steps li').forEach((li,i)=>{const s=document.createElement('div'),d=desk.cloneNode(true);d.style.cssText='';s.className='still';d.setAttribute('aria-hidden','true');s.append(d);li.append(s);draw(d,REST[i+1])});
}
// Back to top shows once the starting screen and the story are out of view.
new IntersectionObserver(l=>q('.up').classList.toggle('on',!l.at(-1).isIntersecting),{rootMargin:'-70px 0px 0px'}).observe(q('.first'));
qa('.cmd button').forEach(b=>b.onclick=async()=>{try{await navigator.clipboard.writeText(b.previousElementSibling.textContent);b.textContent='Copied'}catch{getSelection().selectAllChildren(b.previousElementSibling);b.textContent='Press Ctrl+C'}setTimeout(()=>b.textContent='Copy',2000)});

// Points the download links straight at the latest setup. Without an answer they open the release page.
fetch('https://api.github.com/repos/MrErrorSan/AutoPin/releases/latest').then(r=>r.ok?r.json():Promise.reject()).then(release=>{
  const setup=release.assets.find(a=>a.name.endsWith('.exe'));if(!setup)return;
  qa('[data-download]').forEach(a=>{
    a.href=setup.browser_download_url;
    // The file downloads, and the page shows what to do next.
    a.addEventListener('click',()=>setTimeout(()=>{skip();q('#install').scrollIntoView()},300));
  });
  q('[data-size]').textContent=`${Math.round(setup.size/1e6)} MB`;q('[data-file]').textContent=setup.name;
}).catch(()=>{});
