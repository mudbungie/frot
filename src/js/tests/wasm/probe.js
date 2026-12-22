// The WebAssembly JavaScript API (js.md §26.6, bl-62f0): run on Firefox
// 153.0esr (identity.md §3.19 rig) over a blank page; its answers kept verbatim
// in firefox153.json. `shape.*` is the namespace and each interface (own keys in
// order, descriptors), `validate.*` one module per proposal, the rest behaviour:
// errors and their messages, traps, linking, values across the boundary,
// Memory/Table/Global, and when the asynchronous entry points settle. MODS are
// the modules, base64 (the .wat sources: tests/fixtures/wasm/probe/).
var MODS = {"bulk_memory": "AGFzbQEAAAABBAFgAAADAgEABQMBAAEKDQELAEEAQQBBAPwLAAs=", "custom_page_sizes": "AGFzbQEAAAAFBAEIAQA=", "exceptions": "AGFzbQEAAAABCAJgAX8AYAAAAwIBAQ0DAQAACg4BDAAGQEEBCAAHABoLCw==", "exnref": "AGFzbQEAAAABBAFgAAADAgEACggBBgAfQAALCw==", "extended_const": "AGFzbQEAAAAGCQF/AEEBQQJqCw==", "function_references": "AGFzbQEAAAABCQJgAABgAWMAAA==", "gc": "AGFzbQEAAAABBQFfAX8A", "io": "AGFzbQEAAAABKAhgAX8Bf2ACf38Bf2ABfgF+YAACf35gAX0BfWABbwFvYAFwAXBgAAACJQQDZW52AWYAAANlbnYBbQIAAQNlbnYBdAFwAAEDZW52AWcDfwADCQgBAgMEBQYABwYLAn8BQQcLfgBCCQsHWQ8DbXV0AwEDZzY0AwIBZgAAAW0CAAF0AQABZwMAA2FkZAABBGFkZDIAAQR3aWRlAAIEcGFpcgADA2YzMgAEA2V4dAAFBGZyZWYABgVjYWxsZgAHA25vcAAICi4IBwAgACABagsEACAACwYAQQFCAgsEACAACwQAIAALBAAgAAsGACAAEAALAgAL", "memory64": "AGFzbQEAAAAFAwEEAQ==", "multi_memory": "AGFzbQEAAAAFBQIAAQAB", "multi_value": "AGFzbQEAAAABBgFgAAJ/fwMCAQAKCAEGAEEBQQIL", "mutable_global": "AGFzbQEAAAAGBgF/AUEACwcFAQFnAwA=", "mvp": "AGFzbQEAAAABBQFgAAF/AwIBAAcFAQFmAAAKBgEEAEEBCw==", "reference_types": "AGFzbQEAAAABBgFgAW8BbwMCAQAEBAFvAAEKBgEEACAACw==", "relaxed_simd": "AGFzbQEAAAABBwFgAnt7AXsDAgEACgsBCQAgACAB/YACCw==", "sat_float": "AGFzbQEAAAABBgFgAX0BfwMCAQAKCAEGACAA/AAL", "sign_ext": "AGFzbQEAAAABBgFgAX8BfwMCAQAKBwEFACAAwAs=", "simd": "AGFzbQEAAAABBQFgAAF7AwIBAAoWARQA/QwAAAAAAAAAAAAAAAAAAAAACw==", "st": "AGFzbQEAAAABCQJgAX8Bf2AAAAIJAQNlbnYBZgAAAwIBAQgBAQoJAQcAQQUQABoL", "tail_call": "AGFzbQEAAAABBQFgAAF/AwIBAAoGAQQAEgAL", "threads": "AGFzbQEAAAABBQFgAAF/AwIBAAUEAQMBAQoKAQgAQQD+EAIACw==", "trap": "AGFzbQEAAAABCAJgAABgAAF/AwsKAQABAQEBAAAAAAQEAXAAAgUDAQABB1oJC3VucmVhY2hhYmxlAAEDb29iAAIEZGl2MAADCG92ZXJmbG93AAQHYmFkY29udgAFCG51bGxjYWxsAAYHc2lnY2FsbAAHB29vYmNhbGwACAdyZWN1cnNlAAkJBwEAQQALAQAKTgoEAEEBCwMAAAsJAEHwogQoAgALBwBBAUEAbQsLAEGAgICAeEF/bQsIAEMAAMB/qAsHAEEBEQAACwcAQQARAAALBwBBCREAAAsEABAJCw==", "wide_arithmetic": "AGFzbQEAAAABCgFgBH5+fn4Cfn4DAgEACg4BDAAgACABIAIgA/wTCw=="};
function b(n){var s=atob(MODS[n]),u=new Uint8Array(s.length);for(var i=0;i<s.length;i++)u[i]=s.charCodeAt(i);return u}
function err(f){try{var v=f();return 'ok:'+(typeof v==='bigint'?v+'n':Array.isArray(v)?'['+v.map(function(x){return typeof x==='bigint'?x+'n':String(x)})+']':String(v))}catch(e){return (e&&e.constructor?e.constructor.name:'?')+': '+(e&&e.message)}}
function flat(o,p,r){r=r||{};Object.keys(o).forEach(function(k){var v=o[k],key=p?p+'.'+k:k;if(v!==null&&typeof v==='object'&&!Array.isArray(v))flat(v,key,r);else r[key]=typeof v==='string'?v:JSON.stringify(v===undefined?'undef':v)});return r}
function d1(o,k){var d=Object.getOwnPropertyDescriptor(o,k);if(!d)return 'none';var f=(d.enumerable?'E':'-')+(d.configurable?'C':'-');
 if('value' in d)return f+(d.writable?'W':'-')+' '+(typeof d.value==='function'?d.value.name+'/'+d.value.length:typeof d.value==='object'?'object':typeof d.value+' '+String(d.value));
 return f+' get '+(d.get?d.get.name+'/'+d.get.length:'none')+' set '+(d.set?d.set.name+'/'+d.set.length:'none')}
function keys(o){return Object.getOwnPropertyNames(o).concat(Object.getOwnPropertySymbols(o).map(function(s){return '@@'+s.description.replace('Symbol.','')}))}
function shape(o){var r={};Object.getOwnPropertyNames(o).forEach(function(k){r[k]=d1(o,k)});Object.getOwnPropertySymbols(o).forEach(function(s){r['@@'+s.description.replace('Symbol.','')]=d1(o,s)});return r}
var W=WebAssembly, out={};
var NAMES=['compile','instantiate','validate','compileStreaming','instantiateStreaming','Module','Instance','Memory','Table','Global','CompileError','LinkError','RuntimeError','Tag','Exception','JSTag','promising','Suspending','SuspendError'];
out.shape={typeof:typeof W,tag:Object.prototype.toString.call(W),proto:Object.getPrototypeOf(W)===Object.prototype,global:d1(window,'WebAssembly'),order:keys(W).join(' '),ns:{},i:{}};
NAMES.forEach(function(k){out.shape.ns[k]=d1(W,k)});out.shape.ns.tag=d1(W,Symbol.toStringTag);out.shape.fnsrc=String(W.instantiate);out.shape.fnproto='prototype' in W.instantiate;
NAMES.forEach(function(k){var C=W[k];if(typeof C!=='function'||!C.prototype){return}
 out.shape.i[k]={ctorOrder:keys(C).join(' '),ctor:shape(C),protoOrder:keys(C.prototype).join(' '),proto:shape(C.prototype),parent:(Object.getPrototypeOf(C.prototype).constructor||{}).name,ctorParent:Object.getPrototypeOf(C)===Function.prototype?'Function.prototype':Object.getPrototypeOf(C).name,src:String(C)}});
out.shape.methodProto=['prototype' in W.Memory.prototype.grow,'prototype' in W.Module.exports,'prototype' in Object.getOwnPropertyDescriptor(W.Memory.prototype,'buffer').get];
out.validate={};
['bulk_memory','custom_page_sizes','exceptions','exnref','extended_const','function_references','gc','memory64','multi_memory','multi_value','mutable_global','mvp','reference_types','relaxed_simd','sat_float','sign_ext','simd','tail_call','threads','wide_arithmetic'].forEach(function(n){out.validate[n]=W.validate(b(n))});
out.err={
 garbage: err(function(){new W.Module(new Uint8Array([1,2,3]))}),
 empty: err(function(){new W.Module(new Uint8Array(0))}),
 notbuf: err(function(){new W.Module({})}),
 nonew: err(function(){W.Module(b('mvp'))}),
 val_notbuf: err(function(){return W.validate(5)}),
 val_noarg: err(function(){return W.validate()}),
 mem_noarg: err(function(){new W.Memory()}),
 mem_noinit: err(function(){new W.Memory({})}),
 mem_big: err(function(){new W.Memory({initial:65537})}),
 mem_maxlt: err(function(){new W.Memory({initial:2,maximum:1})}),
 inst_nomod: err(function(){new W.Instance({})}),
 gc_compile: err(function(){new W.Module(b('custom_page_sizes'))}),
 wide_compile: err(function(){new W.Module(b('wide_arithmetic'))}),
};
var m=new W.Memory({initial:1,maximum:3}); var b0=m.buffer;
out.mem={same:m.buffer===b0, len:b0.byteLength, tag:Object.prototype.toString.call(b0), grow0:m.grow(0), afterGrow0Same:m.buffer===b0, b0len:b0.byteLength, b0detached:b0.detached,
 grow1:m.grow(1), len2:m.buffer.byteLength, growTooMuch:err(function(){return m.grow(5)}), resizable:m.buffer.resizable, frozen:Object.isFrozen(m.buffer), ext:Object.isExtensible(m.buffer)};
var inst=new W.Instance(new W.Module(b('mvp')));
out.inst={exportsProto:Object.getPrototypeOf(inst.exports), frozen:Object.isFrozen(inst.exports), fname:inst.exports.f.name, flen:inst.exports.f.length, fsrc:String(inst.exports.f), same:inst.exports===inst.exports, fproto:Object.getPrototypeOf(inst.exports.f)===Function.prototype, call:inst.exports.f(), hasProto:'prototype' in inst.exports.f, asCtor:err(function(){new inst.exports.f()}), own:Object.getOwnPropertyNames(inst.exports.f)};
out.modstatic={imports:JSON.stringify(W.Module.imports(new W.Module(b('mvp')))), exports:JSON.stringify(W.Module.exports(new W.Module(b('mutable_global')))), exportsF:JSON.stringify(W.Module.exports(new W.Module(b('mvp'))))};

out.mem.transfer=err(function(){return new W.Memory({initial:1}).buffer.transfer()});out.mem.transferLen=err(function(){return new W.Memory({initial:1}).buffer.transfer(8)});out.mem.resizableApi=typeof W.Memory.prototype.toResizableBuffer;

var T=new W.Instance(new W.Module(b('trap'))).exports;
out.trap={};Object.keys(T).forEach(function(k){out.trap[k]=err(function(){return T[k]()})});
var io=new W.Module(b('io'));
function jsf(x){return x+100}
var mem=new W.Memory({initial:1}), tab=new W.Table({element:'anyfunc',initial:1}), glo=new W.Global({value:'i32'},3);
function imp(o){var e={f:jsf,m:mem,t:tab,g:glo};for(var k in o)e[k]=o[k];return {env:e}}
out.link={
 noarg: err(function(){new W.Instance(io)}),
 notobj: err(function(){new W.Instance(io,5)}),
 nomod: err(function(){new W.Instance(io,{})}),
 modnotobj: err(function(){new W.Instance(io,{env:5})}),
 nof: err(function(){new W.Instance(io,imp({f:undefined}))}),
 fnum: err(function(){new W.Instance(io,imp({f:5}))}),
 mbad: err(function(){new W.Instance(io,imp({m:{}}))}),
 tbad: err(function(){new W.Instance(io,imp({t:{}}))}),
 gbad: err(function(){new W.Instance(io,imp({g:{}}))}),
 gnum: err(function(){new W.Instance(io,imp({g:5})).exports.g.value}),
 gbig: err(function(){new W.Instance(io,imp({g:5n}))}),
 gmut: err(function(){new W.Instance(io,imp({g:new W.Global({value:'i32',mutable:true},1)}))}),
 gtype: err(function(){new W.Instance(io,imp({g:new W.Global({value:'f32'},1)}))}),
 msmall: err(function(){new W.Instance(io,imp({m:new W.Memory({initial:0})}))}),
 tsmall: err(function(){new W.Instance(io,imp({t:new W.Table({element:'anyfunc',initial:0})}))}),
 fsig: err(function(){new W.Instance(io,imp({f:T.unreachable}))}),
};
var I=new W.Instance(io,imp({})), X=I.exports;
function desc(o,k){var d=Object.getOwnPropertyDescriptor(o,k);return d?[d.enumerable,d.configurable,d.writable]:null}
out.exp={keys:Object.keys(X), desc:desc(X,'add'), memSame:X.m===mem, tabSame:X.t===tab, gloSame:X.g===glo, fSame:X.f===jsf, fName:X.f.name, fCall:err(function(){return X.f(1)}),
 addSame:X.add===X.add2, addName:X.add.name, add2Name:X.add2.name, addLen:X.add.length, mutTag:Object.prototype.toString.call(X.mut), mutVal:X.mut.value, g64:err(function(){return X.g64.value}),
 addMissing:err(function(){return X.add(1)}), addStr:err(function(){return X.add('2','3')}), addObj:err(function(){return X.add({valueOf:function(){return 4}},1)}), addBig:err(function(){return X.add(1n,2)}), addWrap:err(function(){return X.add(4294967295,2)}),
 wideNum:err(function(){return X.wide(5)}), wideBig:err(function(){return X.wide(-1n)}), wideHuge:err(function(){return X.wide(1n<<64n)}), wideStr:err(function(){return X.wide('7')}), wideBool:err(function(){return X.wide(true)}),
 pair:err(function(){return X.pair()}), pairIsArr:Array.isArray(X.pair()), f32:err(function(){return X.f32(0.1)}), nop:err(function(){return X.nop()}),
 ext:[X.ext(undefined)===undefined, X.ext(null)===null, X.ext(out)===out, X.ext(5)===5], fref:[X.fref(null)===null, X.fref(X.add)===X.add], frefJs:err(function(){return X.fref(jsf)}), frefNum:err(function(){return X.fref(5)}),
 callf:X.callf(1), thrown:(function(){var e=new Error('x');var J=new W.Instance(io,imp({f:function(){throw e}})).exports;try{J.callf(1)}catch(g){return g===e}})(),
 fRet:(function(){var J=new W.Instance(io,imp({f:function(){return '41.9'}})).exports;return [J.callf(1),J.f(1)]})(),
 thisArg:(function(){var t;var J=new W.Instance(io,imp({f:function(){t=this;return 0}})).exports;J.callf(1);return String(t)})(),
 setExport:err(function(){'use strict';X.add=1}), tabGet0:err(function(){return X.t.get(0)}),
 callThis:err(function(){return X.add.call(5,1,2)}), bound:err(function(){return X.add.bind(null,1)(2)}),
};
out.table={
 noarg:err(function(){new W.Table()}), noel:err(function(){new W.Table({initial:1})}), badel:err(function(){new W.Table({element:'i32',initial:1})}), noinit:err(function(){new W.Table({element:'anyfunc'})}),
 maxlt:err(function(){new W.Table({element:'anyfunc',initial:2,maximum:1})}), big:err(function(){new W.Table({element:'anyfunc',initial:10000001})}),
};
var t=new W.Table({element:'anyfunc',initial:2,maximum:3});
out.table.len=t.length; out.table.get0=err(function(){return t.get(0)}); out.table.get9=err(function(){return t.get(9)}); out.table.getNo=err(function(){return t.get()});
out.table.setFn=err(function(){return t.set(0,X.add)}); out.table.same=t.get(0)===X.add; out.table.setJs=err(function(){return t.set(0,jsf)}); out.table.setNum=err(function(){return t.set(0,5)});
out.table.setNull=err(function(){t.set(0,null);return t.get(0)}); out.table.set1=err(function(){t.set(0,X.add);t.set(0);return t.get(0)}); out.table.set9=err(function(){return t.set(9,null)});
out.table.grow=err(function(){return t.grow(1)}); out.table.len2=t.length; out.table.growMax=err(function(){return t.grow(1)}); out.table.grow0=err(function(){return t.grow(0)});
var te=new W.Table({element:'externref',initial:1});
out.table.ext=[te.get(0)===undefined, (te.set(0,out),te.get(0)===out), (te.set(0,null),te.get(0)===null), (te.set(0),te.get(0)===undefined)];
var ti=new W.Table({element:'externref',initial:1},7); out.table.init=ti.get(0); out.table.growInit=(ti.grow(1,8),ti.get(1)); out.table.growNoInit=(ti.grow(1),String(ti.get(2)));
out.table.anyfuncInit=err(function(){return new W.Table({element:'anyfunc',initial:1},X.add).get(0)===X.add});
out.global={
 noarg:err(function(){new W.Global()}), noval:err(function(){new W.Global({})}), badval:err(function(){new W.Global({value:'i8'})}),
 i32:err(function(){return new W.Global({value:'i32'}).value}), i64:err(function(){return new W.Global({value:'i64'}).value}), f32:err(function(){return new W.Global({value:'f32'},0.1).value}), f64:err(function(){return new W.Global({value:'f64'},0.1).value}),
 ext:err(function(){return new W.Global({value:'externref'}).value}), extV:err(function(){return new W.Global({value:'externref'},'x').value}), fn:err(function(){return new W.Global({value:'anyfunc'}).value}), fnBad:err(function(){return new W.Global({value:'anyfunc'},5).value}),
 i64num:err(function(){return new W.Global({value:'i64'},5).value}), i32big:err(function(){return new W.Global({value:'i32'},5n).value}), i32undef:err(function(){return new W.Global({value:'i32'},undefined).value}), v128:err(function(){return new W.Global({value:'v128'}).value}),
 setImm:err(function(){new W.Global({value:'i32'},1).value=2}), setMut:err(function(){var g=new W.Global({value:'i32',mutable:true},1);g.value=2.9;return g.value}), valueOf:err(function(){return new W.Global({value:'i32'},4).valueOf()}),
 setNoArg:err(function(){Object.getOwnPropertyDescriptor(W.Global.prototype,'value').set.call(new W.Global({value:'i32',mutable:true}))}),
 brand:err(function(){return Object.getOwnPropertyDescriptor(W.Global.prototype,'value').get.call({})}), expSet:err(function(){X.mut.value=9;return X.mut.value}), expImm:err(function(){X.g64.value=1n}),
};
out.memory={
 desc:err(function(){return new W.Memory({initial:'2'}).buffer.byteLength}), maxBig:err(function(){new W.Memory({initial:1,maximum:65537})}), shared:err(function(){new W.Memory({initial:1,shared:true})}), sharedOk:err(function(){return Object.prototype.toString.call(new W.Memory({initial:1,maximum:2,shared:true}).buffer)}),
 growNo:err(function(){return new W.Memory({initial:1}).grow()}), growNeg:err(function(){return new W.Memory({initial:1}).grow(-1)}), growStr:err(function(){return new W.Memory({initial:1}).grow('1')}),
 brand:err(function(){return Object.getOwnPropertyDescriptor(W.Memory.prototype,'buffer').get.call({})}), growBrand:err(function(){return W.Memory.prototype.grow.call({},1)}), notobj:err(function(){new W.Memory(5)}), initNeg:err(function(){new W.Memory({initial:-1})}), initNaN:err(function(){new W.Memory({initial:NaN})}),
 minimum:err(function(){return new W.Memory({minimum:1}).buffer.byteLength}), both:err(function(){return new W.Memory({minimum:1,initial:1})}),
 expGrow:(function(){var b0=X.m.buffer;X.m.grow(1);return [b0.byteLength,X.m.buffer.byteLength,mem.buffer===X.m.buffer]})(),
};
out.module={
 imports:JSON.stringify(W.Module.imports(io)), exports:JSON.stringify(W.Module.exports(io)), noarg:err(function(){return W.Module.exports()}), notmod:err(function(){return W.Module.imports({})}),
 cs:err(function(){var c=W.Module.customSections(io,'name');return c.length}), csNoName:err(function(){return W.Module.customSections(io)}), noBytes:err(function(){new W.Module()}),
 ab:err(function(){return Object.prototype.toString.call(new W.Module(b('mvp').buffer))}), dv:err(function(){return Object.prototype.toString.call(new W.Module(new DataView(b('mvp').buffer)))}),
 instNoNew:err(function(){return W.Instance(io)}), expProto:Object.getPrototypeOf(I)===W.Instance.prototype, ownKeys:Object.getOwnPropertyNames(I), brand:err(function(){return Object.getOwnPropertyDescriptor(W.Instance.prototype,'exports').get.call({})}),
 errNew:err(function(){var e=new W.RuntimeError('m');return [e.message,e.name,e instanceof Error,Object.prototype.toString.call(e),String(e)]}), errCall:err(function(){return W.CompileError('q') instanceof W.CompileError}),
 errStack:typeof new W.LinkError('x').stack, trapProps:(function(){try{T.unreachable()}catch(e){return [Object.getOwnPropertyNames(e).sort().join(), e instanceof W.RuntimeError, Object.getPrototypeOf(e)===W.RuntimeError.prototype]}})(),
};

var order=[];
out.start=(function(){var seen=[];new W.Instance(new W.Module(b('st')),{env:{f:function(x){seen.push(x);return 0}}});return seen})();
out.startThrow=err(function(){new W.Instance(new W.Module(b('st')),{env:{f:function(x){throw new RangeError('boom')}}})});
W.instantiate(b('mvp')).then(function(){order.push('wasm')}); W.compile(b('mvp')).then(function(){order.push('compile')}); Promise.resolve().then(function(){order.push('micro')}); setTimeout(function(){order.push('timer')},0);
var async={};
function rej(p){return p.then(function(v){return 'ok:'+Object.prototype.toString.call(v)},function(e){return e.constructor.name+': '+e.message})}
Promise.all([
 rej(W.instantiate(io)), rej(W.instantiate(io,5)), rej(W.instantiate(b('io'),{})), rej(W.instantiate()), rej(W.instantiate(5)), rej(W.compile()), rej(W.compile(b('mvp'))),
 rej(W.instantiateStreaming(new Response(b('mvp'),{headers:{'Content-Type':'application/wasm'}}))), rej(W.instantiateStreaming(new Response(b('mvp')))), rej(W.compileStreaming(Promise.resolve(new Response(b('mvp'),{headers:{'Content-Type':'application/wasm'}})))),
 rej(W.instantiateStreaming(new Response(new Uint8Array(3),{headers:{'Content-Type':'application/wasm'}}))), rej(W.compileStreaming(new Response(b('mvp'),{status:404,headers:{'Content-Type':'application/wasm'}}))),
 rej(W.compileStreaming(new Response(b('mvp'),{headers:{'Content-Type':'application/wasm; charset=utf-8'}}))), rej(W.compileStreaming(new Response(b('mvp'),{headers:{'Content-Type':'APPLICATION/WASM'}}))),
 rej(W.instantiate(b('st'),{env:{f:function(){throw new RangeError('boom')}}})),
]).then(function(r){out.async=r; setTimeout(function(){out.order=order; resolve(flat(out))},20)});

