// A shown popover whose popover attribute changes state (bl-3cd1): run on
// Firefox 153.0esr (identity.md §3.19 rig) over popattr/page.html, its answers
// kept verbatim in firefox153.json. Each case shows the popover from a focused
// #a, changes the attribute, and logs the events then and on later tasks.
var out = {}, D = document, log = [];
['blur','focusout','focus','focusin'].forEach(function(t){ D.addEventListener(t, function(e){ log.push(t+':'+(e.target.id||e.target.nodeName)+'>'+(e.relatedTarget?e.relatedTarget.id:'-')); }, true); });
['beforetoggle','toggle'].forEach(function(t){ D.addEventListener(t, function(e){ log.push(t+':'+e.target.id+':'+e.oldState+'>'+e.newState+(e.cancelable?'!':'')); }, true); });
function run(k, change, init, cb) {
  var a=D.getElementById('a'), p=D.getElementById('p');
  p.setAttribute('popover', init || '');
  a.focus(); p.showPopover();
  setTimeout(function(){
    log = [];
    change(p);
    var r = log.join(' ') + ' | active=' + (D.activeElement.id||D.activeElement.nodeName) + ' open=' + p.matches(':popover-open') + ' attr=' + p.getAttribute('popover');
    setTimeout(function(){ out[k] = r + ' | later: ' + log.slice(r.split(' | ')[0].split(' ').filter(Boolean).length).join(' '); if (p.matches(':popover-open')) p.hidePopover(); cb(); }, 20);
  }, 20);
}
var cases = [
 ['remove', function(p){ p.removeAttribute('popover'); }],
 ['toManual', function(p){ p.setAttribute('popover','manual'); }],
 ['toAuto', function(p){ p.setAttribute('popover','auto'); }],
 ['toBogus', function(p){ p.setAttribute('popover','xyz'); }],
 ['toggleAttr', function(p){ p.toggleAttribute('popover'); }],
 ['toHint', function(p){ p.setAttribute('popover','hint'); }],
 ['toAUTO', function(p){ p.setAttribute('popover','AUTO'); }],
 ['seen', function(p){ p.addEventListener('beforetoggle', function f(e){ log.push('attr-in-listener=' + p.getAttribute('popover') + ',open=' + p.matches(':popover-open')); p.removeEventListener('beforetoggle', f); }); p.setAttribute('popover','manual'); }],
 ['bothHidden', function(p){ var a=D.getElementById('a'); p.removeAttribute('popover'); }],
 // HTMLElement.popover (bl-52e4): null removes the attribute, a string sets it.
 ['idlNull', function(p){ p.popover = null; }],
 ['idlManual', function(p){ p.popover = 'manual'; }],
 // Only an auto or hint popover gives focus back when hidden (bl-7f29).
 ['manualHide', function(p){ p.hidePopover(); }, 'manual'],
 ['manualToHint', function(p){ p.setAttribute('popover','hint'); }, 'manual'],
 ['hintHide', function(p){ p.hidePopover(); }, 'hint'],
 ['manualThenAuto', function(p){ p.hidePopover(); p.setAttribute('popover','auto'); p.showPopover(); p.hidePopover(); }, 'manual'],
];
// The reflection itself: missing null, '' and any case of auto 'auto', hint
// 'hint', anything else 'manual'; null and undefined remove the attribute.
out.reflect = (function () {
  var h = D.getElementById('h'), d = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'popover'), r = [typeof d.get, typeof d.set, d.enumerable, 'popover' in h, h.popover];
  ['hint', '', 'AuTo', 'HINT', 'x', 0, undefined, 'auto', null].forEach(function (v) { h.popover = v; r.push(h.getAttribute('popover') + '/' + h.popover); });
  r.push(typeof D.createElementNS('http://www.w3.org/2000/svg', 'g').popover);
  return r.join(',');
})();
(function next(i){ if (i===cases.length) return resolve(out); run(cases[i][0], cases[i][1], cases[i][2], function(){ next(i+1); }); })(0);
