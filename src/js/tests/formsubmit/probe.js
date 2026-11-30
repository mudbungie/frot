// form.reset / submit / requestSubmit (bl-435e): run on Firefox 153.0esr
// (identity.md §3.19 rig) over form.html, its answers in firefox153.json.
var out = {};
var $ = function (id) { return document.getElementById(id); };
var t = function (k, f) { try { var v = f(); out[k] = v === undefined ? 'undefined' : v; } catch (e) { out[k] = 'THROW ' + e.name + ': ' + e.message; } };
var log = [];
['reset', 'submit', 'invalid'].forEach(function (type) { document.addEventListener(type, function (e) { log.push(type + ':' + e.target.id + ':' + e.bubbles + ':' + e.cancelable + ':' + e.isTrusted + ':' + Object.prototype.toString.call(e) + ':' + (e.submitter ? e.submitter.id : e.submitter)); }, true); });
t('shape', function () { return ['reset', 'submit', 'requestSubmit', 'checkValidity', 'reportValidity'].map(function (k) { return k + ':' + typeof HTMLFormElement.prototype[k] + ':' + (HTMLFormElement.prototype[k] || {}).length; }).join(' '); });
t('reset', function () {
  $('t').value = 'typed'; $('c').checked = false; $('c2').checked = true; $('r2').checked = true; $('o3').selected = true; $('ta').value = 'typed';
  var sel = function () { return [$('o1').selected, $('o2').selected, $('o3').selected].join(','); };
  var before = [$('c').checked, $('c2').checked, $('r1').checked, $('r2').checked, sel()].join(',');
  log.length = 0; var r = $('f').reset();
  return [before, r, $('c').checked, $('c2').checked, $('r1').checked, $('r2').checked, sel(), log.join(' ')].join(' | ');
});
t('resetValues', function () { $('t').value = 'typed'; $('ta').value = 'typed'; $('f').reset(); return [$('t').value, $('t').getAttribute('value'), $('ta').value].join(' | '); });
t('resetAttr', function () { $('c2').checked = true; $('f').reset(); $('c2').setAttribute('checked', ''); return $('c2').checked; });
t('resetCancel', function () { $('c').checked = false; var h = function (e) { e.preventDefault(); }; $('f').addEventListener('reset', h); log.length = 0; $('f').reset(); $('f').removeEventListener('reset', h); return $('c').checked + ' ' + log.join(' '); });
t('resetSelectNone', function () { var s = document.createElement('select'); s.innerHTML = '<option>a<option>b'; var f = document.createElement('form'); f.appendChild(s); var o = s.querySelectorAll('option'); o[1].selected = true; f.reset(); return o[0].selected + ' ' + o[1].selected; });
t('submitNoEvent', function () { log.length = 0; var h = function (e) { e.preventDefault(); }; document.addEventListener('submit', h); $('g').submit(); document.removeEventListener('submit', h); return log.join(' ') || 'none'; });
t('requestSubmitInvalid', function () { log.length = 0; $('f').requestSubmit(); return log.join(' '); });
t('requestSubmit', function () { $('req').value = 'v'; log.length = 0; var h = function (e) { e.preventDefault(); }; document.addEventListener('submit', h); $('f').requestSubmit(); $('f').requestSubmit($('sb')); document.removeEventListener('submit', h); return log.join(' '); });
t('requestSubmitBad', function () { return $('f').requestSubmit($('bb')); });
t('requestSubmitOther', function () { return $('f').requestSubmit($('gq')); });
t('requestSubmitForeign', function () { var b = document.createElement('button'); return $('g').requestSubmit(b); });
t('submitterProto', function () { return typeof SubmitEvent + ' ' + (typeof SubmitEvent === 'function' ? Object.getOwnPropertyNames(SubmitEvent.prototype).join(',') : ''); });
t('submitEventCtor', function () { var e = new SubmitEvent('submit', { submitter: $('b') }); return e.submitter.id + ' ' + e.bubbles + ' ' + new SubmitEvent('x').submitter; });
resolve(out);
