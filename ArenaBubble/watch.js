// Isolated WebKit world. Only status flags cross the bridge, never message text.
(() => {
 if(location.hostname !== 'arena.ai' && !location.hostname.endsWith('.arena.ai'))return;
 const emit = state => window.webkit.messageHandlers.lvcStatus.postMessage(state);
 const visible = e => !!e && e.getClientRects().length>0;
 const button = e => e.target.closest?.('button,[role=button]');
 const label = b => [b?.getAttribute('aria-label'),b?.title,b?.dataset.testid,b?.innerText?.slice(0,48)].join(' ');
 const stop = /stop (generating|response|stream)|stop-button|stop-generation|dừng tạo|^\s*(stop|dừng)\s*$/i;
 const answer = '[data-message-author-role="assistant"],[data-role="assistant"],[data-testid="assistant-message"],.assistant-message';
 let pending=false, started=false, streaming=false, last='', changed=0, initial='', timer;
 function snapshot(){const a=document.querySelectorAll(answer);return a.length+':'+(a[a.length-1]?.textContent||'');}
 function arm(){
   emit('activity');if(pending)return;
   initial=snapshot();pending=true;started=false;streaming=false;last=initial;changed=Date.now();emit('sent');
   timer=setInterval(check,1000);
 }
 function end(state){pending=false;clearInterval(timer);emit(state);}
 function check(){
   const busy=Array.from(document.querySelectorAll('button,[role=button]')).some(b=>visible(b)&&stop.test(label(b))) || !!document.querySelector('[data-is-streaming="true"],[data-streaming="true"]');
   const now=snapshot();
   if(busy||now!==initial)started=true;
   if(busy)streaming=true;
   if(busy||last!==now){last=now;changed=Date.now();return;}
   if(started && Date.now()-changed >= (streaming?3000:9000))end('done');
   else if(!started && Date.now()-changed>30000)end('unknown');
 }
 document.addEventListener('submit',e=>{if(e.target.querySelector('textarea,[contenteditable=true]'))arm()},true);
 document.addEventListener('keydown',e=>{if(e.key==='Enter'&&!e.isComposing&&!e.shiftKey&&e.target.matches?.('textarea,[contenteditable=true]'))arm()},true);
 document.addEventListener('click',e=>{const b=button(e);if(!b)return;
   if(stop.test(label(b))&&pending){end('cancel');return;}
   if(/\bsend\b|gửi|submit/i.test(label(b))||b.querySelector('.lucide-arrow-up,.lucide-send'))arm();
 },true);
 let tick=0;document.addEventListener('input',()=>{if(Date.now()-tick>5000){emit('activity');tick=Date.now()}},true);
})();
