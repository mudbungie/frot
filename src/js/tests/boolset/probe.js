// Boolean reflections set true (bl-5e8c): run on Firefox 153.0esr (identity.md
// §3.19 rig) as a page script over boolset/page.html; its answers kept
// verbatim in firefox153.json. Each key: the attribute after `prop = true`,
// after a second `prop = true` over a value, and the outerHTML.
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function b(tag, prop, attr) {
  return function () {
    var e = D.createElement(tag);
    e[prop] = true;
    var first = e.getAttribute(attr), html = e.outerHTML;
    e.setAttribute(attr, 'x');
    e[prop] = 1;
    return JSON.stringify([first, html, e.getAttribute(attr)]);
  };
}
t('disabled', b('button', 'disabled', 'disabled'));
t('inputDisabled', b('input', 'disabled', 'disabled'));
t('open', b('details', 'open', 'open'));
t('defaultChecked', b('input', 'defaultChecked', 'checked'));
t('defaultSelected', b('option', 'defaultSelected', 'selected'));
t('hidden', b('div', 'hidden', 'hidden'));
resolve(out);
