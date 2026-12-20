// CSS escapes in selector identifiers (bl-03e4): run on Firefox 153.0esr
// (identity.md §3.19 rig) as a page script over selesc/page.html; its answers
// kept verbatim in firefox153.json.
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function n(sel) { return function () { var r = D.querySelectorAll(sel); return r.length + (r.length ? ':' + r[0].tagName : ''); }; }
t('colon', n('.md\\:flex'));
t('slash', n('.w-1\\/2'));
t('idDot', n('#a\\.b'));
t('hexDigit', n('.\\31 a'));
t('hexDigitNoSpace', n('.\\31a'));
t('hexSix', n('.\\000031a'));
t('hexSixSpace', n('.\\000031 a'));
t('hexTab', n('.\\31\ta'));
t('hexTwoSpaces', n('.\\31  a'));
t('bareDigit', n('.1a'));
t('bareDigitId', n('#1a'));
t('escDigit', n('.\\1a'));
t('brackets', n('.top-\\[117px\\]'));
t('tailwindArb', n('.\\[\\&\\>\\*\\]\\:p-4>*'));
t('escSpace', n('.a\\ b'));
t('escSpaceId', n('#x\\ y'));
t('escSpaceEnd', n('#x\\ '));
t('escEnd', n('a\\'));
t('escEndAttr', n('[x\\'));
t('escEndClass', n('.a\\'));
t('escEndBare', n('.\\'));
t('nonAscii', n('.é→'));
t('dashdash', n('.--'));
t('dashAlpha', n('.-a'));
t('dashDigit', n('.-1'));
t('dash', n('.-'));
t('underscoreDigit', n('._1'));
t('hexNull', n('.\\0'));
t('hexBig', n('.\\110000'));
t('hexMax', n('.a\\10ffff b'));
t('hexSurrogate', n('.\\d800'));
t('typeEsc', n('\\62'));
t('typeEscUpper', n('\\42'));
t('attrEsc', n('[\\6c ang]'));
t('attrValEsc', n('[lang=\\65 n]'));
t('attrValStrEsc', n('[lang="\\65 n"]'));
t('attrValStrQuote', n('[class="a\\"]'));
t('pseudoEsc', n('b:\\66irst-child'));
t('pseudoFnEsc', n(':\\6eot(b)'));
t('commaEsc', n('.a\\,b'));
t('notParen', n(':not(.a\\))'));
t('attrNum', n('[lang=1]'));
t('newlineEsc', n('.a\\\nb'));
var cs = ['md:flex', 'w-1/2', '1a', 'top-[117px]', '[&>*]:p-4', 'a b', '--', '-a', '_1', 'é→', 'a\ufffd'];
t('roundTrip', function () { return cs.map(function (s) { return CSS.escape(s) + '=' + D.querySelectorAll('.' + CSS.escape(s)).length; }).join(' '); });
resolve(out);
