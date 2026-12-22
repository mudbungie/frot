// Named-access probe (bl-de60): run on Firefox 153.0esr (identity.md §3.19
// rig) as a page script over named/page.html; its answers kept verbatim in
// firefox153.json.
function t(f){try{var v=f();return v===undefined?'undef':v===null?'null':String(v)}catch(e){return 'THROW '+e.name}}
var W=window, D=document, F=D.getElementById('f1'), PP=Object.getPrototypeOf(Object.getPrototypeOf(W));
function ty(o,ks){return ks.split(' ').map(function(k){return k+':'+typeof o[k]}).join(' ')}
function cls(v){return Object.prototype.toString.call(v).slice(8,-1)}
function d(o,k){var x=Object.getOwnPropertyDescriptor(o,k);if(!x)return 'none';return (x.get?'g':'')+(x.set?'s':'')+('value' in x?'v':'')+(x.enumerable?'e':'')+(x.configurable?'c':'')+(x.writable?'w':'')}
function forin(o,k){for(var x in o)if(x===k)return true;return false}
var IF=D.getElementById('ifid');
resolve({
 docWhich: t(()=>ty(D,'fn f1 pn pi onlyid same em emid on oid ifn ifid an aid dn did n1 i1 arn')),
 docValue: t(()=>[D.fn===F, D.pn===D.getElementById('pi'), D.pi===D.getElementById('pi'), D.ifn===IF.contentWindow, D.on===D.getElementById('oid'), D.oid===D.getElementById('oid')].join()),
 docDup: t(()=>[cls(D.dupimg), D.dupimg.length, cls(D.fm2), D.fm2.length, cls(D.same), D.dupimg===D.dupimg].join()),
 docOverride: t(()=>[typeof D.hasFocus, cls(D.hasFocus), typeof D.body, typeof D.createElement].join()),
 docEnum: t(()=>['pn' in D, 'nope' in D, d(D,'pn'), d(D,'fn'), Object.keys(D).join('/'), Object.getOwnPropertyNames(D).join('/'), forin(D,'pn'), D.hasOwnProperty('pn')].join()),
 docSet: t(()=>{D.pn=5;var a=typeof D.pn;D.xp=7;var b=D.xp;var c=d(D,'xp');delete D.xp;return [a,b,c,typeof D.xp].join()}),
 docSetStrict: t(()=>{'use strict';D.pn=5;return typeof D.pn}),
 docDelete: t(()=>[delete D.pn, typeof D.pn].join()),
 docDeleteStrict: t(()=>{'use strict';return delete D.pn}),
 docDefine: t(()=>{Object.defineProperty(D,'pn',{value:9,configurable:true});var r=D.pn;delete D.pn;return r+','+typeof D.pn}),
 docLive: t(()=>{var a=D.createElement('img');a.name='zz1';var r=[typeof D.zz1];D.body.append(a);r.push(D.zz1===a);a.name='zz2';r.push(typeof D.zz1,D.zz2===a);a.remove();r.push(typeof D.zz2);return r.join()}),
 docEmpty: t(()=>{var a=D.createElement('img');a.name='';a.id='';D.body.append(a);var r=typeof D[''];a.remove();return r}),
 docSymbol: t(()=>typeof D[Symbol.iterator]+','+typeof F[Symbol.iterator]+','+typeof W[Symbol.iterator]),
 formWhich: t(()=>ty(F,'n1 i1 gi gn im bt se ta fs ob ou lb out pn did fn f1')),
 formValue: t(()=>[F.n1===D.getElementById('i1'), F.i1===F.n1, F.gn===D.getElementById('gi'), F[0]===F.n1, typeof F[99], F.length].join()),
 formDup: t(()=>[cls(F.dup), F.dup.length, cls(F.r), F.r.length, F.r.value, cls(F.mix), F.dup===F.dup].join()),
 formOverride: t(()=>[cls(F.action), cls(F.reset), typeof F.submit, typeof F.elements].join()),
 formEnum: t(()=>['n1' in F, 'nope' in F, 0 in F, 99 in F, d(F,'n1'), d(F,'0'), d(F,'gn'), Object.keys(F).join('/'), Object.getOwnPropertyNames(F).join('/'), forin(F,'n1'), forin(F,'0')].join()),
 formSet: t(()=>{F.n1=5;var a=typeof F.n1;F.xp=7;var b=F.xp;delete F.xp;return [a,b,typeof F.xp].join()}),
 formDelete: t(()=>[delete F.n1, typeof F.n1, delete F[0], typeof F[0]].join()),
 formLive: t(()=>{var a=D.createElement('input');a.name='zf1';var r=[typeof F.zf1];F.append(a);r.push(F.zf1===a);a.remove();r.push(typeof F.zf1);return r.join()}),
 formPast: t(()=>{var a=D.createElement('input');a.name='old';F.append(a);var r=[F.old===a];a.name='nu';r.push(F.old===a,F.nu===a);a.remove();r.push(typeof F.old);return r.join()}),
 formDetached: t(()=>{var f=D.createElement('form');f.innerHTML='<input name=dx><img name=dy>';return ty(f,'dx dy')}),
 winWhich: t(()=>ty(W,'did dn aid an arn em emid fn f1 pn pi on oid ifn ifid n1 i1 gi d1 toString addEventListener hasFocus nope')),
 winValue: t(()=>[W.did===D.getElementById('did'), W.ifn===IF.contentWindow, W.ifid===IF, W.d1===D.querySelector('#d1'), cls(W.dupimg), cls(W.fm2), cls(W.same), cls(W.mix)].join()),
 winDupLen: t(()=>[W.dupimg.length, W.fm2.length].join()),
 winBare: t(()=>[did===W.did, typeof did, typeof nope].join()),
 winRef: t(()=>nope),
 winRefStrict: t(()=>{'use strict';return nope}),
 winAssignStrict: t(()=>{'use strict';nope2=1;return 'set'}),
 winAssignNamedStrict: t(()=>{'use strict';aid=1;var r=W.aid;delete W.aid;return r+','+typeof W.aid}),
 winDeclared: t(()=>[vv, typeof fd, lv, typeof W.vv, typeof W.fd, typeof W.lv].join()),
 winEnum: t(()=>['did' in W, 'nope' in W, d(W,'did'), d(PP,'did'), d(PP,'ifn'), d(PP,'nope'), Object.keys(PP).length, Object.getOwnPropertyNames(PP).length, forin(W,'did'), forin(PP,'did'), PP.hasOwnProperty('did'), W.hasOwnProperty('did')].join()),
 winDelete: t(()=>[delete W.did, typeof W.did, delete PP.did, typeof PP.did].join()),
 winDeleteStrict: t(()=>{'use strict';return delete PP.did}),
 winSet: t(()=>{W.did=5;var r=[W.did, d(W,'did')];delete W.did;r.push(typeof W.did);PP.aid=6;r.push(typeof PP.aid, typeof W.aid);return r.join()}),
 winSetStrict: t(()=>{'use strict';PP.aid=6;return 'set'}),
 winLive: t(()=>{var a=D.createElement('p');a.id='zw1';var r=[typeof W.zw1];D.body.append(a);r.push(W.zw1===a);a.id='zw2';r.push(typeof W.zw1,W.zw2===a);a.remove();r.push(typeof W.zw2);return r.join()}),
 winProtoFirst: t(()=>[typeof PP.toString, typeof PP.addEventListener, d(PP,'toString'), d(PP,'addEventListener')].join()),
 frame: t(()=>{var w=IF.contentWindow, fd=IF.contentDocument;fd.body.innerHTML='<form name=ifo id=ifoid><input name=ix></form><p id=ipid></p>';return [typeof fd.ifo, typeof fd.forms[0].ix, typeof w.ipid, typeof w.ifoid, w.eval('typeof ipid'), w.eval('typeof nope'), typeof W.ipid, typeof w.did, w.ipid===fd.getElementById('ipid')].join()}),
 frameRef: t(()=>IF.contentWindow.eval('nope')),
 frameRefName: t(()=>{try{IF.contentWindow.eval('nope')}catch(e){return (e instanceof IF.contentWindow.ReferenceError)+','+e.message}}),
 cross: t(()=>{var w=IF.contentWindow;return [typeof w.parent.did, w.eval('typeof parent.did'), w.eval('typeof parent.document.fn'), w.eval('parent.document.getElementById("f1").n1===parent.document.getElementById("i1")')].join()}),
});
