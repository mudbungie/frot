// hidden=until-found (bl-e2a5): run on Firefox 153.0esr (identity.md §3.19
// rig) as a page script over untilfound/page.html; its answers kept verbatim
// in firefox153.json. The element keeps its box, empty (its contents are
// skipped: content-visibility: hidden); a plain hidden element has none.
// Lengths are relative, since headless Firefox and frot differ in viewport
// width and line height: W is the viewport's width, L one line (#before's
// height), B the bottom of #before.
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
var line = D.getElementById('before').getBoundingClientRect();
function len(n) { return n === D.documentElement.clientWidth ? 'W' : n === line.height ? 'L' : n === line.bottom ? 'B' : n; }
function r(id) { return function () { var b = D.getElementById(id).getBoundingClientRect(); return [b.x, b.y, b.width, b.height].map(len).join(','); }; }
function cs(id) { return function () { return getComputedStyle(D.getElementById(id)).display; }; }
t('rectU', r('u'));
t('rectC', r('c'));
t('rectV', r('v'));
t('rectH', r('h'));
t('rectAfter', r('after'));
t('displayU', cs('u'));
t('displayV', cs('v'));
t('displayH', cs('h'));
t('displayC', cs('c'));
t('offsetU', function () { var e = D.getElementById('u'); return [len(e.offsetWidth), e.offsetHeight].join(','); });
t('offsetC', function () { var e = D.getElementById('c'); return [len(e.offsetWidth), len(e.offsetHeight)].join(','); });
t('focusU', function () { var e = D.getElementById('v'); e.focus(); return D.activeElement === e; });
t('focusC', function () { var e = D.getElementById('fb'); e.focus(); return D.activeElement === e; });
resolve(out);
