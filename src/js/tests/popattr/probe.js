// A shown popover whose popover attribute changes state (bl-3cd1): run on
// Firefox 153.0esr (identity.md §3.19 rig) over popattr/page.html, its answers
// kept verbatim in firefox153.json. Each case shows the popover from a focused
// #a, changes the attribute, and logs the events then and on later tasks.
var out = {}, D = document, log = [];
['blur','focusout','focus','focusin'].forEach(function(t){ D.addEventListener(t, function(e){ log.push(t+':'+(e.target.id||e.target.nodeName)+'>'+(e.relatedTarget?e.relatedTarget.id:'-')); }, true); });
['beforetoggle','toggle'].forEach(function(t){ D.addEventListener(t, function(e){ log.push(t+':'+e.target.id+':'+e.oldState+'>'+e.newState+(e.cancelable?'!':'')); }, true); });
function run(k, change, cb) {
  var a=D.getElementById('a'), p=D.getElementById('p');
  p.setAttribute('popover', '');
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
];
(function next(i){ if (i===cases.length) return resolve(out); run(cases[i][0], cases[i][1], function(){ next(i+1); }); })(0);
