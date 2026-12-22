// Named-access precedence probe (bl-de60): run on Firefox 153.0esr
// (identity.md §3.19 rig) as a page script over namedorder/page.html; its
// answers kept verbatim in firefox153.json.
function t(f){try{var v=f();return v===undefined?'undef':v===null?'null':String(v)}catch(e){return 'THROW '+e.name}}
var W=window, D=document, F=D.getElementById('f');
function cls(v){return v===undefined?'undef':Object.prototype.toString.call(v).slice(8,-1)+(v&&v.length!==undefined&&!v.nodeType&&v.window!==v?v.length:'')}
resolve({
 x1: t(()=>[cls(D.x1), cls(W.x1), D.x1&&D.x1.length, D.x1&&cls(D.x1[1])].join()),
 x2: t(()=>[cls(D.x2), cls(W.x2)].join()),
 x3: t(()=>[cls(D.x3), cls(W.x3)].join()),
 x4: t(()=>[cls(D.x4), cls(W.x4)].join()),
 x9: t(()=>[cls(D.x9), cls(W.x9), W.x9===W[0], W.x9===D.querySelector('iframe[name=x9]').contentWindow].join()),
 x10: t(()=>[cls(D.x10), cls(W.x10), cls(W.x11), cls(W.y11), cls(D.x11)].join()),
 form: t(()=>[cls(F.a1), cls(F.a2), cls(F['0x']), cls(F[7]), F[7]&&F[7].id, cls(F.item), F[0]===D.getElementById('a1')].join()),
 svg: t(()=>[W.sv===D.getElementById('sv'), W.svi===D.getElementById('svi'), cls(W.svn), cls(D.svn), cls(D.svf), cls(W.svf)].join()),
 kase: t(()=>[cls(D.pn), cls(D.PN), cls(W.pn), cls(W['']), cls(D[''])].join()),
 nest: t(()=>[cls(D.o1), cls(D.e1), cls(D.o2), cls(W.e1), cls(W.o2)].join()),
 tpl: t(()=>[cls(D.tpl), cls(W.tpl)].join()),
 idx: t(()=>[cls(D[0]), cls(W[0]), W.length].join()),
});
