// Constraint validation (bl-27b2): run on Firefox 153.0esr (identity.md §3.19
// rig) over validity/page.html; its answers kept verbatim in flags153.json.
// Each key builds a control from markup in a connected form and reads its
// state back as one row:
// flags|valid|willValidate|validationMessage|checkValidity()|:invalid|:valid|invalid events heard.
var out = {}, D = document;
var FLAGS = ['valueMissing', 'typeMismatch', 'patternMismatch', 'tooLong', 'tooShort', 'rangeUnderflow',
  'rangeOverflow', 'stepMismatch', 'badInput', 'customError'];
function t(k, f) { try { out[k] = f(); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
var host = D.createElement('form');
D.body.appendChild(host);
function make(html) {
  host.innerHTML = html;
  return host.querySelector('#x') || host.firstElementChild;
}
function row(el) {
  var v = el.validity, n = 0;
  el.addEventListener('invalid', function () { n++; });
  return [FLAGS.filter(function (f) { return v[f]; }).join(','), v.valid, el.willValidate,
    JSON.stringify(el.validationMessage), el.checkValidity(), el.matches(':invalid'), el.matches(':valid'), n].join('|');
}
function r(k, html, f) { t(k, function () { var el = make(html); if (f) f(el); return row(el); }); }
// input: missing
r('text.req', '<input required>');
r('text.req.val', '<input required value=a>');
r('text.req.prop', '<input required>', function (e) { e.value = 'a'; });
r('text.req.ws', '<input required value=" ">');
r('text.req.dis', '<input required disabled>');
r('text.req.ro', '<input required readonly>');
r('text.req.fsdis', '<fieldset disabled><input id=x required></fieldset>');
r('text.req.legend', '<fieldset disabled><legend><input id=x required></legend></fieldset>');
r('text.req.datalist', '<datalist><input id=x required></datalist>');
r('hidden.req', '<input type=hidden required>');
r('button.req', '<input type=button required>');
r('reset.req', '<input type=reset required>');
r('submit.req', '<input type=submit required>');
r('image.req', '<input type=image required>');
r('search.req', '<input type=search required>');
r('password.req', '<input type=password required>');
r('number.req', '<input type=number required>');
r('number.req.bad', '<input type=number required value=abc>');
r('date.req', '<input type=date required>');
r('color.req', '<input type=color required>');
r('range.req', '<input type=range required>');
r('file.req', '<input type=file required>');
r('checkbox.req', '<input type=checkbox required>');
r('checkbox.req.on', '<input type=checkbox required checked>');
r('checkbox.req.prop', '<input type=checkbox required>', function (e) { e.checked = true; });
r('checkbox.req.unprop', '<input type=checkbox required checked>', function (e) { e.checked = false; });
r('checkbox.req.ro', '<input type=checkbox required readonly>');
r('radio.req', '<input type=radio name=g required id=x><input type=radio name=g>');
r('radio.req.other', '<input type=radio name=g id=x><input type=radio name=g required>');
r('radio.req.on', '<input type=radio name=g required id=x><input type=radio name=g checked>');
r('radio.req.prop', '<input type=radio name=g required id=x><input type=radio name=g>', function (e) { e.nextSibling.checked = true; });
r('radio.req.noname', '<input type=radio required>');
r('radio.req.dis', '<input type=radio name=g required disabled id=x><input type=radio name=g>');
// input: type mismatch
r('email.bad', '<input type=email value=a>');
r('email.ok', '<input type=email value=a@b>');
r('email.dot', '<input type=email value=a@b.c>');
r('email.uni', '<input type=email value="a@ü.test">');
r('email.ws', '<input type=email value=" a@b ">');
r('email.multi', '<input type=email multiple value="a@b, c">');
r('email.multiok', '<input type=email multiple value="a@b, c@d">');
r('url.bad', '<input type=url value=x>');
r('url.ok', '<input type=url value=http://a>');
r('url.ws', '<input type=url value=" http://a ">');
r('url.mailto', '<input type=url value=mailto:x>');
// pattern
r('pattern.bad', '<input pattern="[a-z]+" value=1>');
r('pattern.ok', '<input pattern="[a-z]+" value=ab>');
r('pattern.anchored', '<input pattern="ab" value=abc>');
r('pattern.alt', '<input pattern="a|b" value=ab>');
r('pattern.title', '<input pattern="[a-z]+" value=1 title="Lower case">');
r('pattern.broken', '<input pattern="(" value=1>');
r('pattern.v', '<input pattern="[\\p{L}--[a-z]]" value=A>');
r('pattern.vbad', '<input pattern="[(]" value="(">');
r('pattern.email', '<input type=email pattern=".+@b" value=a@c>');
r('pattern.number', '<input type=number pattern="1" value=2>');
r('pattern.empty', '<input pattern="a">');
r('pattern.multi', '<input type=email multiple pattern="a@.*" value="a@b,c@d">');
// length
r('maxlength', '<input maxlength=2 value=abcd>');
r('maxlength.prop', '<input maxlength=2>', function (e) { e.value = 'abcd'; });
r('minlength', '<input minlength=5 value=ab>');
r('minlength.prop', '<input minlength=5>', function (e) { e.value = 'ab'; });
r('ta.maxlength', '<textarea maxlength=2>abcd</textarea>');
r('ta.minlength.prop', '<textarea minlength=5></textarea>', function (e) { e.value = 'ab'; });
// range and step
r('num.under', '<input type=number min=5 value=3>');
r('num.over', '<input type=number max=5 value=7>');
r('num.step', '<input type=number step=2 value=3>');
r('num.stepmin', '<input type=number step=2 min=1 value=4>');
r('num.stepval', '<input type=number step=2 value=3>', function (e) { e.setAttribute('value', '3'); });
r('num.stepany', '<input type=number step=any value=3.3>');
r('num.default', '<input type=number value=1.5>');
r('num.under.step', '<input type=number min=5 step=2 value=2>');
r('num.big', '<input type=number max=10 step=3 value=100>');
r('num.dec', '<input type=number step=0.1 value=0.3>');
r('num.decbad', '<input type=number step=0.1 min=0 value=0.35>');
r('range.under', '<input type=range min=5 max=10 value=3>');
r('range.step', '<input type=range step=3 value=4>');
r('date.under', '<input type=date min=2020-01-02 value=2020-01-01>');
r('date.over', '<input type=date max=2020-01-02 value=2020-01-03>');
r('date.step', '<input type=date step=2 value=2020-01-02>');
r('date.badval', '<input type=date value=2020-13-01 required>');
r('month.over', '<input type=month max=2020-01 value=2020-02>');
r('month.step', '<input type=month step=2 value=2020-02>');
r('week.under', '<input type=week min=2020-W02 value=2020-W01>');
r('week.step', '<input type=week step=2 value=2020-W02>');
r('time.under', '<input type=time min=10:00 value=09:00>');
r('time.step', '<input type=time value=12:30:15>');
r('time.step2', '<input type=time step=900 value=12:10>');
r('time.wrap', '<input type=time min=22:00 max=02:00 value=23:00>');
r('time.wrapbad', '<input type=time min=22:00 max=02:00 value=12:00>');
r('dtl.over', '<input type=datetime-local max=2020-01-01T10:00 value=2020-01-01T11:00>');
r('dtl.step', '<input type=datetime-local value=2020-01-01T10:00:30>');
r('text.min', '<input min=5 value=3>');
// textarea, select, button
r('ta.req', '<textarea required></textarea>');
r('ta.req.val', '<textarea required>a</textarea>');
r('ta.req.prop', '<textarea required></textarea>', function (e) { e.value = 'a'; });
r('ta.req.ro', '<textarea required readonly></textarea>');
r('ta.req.ws', '<textarea required>\n</textarea>');
r('sel.req', '<select required><option value="">-</option><option>a</option></select>');
r('sel.req.ok', '<select required><option>a</option></select>');
r('sel.req.none', '<select required></select>');
r('sel.req.multi', '<select required multiple><option>a</option></select>');
r('sel.req.dis', '<select required disabled><option value="">-</option></select>');
r('sel.req.prop', '<select required><option value="">-</option><option>a</option></select>', function (e) { e.selectedIndex = 1; });
r('button', '<button></button>');
r('button.button', '<button type=button></button>');
r('button.reset', '<button type=reset></button>');
r('button.dis', '<button disabled></button>');
r('fieldset', '<fieldset><input required></fieldset>');
r('output', '<output></output>');
r('object', '<object></object>');
// custom validity
function cv(k, html, msg) { r(k, html, function (e) { e.setCustomValidity(msg); }); }
cv('cv.text', '<input>', 'Bad');
cv('cv.clear', '<input>', '');
cv('cv.req', '<input required>', 'Bad');
cv('cv.dis', '<input disabled>', 'Bad');
cv('cv.hidden', '<input type=hidden>', 'Bad');
cv('cv.buttonbtn', '<input type=button>', 'Bad');
cv('cv.ta', '<textarea></textarea>', 'Bad');
cv('cv.sel', '<select></select>', 'Bad');
cv('cv.button', '<button></button>', 'Bad');
cv('cv.buttontype', '<button type=button></button>', 'Bad');
cv('cv.fieldset', '<fieldset></fieldset>', 'Bad');
cv('cv.output', '<output></output>', 'Bad');
cv('cv.object', '<object></object>', 'Bad');
cv('cv.null', '<input>', null);
cv('cv.undef', '<input>', undefined);
cv('cv.num', '<input>', 5);
cv('cv.long', '<input>', 'x'.repeat(300));
t('cv.noarg', function () { return make('<input>').setCustomValidity(); });
t('cv.sym', function () { return make('<input>').setCustomValidity(Symbol()); });
t('cv.ret', function () { return String(make('<input>').setCustomValidity('a')); });
t('cv.move', function () {
  var e = make('<input>'); e.setCustomValidity('Bad');
  var d = D.createElement('div'); d.appendChild(e);
  var a = row(e); host.appendChild(e);
  return a + ' ' + row(e);
});
t('cv.clone', function () { var e = make('<input>'); e.setCustomValidity('Bad'); return row(e.cloneNode()); });
t('cv.type', function () { var e = make('<input>'); e.setCustomValidity('Bad'); e.type = 'hidden'; var a = row(e); e.type = 'text'; return a + ' ' + row(e); });
t('cv.reset', function () { var e = make('<input>'); e.setCustomValidity('Bad'); host.reset(); return row(e); });
t('detached', function () { var e = D.createElement('input'); e.required = true; return row(e); });
t('detached.cv', function () { var e = D.createElement('input'); e.setCustomValidity('x'); return row(e); });
// priority of messages
r('msg.req.pattern', '<input required pattern=a>', function (e) { e.setCustomValidity('C'); });
r('msg.pattern.range', '<input type=number min=5 step=2 value=2>');
r('msg.email.pattern', '<input type=email pattern=a value=b>');
resolve(out);
