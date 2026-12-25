// <select> selectedness and the list of options (bl-425a): run on Firefox
// 153.0esr (identity.md §3.19 rig) over select/page.html; its answers kept
// verbatim in state153.json. Each key builds a select, runs a sequence of
// script writes, and reads back `selectedIndex:selected ids` after each.
var out = {}, D = document;
function t(k, f) { try { out[k] = f(); } catch (e) { out[k] = 'THROW ' + e; } }
function sel(html, attr) { var d = D.createElement('div'); d.innerHTML = '<select ' + (attr || '') + '>' + html + '</select>'; return d.firstChild; }
function ids(c) { return [].map.call(c, function (o) { return o.id || o.text; }).join(','); }
function st(s) { return s.selectedIndex + ':' + ids(s.selectedOptions); }
var ABC = '<option id=a>A</option><option id=b value=bv>B</option><option id=c>C</option>';
var ABsC = '<option id=a>A</option><option id=b selected>B</option><option id=c>C</option>';
// The list of options: `build` makes a select and hands it to `spec`.
function build(spec) { var s = D.createElement('select'); spec(s); return [].map.call(s.options, function (o) { return o.text; }).join(',') + '|' + s.length; }
function el(tag, kids) { var e = D.createElement(tag); (kids || []).forEach(function (k) { e.appendChild(typeof k === 'string' ? new Option(k) : k); }); return e; }
t('disableDefault',function(){var s=sel(ABC);s.options[0].disabled=true;return st(s);});
t('disableDefaultUnread',function(){var s=sel(ABC);s.options[0].disabled=true;s.appendChild(new Option('x'));return st(s);});
t('sizeAfter',function(){var s=sel(ABC);var r=st(s);s.size=3;return r+' '+st(s);});
t('sizeBefore',function(){var s=sel(ABC,'size=3');var r=st(s);s.size=1;r+=' '+st(s);s.appendChild(new Option('x'));return r+' '+st(s);});
t('attrAddC',function(){var s=sel(ABC);s.options[2].defaultSelected=true;var r=st(s);s.options[2].defaultSelected=false;return r+' '+st(s);});
t('scriptAthenAttrC',function(){var s=sel(ABC);s.options[0].selected=true;s.options[2].defaultSelected=true;return st(s);});
t('scriptBthenAttrA',function(){var s=sel(ABC);s.options[1].selected=true;s.options[0].defaultSelected=true;return st(s);});
t('attrCthenAttrA',function(){var s=sel(ABC);s.options[2].defaultSelected=true;s.options[0].defaultSelected=true;var r=st(s);s.options[0].defaultSelected=false;return r+' '+st(s);});
t('emptyThenAttr',function(){var s=sel(ABC);s.selectedIndex=-1;s.options[1].defaultSelected=true;return st(s);});
t('emptyThenAttrOff',function(){var s=sel('<option id=a>A</option><option id=b selected>B</option>');s.selectedIndex=-1;s.options[1].defaultSelected=false;var r=st(s);s.options[1].defaultSelected=true;return r+' '+st(s);});
t('emptyThenRemove',function(){var s=sel(ABC);s.selectedIndex=-1;s.options[2].remove();return st(s);});
t('emptyThenOptFalse',function(){var s=sel(ABC);s.selectedIndex=-1;s.options[2].selected=false;return st(s);});
t('emptyThenMultiple',function(){var s=sel(ABC);s.selectedIndex=-1;s.multiple=true;s.multiple=false;return st(s);});
t('enableFirst',function(){var s=sel('<option id=a disabled>A</option><option id=b>B</option>');s.options[0].disabled=false;return st(s);});
t('multiToSingle',function(){var s=sel(ABC,'multiple');s.options[0].selected=true;s.options[2].selected=true;s.multiple=false;var r=st(s);s.appendChild(new Option('x'));return r+' '+st(s);});
t('multiNoneToSingle',function(){var s=sel(ABC,'multiple');s.multiple=false;var r=st(s);s.appendChild(new Option('x'));return r+' '+st(s);});
t('selectedDirtyAttr',function(){var s=sel(ABC);s.options[1].selected=true;s.options[1].selected=false;s.options[1].defaultSelected=true;return st(s)+' '+s.options[1].selected;});
t('valueNoMatch',function(){var s=sel(ABC);s.value='zz';var r=st(s);s.options[0].text='Q';return r+' '+st(s);});
t('moveOption',function(){var s=sel(ABC),t2=sel('<option id=x>X</option>');t2.appendChild(s.options[0]);return st(s)+' '+st(t2);});
t('detachedOpt',function(){var o=new Option('x');o.selected=true;var r=o.selected;var o2=new Option('y','y',true);r+=' '+o2.selected;o2.defaultSelected=false;return r+' '+o2.selected;});
t('dsOpt',function(){var o=D.createElement('option');o.selected=true;o.defaultSelected=false;var s=sel('');s.appendChild(o);return o.selected+' '+st(s);});
t('hrReset',function(){var f=D.createElement('form');f.innerHTML='<select><option>A</option><option id=b>B</option></select>';var s=f.firstChild;s.selectedIndex=-1;f.reset();return st(s);});
t('parsed',function(){var s=sel('<option id=a>A</option><option id=b disabled selected>B</option>');return st(s);});
t('rivalDirtyBySelected',function(){var s=sel(ABsC);s.options[0].selected=true;s.options[0].selected=false;var r=st(s);s.options[1].defaultSelected=false;s.options[1].defaultSelected=true;return r+' '+st(s);});
t('rivalDirtyByIndex',function(){var s=sel(ABsC);s.selectedIndex=2;s.options[2].selected=false;var r=st(s);s.options[1].defaultSelected=false;s.options[1].defaultSelected=true;return r+' '+st(s);});
t('rivalDirtyByInsert',function(){var s=sel(ABsC);s.appendChild(new Option('S','s',true,true));s.lastChild.remove();var r=st(s);s.options[1].defaultSelected=false;s.options[1].defaultSelected=true;return r+' '+st(s);});
t('defaultPickDirty',function(){var s=sel('<option id=a>A</option><option id=b>B</option>');s.options[1].defaultSelected=true;s.options[1].defaultSelected=false;var r=st(s);s.options[0].defaultSelected=true;var r2=st(s);s.options[0].defaultSelected=false;return r+' '+r2+' '+st(s)+' '+s.options[0].selected;});
t('setSameAttr',function(){var s=sel(ABsC);s.options[2].selected=true;s.options[1].setAttribute('selected','x');return st(s);});
t('setAttrAgainNonDirty',function(){var s=sel(ABsC);s.selectedIndex=-1;s.options[0].setAttribute('selected','');return st(s);});
t('clone',function(){var s=sel(ABsC);s.options[2].selected=true;var c=s.cloneNode(true);return st(c)+' '+c.options[2].selected;});
t('textareaSel',function(){var s=sel(ABsC);s.options[0].selected=true;s.innerHTML='<option id=x>X</option><option id=y selected>Y</option>';return st(s);});
t('optSelTrueMulti',function(){var s=sel(ABsC,'multiple');s.options[0].selected=true;return st(s);});
t('valueSetDirty',function(){var s=sel(ABsC);s.value='C';s.options[2].selected=false;var r=st(s);s.options[1].defaultSelected=false;s.options[1].defaultSelected=true;return r+' '+st(s);});
t('optgroupDisabled',function(){var s=sel('<optgroup id=g><option id=a>A</option></optgroup><option id=b>B</option>');s.querySelector('optgroup').disabled=true;var r=st(s);s.appendChild(new Option('x'));return r+' '+st(s);});
t('detachSelected',function(){var s=sel(ABsC);var b=s.options[1];b.remove();return st(s)+' '+b.selected;});
t('selectedFalseMulti',function(){var s=sel(ABsC,'multiple');s.options[1].selected=false;return st(s);});
t('sizeZeroDefault',function(){return st(sel(ABsC.replace(' selected',''),'size=0'))+' '+st(sel(ABsC.replace(' selected',''),'size=2abc'));});
t('divInOptgroup',function(){return build(function(s){s.appendChild(el('optgroup',['A',el('div',['B'])]))})});
t('spanInDiv',function(){return build(function(s){s.appendChild(el('div',[el('span',['A'])]))})});
t('optInOpt',function(){return build(function(s){var o=new Option('A');o.appendChild(new Option('B'));s.appendChild(o)})});
t('hr',function(){return build(function(s){s.appendChild(el('hr',['A']))})});
t('nestedSelect',function(){return build(function(s){s.appendChild(el('div',[el('select',['A'])]))})});
t('optgroupInDiv',function(){return build(function(s){s.appendChild(el('div',[el('optgroup',['A'])]))})});
t('optgroupInOptgroup',function(){return build(function(s){s.appendChild(el('optgroup',[el('optgroup',['A'])]))})});
t('divInDivInOptgroup',function(){return build(function(s){s.appendChild(el('optgroup',[el('div',[el('div',['A'])])]))})});
t('svgOpt',function(){return build(function(s){var d=el('div');d.innerHTML='<svg><option>A</option></svg>';s.appendChild(d)})});
t('parsedDiv',function(){var d=D.createElement('div');d.innerHTML='<select><div><option>A</option></div><span>x</span><option>B</option></select>';return d.innerHTML+'|'+d.firstChild.length});
t('templateOpt',function(){return build(function(s){var tp=D.createElement('template');tp.content.appendChild(new Option('A'));s.appendChild(tp)})});
t('labelsSel',function(){var d=D.createElement('div');d.innerHTML='<label>x<select id=q></select></label><label for=q>y</label>';D.body.appendChild(d);var r=d.querySelector('select').labels.length;d.remove();return r});
resolve(out);
