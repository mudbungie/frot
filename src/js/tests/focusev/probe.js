// Focus events probe (bl-25e4): run on Firefox 153.0esr (identity.md §3.19
// rig) over focusev/page.html; its answers kept verbatim in firefox153.json.
// The page is focused once before any listener (the rig's window takes
// focus on the first focus(), which a loaded page in a browser already has).
var D=document,$=function(i){return D.getElementById(i)},L=[];
$('w').focus();
function nm(n){return n===null?'null':n===window?'win':n===D?'doc':n.id||n.nodeName}
function log(where){return function(e){L.push(where+':'+e.type+':'+nm(e.target)+':'+nm(e.relatedTarget)+':'+e.eventPhase+(e.bubbles?'B':'')+(e.composed?'C':'')+(e.cancelable?'X':'')+(e.isTrusted?'T':'')+':'+Object.prototype.toString.call(e).slice(8,-1)+':'+nm(D.activeElement)+':'+(e.view===window)+e.detail)}}
['focus','blur','focusin','focusout'].forEach(function(t){D.addEventListener(t,log('d'),true);window.addEventListener(t,log('w'),false);$('a').addEventListener(t,log('a'));$('b').addEventListener(t,log('b'))});
var sr=$('h').attachShadow({mode:'open'});sr.innerHTML='<input id=s1><input id=s2>';
var sr2=$('k').attachShadow({mode:'open',delegatesFocus:true});sr2.innerHTML='<input id=k1>';
['focus','blur','focusin','focusout'].forEach(function(t){sr.addEventListener(t,log('sr'),true)});
var r={};
function step(name,f){L=[];try{f()}catch(e){L.push('ERR '+e.name)}r[name]=L.join(' | ')}
step('first',()=>$('a').focus());
step('again',()=>$('a').focus());
step('move',()=>$('b').focus());
step('blur',()=>$('b').blur());
step('toShadow',()=>{$('a').focus();L=[];sr.getElementById('s1').focus()});
step('inShadow',()=>sr.getElementById('s2').focus());
step('outShadow',()=>$('b').focus());
step('delegate',()=>$('k').focus());
step('disabled',()=>$('x').focus());
step('remove',()=>{$('a').focus();L=[];$('a').remove();L.push(nm(D.activeElement))});
step('handlers',()=>{var b=$('b');b.onfocusin=function(e){L.push('onfocusin')};b.onfocus=function(e){L.push('onfocus')};b.focus();b.blur();L.push(['onfocusin' in window,'onfocusin' in D.body].join())});
step('page',()=>{var b=$('b'),h=$('h'),s=sr.getElementById('s1');b.addEventListener('mouseover',log('b'));sr.addEventListener('mouseover',log('sr'),true);D.addEventListener('mouseover',log('d'),true);s.dispatchEvent(new MouseEvent('mouseover',{relatedTarget:sr.getElementById('s2'),bubbles:true,composed:true}));s.dispatchEvent(new MouseEvent('mouseover',{relatedTarget:b,bubbles:true,composed:true}));b.dispatchEvent(new MouseEvent('mouseover',{relatedTarget:s,bubbles:true,composed:true}));h.dispatchEvent(new MouseEvent('mouseover',{relatedTarget:s,bubbles:true,composed:true}))});
resolve(r);
