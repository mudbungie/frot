// XMLHttpRequest document responses (js.md §17): run on Firefox 153.0esr
// (identity.md §3.19 rig) against x.xml (application/xml), p.html and a
// malformed bad.xml; its answers kept in xhrdoc.json.
var out = {};
var S = function (o) { return Object.prototype.toString.call(o); };
function get(u, rt) { return new Promise(function (res) { var x = new XMLHttpRequest(); x.open('GET', u); if (rt !== undefined) x.responseType = rt; x.onloadend = function () { res(x); }; x.send(); }); }
function d(doc) { return doc === null ? 'null' : [S(doc), doc.contentType, doc.documentElement && doc.documentElement.nodeName, doc.URL === new URL(doc === null ? '' : '/', location.href).href ? 'root' : doc.URL.replace(location.origin, ''), doc.title, doc.defaultView].join(' | '); }
var steps = [
  ['xmlDefault', 'x.xml', undefined, function (x) { return [x.getResponseHeader('content-type'), d(x.responseXML), x.response === x.responseText].join(' ; '); }],
  ['xmlDoc', 'x.xml', 'document', function (x) { return [d(x.responseXML), x.response === x.responseXML, x.responseType].join(' ; '); }],
  ['htmlDefault', 'p.html', undefined, function (x) { return d(x.responseXML); }],
  ['htmlDoc', 'p.html', 'document', function (x) { return [d(x.response), x.response.getElementById('q').textContent, x.response.compatMode, x.response.readyState].join(' ; '); }],
  ['bad', 'bad.xml', 'document', function (x) { return d(x.response) + ' ; ' + d(x.responseXML); }],
  ['badDefault', 'bad.xml', undefined, function (x) { return d(x.responseXML); }],
  ['json', 'x.xml', 'json', function (x) { return x.response; }],
  ['type', 'x.xml', 'bogus', function (x) { return x.responseType; }],
];
var before = new XMLHttpRequest(); out.before = [before.responseXML, before.responseType, typeof Object.getOwnPropertyDescriptor(XMLHttpRequest.prototype, 'responseXML').get].join(' ');
(function next(i) {
  if (i === steps.length) return resolve(out);
  var s = steps[i];
  get(s[1], s[2]).then(function (x) { try { out[s[0]] = s[3](x); } catch (e) { out[s[0]] = 'THROW ' + e.name + ': ' + e.message; } next(i + 1); });
})(0);
