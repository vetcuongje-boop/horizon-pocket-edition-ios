// Bookmarklet for the current Arena document. Does not affect Gecko's compositor.
(()=>{
 if(location.protocol!=='https:'||!/(^|\.)arena\.ai$/.test(location.hostname))return;
 const key='lvcArenaFPS';
 const input=prompt('Arena.ai • FPS hoạt ảnh (10–60)',localStorage.getItem(key)||'30');
 if(input===null)return;
 const fps=Math.round(Number(input));if(!(fps>=10&&fps<=60))return;
 localStorage.setItem(key,String(fps));
 if(window.lvcArenaRate){window.lvcArenaRate(fps);return;}
 const raf=window.requestAnimationFrame.bind(window),cancel=window.cancelAnimationFrame.bind(window);
 let rate=fps,queue=new Map(),id=-1,timer=null,last=0;
 function schedule(){if(timer!==null||!queue.size)return;
   timer=setTimeout(()=>raf(t=>{timer=null;last=t;
     for(const n of [...queue.keys()]){const fn=queue.get(n);queue.delete(n);if(fn)try{fn(t)}catch(e){console.error(e)}}schedule();
   }),Math.max(0,last+1000/rate-performance.now()-8));
 }
 window.lvcArenaRate=n=>{rate=n};
 window.requestAnimationFrame=fn=>{if(rate===60)return raf(fn);const n=id--;queue.set(n,fn);schedule();return n};
 window.cancelAnimationFrame=n=>{if(n<0)queue.delete(n);else cancel(n)};
})();
