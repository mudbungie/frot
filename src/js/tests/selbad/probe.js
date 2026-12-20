// Invalid selectors Firefox refuses (bl-bf71): run on Firefox 153.0esr
// (identity.md §3.19 rig) as a page script over selbad/page.html; its
// answers kept verbatim in firefox153.json.
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function n(sel) { return function () { return D.querySelectorAll(sel).length; }; }
t('attrNoVal', n('[x=]'));
t('attrNoValSpace', n('[x= ]'));
t('attrNoValFlag', n('[x= i]'));
t('attrEmptyStr', n('[x=""]'));
t('attrOpenNoVal', n('[x='));
t('attrIncludesNoVal', n('[x~=]'));
t('trailChild', n('div >'));
t('trailChildNoSpace', n('div>'));
t('trailPlus', n('a +'));
t('trailTilde', n('a ~ '));
t('leadChild', n('> i'));
t('leadPlus', n('+ i'));
t('double', n('div > > i'));
t('doubleMixed', n('a + ~ i'));
t('listTrail', n('i, div >'));
t('isTrail', n(':is(div >)'));
t('isLead', n(':is(> i)'));
t('notTrail', n(':not(div >)'));
t('hasLead', n('div:has(> i)'));
t('hasTrail', n('div:has(i >)'));
t('hasDouble', n('div:has(> > i)'));
t('matchesTrail', function () { return D.querySelector('i').matches('div >'); });
t('closestLead', function () { return D.querySelector('i').closest('> div'); });
t('supportsTrail', function () { return CSS.supports('selector(div >)'); });
t('supportsLead', function () { return CSS.supports('selector(> div)'); });
t('supportsDouble', function () { return CSS.supports('selector(div > > i)'); });
t('supportsNoVal', function () { return CSS.supports('selector([x=])'); });
resolve(out);
