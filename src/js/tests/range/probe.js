// Range probe (bl-7b6b): run on Firefox 153.0esr (identity.md §3.19 rig)
// over range/page.html; its answers kept verbatim in firefox153.json.
function t(f){try{var v=f();v=v===undefined?'undef':v===null?'null':typeof v==='object'?Object.prototype.toString.call(v):String(v)}catch(e){v=e.name+':'+e.message}return v}
// The members frot builds (js.md §19); the rest are a declared residual.
var BUILT=/^(set|collapse|select|clone(Range)?$|detach|createContextualFragment|toString|commonAncestorContainer|[A-Z_]+$|constructor)/;
var D=document,r={},p=D.getElementById('p');
function nm(n){return n===null?'null':n===D?'doc':n.nodeType===3?'#'+n.data:n.id||n.nodeName}
function st(x){return [nm(x.startContainer),x.startOffset,nm(x.endContainer),x.endOffset,x.collapsed,nm(x.commonAncestorContainer)].join(',')}
r.shape=t(()=>[typeof Range,typeof AbstractRange,typeof StaticRange,Object.getPrototypeOf(Range).name,Range.length,Object.getOwnPropertyNames(Range).join(' ')].join('|'));
r.names=t(()=>Object.getOwnPropertyNames(Range.prototype).filter(k=>BUILT.test(k)).join(' '));
r.anames=t(()=>Object.getOwnPropertyNames(AbstractRange.prototype).join(' '));
r.descs=t(()=>Object.getOwnPropertyNames(Range.prototype).filter(k=>k!=='constructor'&&BUILT.test(k)).map(k=>{var d=Object.getOwnPropertyDescriptor(Range.prototype,k);return k+':'+(d.get?'g':typeof d.value==='function'?'f'+d.value.length:'v'+d.value)}).join(' '));
r.consts=t(()=>['START_TO_START','START_TO_END','END_TO_END','END_TO_START'].map(k=>Range[k]).join());
r.newR=t(()=>st(new Range()));
r.create=t(()=>{var x=D.createRange();return st(x)+'|'+Object.prototype.toString.call(x)+'|'+(x instanceof AbstractRange)+'|'+Object.getOwnPropertyNames(x).join()});
r.snc=t(()=>{var x=D.createRange();x.selectNodeContents(p);return st(x)+'|'+x.toString()});
r.sncText=t(()=>{var x=D.createRange();x.selectNodeContents(p.firstChild);return st(x)});
r.sn=t(()=>{var x=D.createRange();x.selectNode(p.childNodes[1]);return st(x)+'|'+x.toString()});
r.snDoc=t(()=>{var x=D.createRange();x.selectNode(D)});
r.sncDoctype=t(()=>{var x=D.createRange();x.selectNodeContents(D.doctype)});
r.setStart=t(()=>{var x=D.createRange();x.setStart(p.firstChild,1);x.setEnd(p.lastChild,1);return st(x)+'|'+x.toString()});
r.setBad=t(()=>{var x=D.createRange();x.setStart(p.firstChild,9)});
r.setBad2=t(()=>{var x=D.createRange();x.setStart(D.doctype,0)});
r.setArg=t(()=>{var x=D.createRange();x.setStart(p)});
r.setNonNode=t(()=>{var x=D.createRange();x.setStart({},0)});
r.collapseAfter=t(()=>{var x=D.createRange();x.setStart(p,2);x.setEnd(p,1);return st(x)});
r.collapseBefore=t(()=>{var x=D.createRange();x.setEnd(p,1);x.setStart(p,2);return st(x)});
r.beforeAfter=t(()=>{var x=D.createRange(),b=p.childNodes[1];x.setStartBefore(b);x.setEndAfter(b);var y=D.createRange();y.setStartAfter(b);y.setEndBefore(p.lastChild);return st(x)+'|'+st(y)});
r.collapse=t(()=>{var x=D.createRange();x.selectNodeContents(p);x.collapse();var y=D.createRange();y.selectNodeContents(p);y.collapse(true);return st(x)+'|'+st(y)});
r.clone=t(()=>{var x=D.createRange();x.selectNodeContents(p);var y=x.cloneRange();return st(y)+'|'+(x!==y)});
r.detach=t(()=>{var x=D.createRange();x.selectNodeContents(p);x.detach();return st(x)});
r.toStr=t(()=>{var x=D.createRange();x.setStart(p.firstChild,1);x.setEnd(p.childNodes[1].firstChild,1);return x.toString()+'|'+String(x)});
r.ccf=t(()=>{var x=D.createRange();x.selectNodeContents(D.body);var f=x.createContextualFragment('<b>c</b><script>window.zz=1<\/script>');var o=[Object.prototype.toString.call(f),f.childNodes.length,f.ownerDocument===D,typeof window.zz];D.body.appendChild(f);o.push(typeof window.zz,window.zz);return o.join()});
r.ccfDefault=t(()=>{var x=D.createRange();var f=x.createContextualFragment('<td>a</td><p>b');return [f.childNodes.length,[].map.call(f.childNodes,n=>n.nodeName).join('/')].join()});
r.ccfTable=t(()=>{var x=D.createRange();x.selectNodeContents(D.getElementById('tr'));var f=x.createContextualFragment('<td>a</td>');return [f.childNodes.length,f.firstChild.nodeName].join()});
r.ccfText=t(()=>{var x=D.createRange();x.setStart(p.firstChild,0);var f=x.createContextualFragment('<i>q</i>');return f.firstChild.nodeName});
r.ccfArgs=t(()=>D.createRange().createContextualFragment());
r.ccfExternal=t(()=>{var x=D.createRange();x.selectNodeContents(D.body);var f=x.createContextualFragment('<script src="data:text/javascript,window.yy=2"><\/script>');D.body.appendChild(f);return typeof window.yy});
r.live=t(()=>{var x=D.createRange();x.setStart(p,3);x.setEnd(p,3);p.insertBefore(D.createTextNode('z'),p.firstChild);var o=st(x);p.firstChild.remove();return o});
r.liveRemove=t(()=>{var q=D.createElement('q');p.appendChild(q);var x=D.createRange();x.selectNodeContents(q);q.remove();return st(x)});
resolve(r);
