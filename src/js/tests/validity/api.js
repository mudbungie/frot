// Constraint validation's interfaces and behaviours (bl-27b2): run on
// Firefox 153.0esr (identity.md §3.19 rig) over validity/page.html; its
// answers kept verbatim in api153.json. `<iface>.names` is a prototype's own
// keys among the members this ball builds, in order; `<iface>.desc.<k>` each
// one's descriptor; every other key builds its own fixture and reads one
// behaviour back as a row.
var out = {}, D = document;
function t(k, f) { try { out[k] = f(); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
var MINE = ('checkValidity reportValidity setCustomValidity showPicker autocomplete willValidate validity ' +
  'validationMessage required readOnly multiple formNoValidate pattern min max step type autofocus').split(' ');
function shape(tag, P, all) {
  var keys = Reflect.ownKeys(P).filter(function (k) { return all || MINE.indexOf(k) >= 0; });
  t(tag + '.names', function () { return keys.map(String).join(' '); });
  keys.forEach(function (k) {
    t(tag + '.desc.' + String(k), function () {
      var d = Object.getOwnPropertyDescriptor(P, k), f = function (x) { return x ? x.name + '/' + x.length : 'none'; };
      return (d.enumerable ? 'E' : '-') + (d.configurable ? 'C' : '-') + ('writable' in d ? (d.writable ? 'W' : '-') + ' ' +
        (typeof d.value === 'function' ? f(d.value) : String(d.value)) : ' get ' + f(d.get) + ' set ' + f(d.set));
    });
  });
}
['Input', 'TextArea', 'Button', 'FieldSet', 'Output', 'Object', 'Select', 'Form', ''].forEach(function (n) {
  shape(n ? 'HTML' + n + 'Element' : 'HTMLElement', window['HTML' + n + 'Element'].prototype);
});
shape('SVGElement', SVGElement.prototype);
shape('MathMLElement', MathMLElement.prototype);
shape('ValidityState', ValidityState.prototype, true);
var host = D.createElement('div'); D.body.appendChild(host);
function make(html) { host.innerHTML = html; return host.querySelector('#x') || host.firstElementChild; }
// ValidityState, the invalid event and reportValidity
t('vs.same', function () { var e = make('<input required>'); var v = e.validity; e.value = 'a'; return [v === e.validity, v.valid, String(v), Object.keys(v).length, Object.getPrototypeOf(v) === ValidityState.prototype].join('|'); });
t('vs.new', function () { return new ValidityState(); });
t('vs.call', function () { return ValidityState(); });
t('vs.foreign', function () { return Object.getOwnPropertyDescriptor(ValidityState.prototype, 'valid').get.call({}); });
t('ev', function () {
  var e = make('<form><input id=x required></form>'), r = [], f = host.firstChild;
  e.addEventListener('invalid', function (ev) { r.push(ev.constructor.name, ev.bubbles, ev.cancelable, ev.composed, ev.isTrusted, ev.eventPhase, ev.target === e, D.activeElement === e); });
  f.addEventListener('invalid', function () { r.push('form-heard'); }, true);
  f.addEventListener('invalid', function () { r.push('form-bubble'); });
  e.checkValidity(); return r.join('|');
});
t('ev.attr', function () { var e = make('<input required oninvalid="this.title=\'h\'">'); e.checkValidity(); return e.title + '|' + typeof e.oninvalid; });
t('ev.cancel', function () { var e = make('<input required>'); e.addEventListener('invalid', function (ev) { ev.preventDefault(); }); return e.checkValidity() + '|' + e.reportValidity(); });
function active() { return D.activeElement === D.body ? 'body' : D.activeElement.id; }
t('report', function () {
  var e = make('<input id=x required><input id=y>'), r = [];
  host.querySelector('#y').focus();
  e.addEventListener('invalid', function () { r.push('inv'); });
  e.addEventListener('focus', function () { r.push('focus'); });
  r.push(e.reportValidity(), active());
  return r.join('|');
});
t('report.cancel', function () {
  var e = make('<input id=x required><input id=y>');
  host.querySelector('#y').focus();
  e.addEventListener('invalid', function (ev) { ev.preventDefault(); });
  return e.reportValidity() + '|' + active();
});
t('report.valid', function () { return make('<input>').reportValidity(); });
t('report.dis', function () { return make('<input required disabled>').reportValidity(); });
t('report.hidden', function () { var e = make('<input id=x required style="display:none"><input id=y>'); host.querySelector('#y').focus(); return e.reportValidity() + '|' + active(); });
t('report.detached', function () { var e = D.createElement('input'); e.required = true; var n = 0; e.oninvalid = function () { n++; }; return e.reportValidity() + '|' + n; });
// A form: its controls hear `invalid` in tree order, owned from outside too.
function formRow(html, op) {
  var f = make(html), r = [], x = D.createElement('input');
  function heard(ev) { r.push(ev.target.id); }
  function sent(ev) { ev.preventDefault(); r.push('submit'); }
  D.addEventListener('invalid', heard, true);
  D.addEventListener('submit', sent);
  x.id = 'z'; D.body.appendChild(x); x.focus();
  r.push(op(D.getElementById('f') || f));
  r.push('active=' + active());
  D.removeEventListener('invalid', heard, true);
  D.removeEventListener('submit', sent);
  x.remove();
  return r.join('|');
}
var FORM = '<form id=f><input id=a required><input id=b><input id=c type=email value=x><fieldset id=fs><input id=d required></fieldset>' +
  '<button id=bt></button></form><input id=o form=f required>';
t('form.check', function () { return formRow(FORM, function (f) { return f.checkValidity(); }); });
t('form.report', function () { return formRow(FORM, function (f) { return f.reportValidity(); }); });
t('form.requestSubmit', function () { return formRow(FORM, function (f) { return f.requestSubmit(); }); });
t('form.requestSubmit.nv', function () { return formRow(FORM.replace('<form id=f>', '<form id=f novalidate>'), function (f) { return f.requestSubmit(); }); });
t('form.requestSubmit.fnv', function () { return formRow(FORM, function (f) { var b = f.querySelector('#bt'); b.formNoValidate = true; return f.requestSubmit(b); }); });
t('form.ok', function () { return formRow('<form id=f><input id=a></form>', function (f) { return f.checkValidity() + ',' + f.reportValidity(); }); });
t('form.cancel', function () {
  return formRow(FORM, function (f) {
    function no(ev) { if (ev.target.id === 'a') ev.preventDefault(); }
    f.addEventListener('invalid', no, true); var v = f.reportValidity(); f.removeEventListener('invalid', no, true); return v;
  });
});
t('form.matches', function () { var f = make(FORM); return f.matches(':invalid') + '|' + f.querySelector('#fs').matches(':invalid'); });
t('fs.check', function () { var f = make(FORM), fs = f.querySelector('#fs'), n = 0; fs.addEventListener('invalid', function () { n++; }, true); return fs.checkValidity() + '|' + fs.reportValidity() + '|' + n; });
t('form.cv', function () { var f = make('<form><input id=a></form>'); f.querySelector('#a').setCustomValidity('x'); return f.checkValidity() + '|' + f.matches(':invalid'); });
t('form.disabledfs', function () { return make('<form><fieldset disabled><input required></fieldset></form>').checkValidity(); });
t('focus.outbefore', function () { return formRow('<input id=o form=f required><form id=f><input id=a required></form>', function (f) { return f.reportValidity(); }); });
t('focus.outafter', function () { return formRow('<form id=f><input id=a></form><input id=o form=f required><input id=p form=f required>', function (f) { return f.reportValidity(); }); });
t('focus.first.hidden', function () { return formRow('<form id=f><input id=a required style=display:none><input id=b required></form>', function (f) { return f.reportValidity(); }); });
t('focus.select', function () { return formRow('<form id=f><select id=a required></select></form>', function (f) { return f.reportValidity(); }); });
// showPicker: no user activation in a script, so refused
function sp(k, html) { t(k, function () { return String(make(html).showPicker()); }); }
sp('sp.text', '<input>');
sp('sp.date', '<input type=date>');
sp('sp.dis', '<input disabled>');
sp('sp.ro', '<input readonly>');
sp('sp.robogus', '<input type=bogus readonly>');
sp('sp.hidden', '<input type=hidden>');
sp('sp.cbro', '<input type=checkbox readonly>');
sp('sp.colorro', '<input type=color readonly>');
sp('sp.fsdis', '<fieldset disabled><input id=x></fieldset>');
sp('sp.select', '<select><option>a</select>');
sp('sp.seldis', '<select disabled><option>a</select>');
sp('sp.fsdissel', '<fieldset disabled><select id=x></select></fieldset>');
t('sp.detached', function () { return D.createElement('select').showPicker(); });
t('sp.foreign', function () { return HTMLInputElement.prototype.showPicker.call({}); });
// autocomplete: the autofill detail tokens Firefox accepts
function ac(tag, v) { var e = D.createElement(tag); if (v !== null) e.setAttribute('autocomplete', v); return e.autocomplete || '-'; }
var ACS = [null, '', 'on', 'OFF', 'email', 'EMAIL', 'bogus', 'shipping email', 'section-x billing email', ' email ', 'email webauthn',
  'home email', 'home tel', 'cc-number', 'username', 'new-password', 'off email', 'on email', 'section-a', 'shipping', 'tel-national',
  'work tel webauthn', 'billing name', 'shipping home tel', 'home shipping tel', 'section-A shipping work email webauthn', 'section- name',
  'section-a section-b name', 'billing shipping name', 'SECTION-X NAME', 'webauthn', 'webauthn webauthn', 'on webauthn', 'section-a on',
  'shipping\tname', 'name\n', 'fax tel', 'home name'];
['input', 'select', 'textarea'].forEach(function (tag) { t('ac.' + tag, function () { return ACS.map(function (v) { return ac(tag, v); }).join(' '); }); });
var FIELDS = 'name honorific-prefix given-name additional-name family-name honorific-suffix nickname username new-password current-password ' +
  'one-time-code organization-title organization street-address address-line1 address-line2 address-line3 address-level4 address-level3 ' +
  'address-level2 address-level1 country country-name postal-code cc-name cc-given-name cc-additional-name cc-family-name cc-number cc-exp ' +
  'cc-exp-month cc-exp-year cc-csc cc-type transaction-currency transaction-amount language bday bday-day bday-month bday-year sex url photo ' +
  'tel tel-country-code tel-national tel-area-code tel-local tel-local-prefix tel-local-suffix tel-extension email impp';
t('ac.fields', function () { return FIELDS.split(' ').map(function (v) { return ac('input', v); }).join(' '); });
t('ac.hidden', function () { var e = D.createElement('input'); e.type = 'hidden'; return ['on', 'off', 'name'].map(function (v) { e.setAttribute('autocomplete', v); return e.autocomplete; }).join(' '); });
t('ac.set', function () { var e = D.createElement('input'); e.autocomplete = 'EMAIL'; return e.getAttribute('autocomplete') + '|' + e.autocomplete; });
t('ac.formowner', function () { host.innerHTML = '<form autocomplete=off><input id=x></form>'; return JSON.stringify(host.querySelector('#x').autocomplete); });
// autofocus, and the reflections validation reads
t('af', function () {
  var d = D.createElement('div'), s = D.createElementNS('http://www.w3.org/2000/svg', 'svg'), mm = D.createElementNS('http://www.w3.org/1998/Math/MathML', 'math');
  var r = [d.autofocus, s.autofocus, mm.autofocus];
  d.autofocus = true; s.autofocus = 1; mm.autofocus = 'x';
  r.push(JSON.stringify(d.getAttribute('autofocus')), JSON.stringify(s.getAttribute('autofocus')), JSON.stringify(mm.getAttribute('autofocus')), d.autofocus);
  d.autofocus = 0; r.push(d.hasAttribute('autofocus'));
  return r.join('|');
});
['required', 'readOnly', 'multiple', 'formNoValidate'].forEach(function (p) {
  t('input.' + p, function () { var e = D.createElement('input'); var r = [e[p]]; e[p] = 1; r.push(JSON.stringify(e.getAttribute(p.toLowerCase())), e[p]); e[p] = ''; r.push(e.hasAttribute(p.toLowerCase())); return r.join('|'); });
});
['pattern', 'min', 'max', 'step'].forEach(function (p) {
  t('input.' + p, function () { var e = D.createElement('input'); var r = [JSON.stringify(e[p])]; e[p] = 5; r.push(JSON.stringify(e.getAttribute(p)), JSON.stringify(e[p])); e[p] = null; r.push(JSON.stringify(e[p])); return r.join('|'); });
});
t('ta.required', function () { var e = D.createElement('textarea'); e.required = true; return e.getAttribute('required') + '|' + e.required + '|' + e.readOnly; });
t('button.formNoValidate', function () { var e = D.createElement('button'); e.formNoValidate = true; return e.getAttribute('formnovalidate') + '|' + e.formNoValidate; });
t('type', function () { return ['month', 'week', 'Email', 'bogus', '', ' text', 'datetime', 'DATETIME-LOCAL'].map(function (k) { var e = D.createElement('input'); e.setAttribute('type', k); return e.type; }).join(' '); });
t('type.set', function () { var e = D.createElement('input'); e.type = 'BOGUS'; return e.getAttribute('type') + '|' + e.type; });
t('ta.value', function () { var e = make('<textarea required></textarea>'); e.textContent = ''; e.value = 'b'; return e.textContent + '|' + e.value + '|' + e.defaultValue + '|' + e.validity.valid; });
t('face', function () {
  customElements.define('x-face', class extends HTMLElement { static formAssociated = true; constructor() { super(); this.i = this.attachInternals(); } });
  var e = make('<form><x-face id=x></x-face></form>'), i = e.i, n = 0;
  e.addEventListener('invalid', function () { n++; });
  var r = [i.willValidate, i.validity.valid, i.validity === i.validity];
  i.setValidity({ tooLong: true, customError: true }, 'Too long');
  r.push(i.validity.tooLong, i.validity.customError, i.validity.valid, i.validationMessage, i.checkValidity(), i.reportValidity(), n, e.matches(':invalid'), host.firstChild.checkValidity());
  e.setAttribute('readonly', '');
  r.push(i.willValidate, i.validationMessage, i.checkValidity());
  return r.join('|');
});
resolve(out);
