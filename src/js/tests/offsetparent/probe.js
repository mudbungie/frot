// offsetParent of every element with an id, of the elements of three shadow
// trees, of detached ones and of the root; then the same under a transformed
// root and a positioned body, and the accessor's shape.
//
// offsetTop and offsetLeft (`<key>.at`) are read where frot's flow and
// Firefox's place the same boxes: not of an inline box, whose origin is a
// font's metrics, nor of anything from the first table on — frot lays out no
// table, and takes no absolutely positioned box out of flow (layout.md §6) —
// but for the few in AT, which the test declares.
function shadow(id, html) {
  var r = document.getElementById(id).attachShadow({ mode: 'open' });
  r.innerHTML = html;
  return r;
}
var extra = {};
var s1 = shadow('host', '<div id="inshadow" style="position:relative"><div><slot></slot></div><p id="shadowp" style="margin:0">p</p></div>');
var s2 = shadow('relhost', '<div id="inshadow2"><slot></slot></div>');
var s3 = shadow('deephost', '<div id="inshadow3"><slot></slot><i id="shadowi">i</i></div>');
shadow('unslottedhost', '<div>no slot</div>');
extra.inshadow = s1.getElementById('inshadow');
extra.shadowp = s1.getElementById('shadowp');
extra.inshadow2 = s2.getElementById('inshadow2');
extra.inshadow3 = s3.getElementById('inshadow3');
extra.shadowi = s3.getElementById('shadowi');
extra.detached = document.createElement('div');
extra.orphan = extra.detached.appendChild(document.createElement('b'));
extra.html = document.documentElement;
extra.body = document.body;
['static', 'relative', 'absolute', 'fixed'].forEach(function (p) {
  var d = document.createElement('div');
  d.style.position = p;
  extra['html' + p] = document.documentElement.appendChild(d);
  extra['html' + p + 'kid'] = d.appendChild(document.createElement('div'));
});
extra.body2 = document.getElementById('nestmid').appendChild(document.createElement('body'));
extra.body2.style.margin = '0';
extra.body2kid = extra.body2.appendChild(document.createElement('div'));
function name(e) {
  if (e === null || e === undefined) return String(e);
  for (var k in extra) if (extra[k] === e) return k;
  return e.id || e.tagName;
}
function parent(e) {
  return name(e.offsetParent);
}
var AT = ['plainspan', 'nestb', 'irelkid', 'th', 'intdrel', 'abs', 'abskid', 'fixed', 'frelabs', 'frelfixed', 'ftransformfixed', 'htmlstatic'];
var out = {};
var flowing = true;
function read(key, e) {
  out[key] = parent(e);
  flowing = flowing && key !== 'table';
  if ((flowing && !/^(SPAN|B|I|U)$/.test(e.tagName)) || AT.indexOf(key) >= 0) {
    out[key + '.at'] = [e.offsetTop, e.offsetLeft].join();
  }
}
Array.prototype.forEach.call(document.querySelectorAll('[id]'), function (e) {
  read(e.id, e);
});
Object.keys(extra).forEach(function (k) {
  read(k, extra[k]);
});
var cs = function (id) {
  var e = extra[id] || document.getElementById(id);
  return getComputedStyle(e).position + '|' + getComputedStyle(e).getPropertyValue('position');
};
out.computed = ['plain', 'rel', 'sticky', 'posupper', 'posrelbogus', 'posinitial', 'inheritpos', 'none', 'abs', 'fixed', 'transform'].map(cs).join();
document.documentElement.style.transform = 'translateX(0)';
out.underTransformedRoot = [extra.body, extra.htmlstatic, extra.htmlfixed, extra.htmlfixedkid, document.getElementById('plain'), document.getElementById('fixed')].map(parent).join();
document.documentElement.style.transform = '';
document.body.style.position = 'relative';
out.underRelativeBody = [extra.body, extra.htmlstatic, document.getElementById('plain'), document.getElementById('fixed')].map(parent).join();
document.body.style.position = 'fixed';
out.underFixedBody = [extra.body, document.getElementById('plain')].map(parent).join();
document.body.style.position = '';
var d = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'offsetParent');
out.descriptor = [typeof d.get, typeof d.set, d.enumerable, d.configurable, d.get.name, d.get.length].join();
var names = Object.getOwnPropertyNames(HTMLElement.prototype);
out.neighbours = names[names.indexOf('offsetParent') - 1] + ',' + names[names.indexOf('offsetParent') + 1];
out.onElement = 'offsetParent' in Element.prototype;
try {
  d.get.call(document.getElementById('rect'));
  out.foreign = 'no throw';
} catch (e) {
  out.foreign = e.name + ': ' + e.message;
}
out.source = String(d.get);
resolve(out);
