// :is()/:where() forgiving lists (bl-cc4e): run on Firefox 153.0esr
// (identity.md §3.19 rig) as a page script over page.html.
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function n(sel) { return function () { return D.querySelectorAll(sel).length; }; }
t('isTrail', n(':is(div >)'));
t('isLead', n(':is(> i)'));
t('isKeep', n(':is(div >, i)'));
t('whereKeep', n(':where(> b, i)'));
t('isEmpty', n(':is()'));
t('isSpace', n(':is( )'));
t('isCommas', n(':is(,)'));
t('isTrailComma', n(':is(i,)'));
t('isLeadComma', n(':is(,i)'));
t('isPseudoEl', n(':is(::before)'));
t('isPseudoElKeep', n(':is(i, ::before)'));
t('isUnknownPseudo', n(':is(:bogus, i)'));
t('isUnknownPseudoEl', n(':is(::bogus, i)'));
t('isBadAttr', n(':is([x=], i)'));
t('isBadAttrOnly', n(':is([x=])'));
t('isTwoColonClass', n(':is(::first-child, i)'));
t('isNested', n(':is(:is(> i), i)'));
t('isNestedNot', n(':is(:not(div >), i)'));
t('notIsBad', n('b:not(:is(div >))'));
t('notBad', n(':not(div >)'));
t('notKeep', n(':not(div >, i)'));
t('hasIsBad', n('div:has(:is(> i))'));
t('isInCompound', n('b:is(div >, #s1)'));
t('whereAll', n(':where(> a, + b)'));
t('isDoubleColon', n('::is(i)'));
t('isUnclosed', n(':is(i, div >'));
t('matches', function () { return D.getElementById('i').matches(':is(div >, i)'); });
t('closest', function () { return D.getElementById('i').closest(':where(+ x, div)').id; });
t('supports', function () { return CSS.supports('selector(:is(div >))'); });
t('supportsKeep', function () { return CSS.supports('selector(:is(div >, i))'); });
var c = function (id) { var s = getComputedStyle(D.getElementById(id)); return s.display + '/' + s.order; };
t('sheet', function () { return ['s1','s2','s3','s4','s5','s6','s7','s8','s9','i'].map(c).join(' '); });
resolve(out);
