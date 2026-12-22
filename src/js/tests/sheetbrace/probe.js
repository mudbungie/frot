var o = {}, d = function (id) { return getComputedStyle(document.getElementById(id)).display; };
for (var n = 1; n <= 18; n++) o['h' + n] = d('h' + n);
o.s2 = d('s2');
o.s3 = d('s3');
o.s6 = d('s6');
o.s7 = d('s7');
o.s14 = d('s14');
resolve(o);
