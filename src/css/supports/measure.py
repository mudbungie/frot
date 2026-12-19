#!/usr/bin/env python3
"""Measure what Firefox's CSS.supports() accepts and write firefox153.txt
beside this script — the one source of `supports.rs`'s table (bl-07bb). The
table is generated: re-measure it for the next ESR, never edit it by hand.

usage: measure.py [FIREFOX]   (default: the identity.md §3.19 rig binary)

Candidates come from the browser itself where it can list them —
InspectorUtils (chrome context) names every property and the keywords each
one advertises — plus the named and system colours and the pseudo-class,
pseudo-element and font names below, which it does not list. Every candidate
is then judged by CSS.supports() in a page served from 127.0.0.1, so the
table holds only answers, never a candidate list. A keyword no candidate
source names is absent from the table, and frot answers it false.

Line format: `names: words`. A property line names every property sharing
one keyword set; `*` means any other identifier is accepted (a <custom-ident>
or family name) and `!w` that `w` is not; `--` that a dashed identifier
(`--a`) is; `@color` stands for the @color line.
The `@` lines: @wide (accepted by every property), @color, @selector (the
pseudo-classes and pseudo-elements selector() accepts, `(` marking a
functional one), @font-format and @font-tech."""
import http.server, json, os, re, socket, subprocess, sys, tempfile, threading, time, shutil

RIG = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser('~/.cache/frot-capture/rig/firefox/firefox')
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'firefox153.txt')
COLORS = '''aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue
blueviolet brown burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson
cyan darkblue darkcyan darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta
darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen darkslateblue darkslategray
darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue firebrick
floralwhite forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green greenyellow grey
honeydew hotpink indianred indigo ivory khaki lavender lavenderblush lawngreen lemonchiffon
lightblue lightcoral lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey lightpink
lightsalmon lightseagreen lightskyblue lightslategray lightslategrey lightsteelblue lightyellow
lime limegreen linen magenta maroon mediumaquamarine mediumblue mediumorchid mediumpurple
mediumseagreen mediumslateblue mediumspringgreen mediumturquoise mediumvioletred midnightblue
mintcream mistyrose moccasin navajowhite navy oldlace olive olivedrab orange orangered orchid
palegoldenrod palegreen paleturquoise palevioletred papayawhip peru pink plum powderblue purple
rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown seagreen seashell sienna
silver skyblue slateblue slategray slategrey snow springgreen steelblue tan teal thistle tomato
turquoise violet wheat white whitesmoke yellow yellowgreen accentcolor accentcolortext activetext
buttonborder buttonface buttontext canvas canvastext field fieldtext graytext highlight
highlighttext linktext mark marktext selecteditem selecteditemtext visitedtext activeborder
activecaption appworkspace background buttonhighlight buttonshadow captiontext inactiveborder
inactivecaption inactivecaptiontext infobackground infotext menu menutext scrollbar
threeddarkshadow threedface threedhighlight threedlightshadow threedshadow window windowframe
windowtext'''.split()
PSEUDOS = '''active active-view-transition active-view-transition-type after any-link autofill
backdrop before blank buffering checked checkmark closed column cue cue-region current default
defined details-content dir disabled empty enabled file-selector-button first first-child
first-letter first-line first-of-type focus focus-visible focus-within fullscreen future
grammar-error has has-slotted heading highlight host host-context hover in-range indeterminate
interest-source interest-target invalid is lang last-child last-of-type left link local-link
marker modal muted not nth-child nth-col nth-last-child nth-last-col nth-last-of-type
nth-of-type only-child only-of-type open optional out-of-range part past paused picker
picker-icon picture-in-picture placeholder placeholder-shown playing popover-open read-only
read-write required right root scope scroll-button scroll-marker scroll-marker-group search-text
seeking selection slotted spelling-error stalled state target target-current target-text
target-within user-invalid user-valid valid view-transition view-transition-group
view-transition-image-pair view-transition-new view-transition-old visited volume-locked where
xr-overlay -moz-any -moz-any-link -moz-broken -moz-color-swatch -moz-drag-over -moz-first-node
-moz-focus-inner -moz-focus-outer -moz-focusring -moz-full-screen -moz-last-node -moz-list-bullet
-moz-list-number -moz-loading -moz-locale-dir -moz-lwtheme -moz-meter-bar -moz-only-whitespace
-moz-placeholder -moz-progress-bar -moz-range-progress -moz-range-thumb -moz-range-track
-moz-read-only -moz-read-write -moz-selection -moz-submit-invalid -moz-suppressed
-moz-ui-invalid -moz-ui-valid -moz-user-disabled -moz-window-inactive -webkit-any
-webkit-any-link -webkit-autofill -webkit-details-marker -webkit-file-upload-button
-webkit-full-screen -webkit-inner-spin-button -webkit-input-placeholder -webkit-meter-bar
-webkit-outer-spin-button -webkit-progress-bar -webkit-progress-value -webkit-resizer
-webkit-scrollbar -webkit-scrollbar-button -webkit-scrollbar-corner -webkit-scrollbar-thumb
-webkit-scrollbar-track -webkit-scrollbar-track-piece -webkit-search-cancel-button
-webkit-search-decoration -webkit-slider-runnable-track -webkit-slider-thumb'''.split()
ARGS = ['a', '1', 'ltr', 'x', 'en', '*', '2n+1', '.a']
FORMATS = 'collection embedded-opentype opentype svg truetype woff woff2 opentype-variations truetype-variations woff-variations woff2-variations'.split()
TECHS = '''features-opentype features-aat features-graphite color-colrv0 color-colrv1 color-svg
color-sbix color-cbdt variations palettes incremental incremental-patch incremental-range
incremental-auto'''.split()

BODY = b'<!DOCTYPE html><title>t</title>'
class Page(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200); self.send_header('content-type', 'text/html; charset=utf-8')
        self.send_header('content-length', str(len(BODY))); self.end_headers(); self.wfile.write(BODY)
    def log_message(self, *a): pass

class Marionette:
    def __init__(self, port):
        self.s = socket.create_connection(('127.0.0.1', port)); self.buf = b''; self.id = 0; self.recv()
    def recv(self):
        while b':' not in self.buf: self.buf += self.s.recv(65536)
        n, _, rest = self.buf.partition(b':'); n = int(n)
        while len(rest) < n: rest += self.s.recv(1 << 20)
        self.buf = rest[n:]; return json.loads(rest[:n])
    def cmd(self, name, params):
        self.id += 1; m = json.dumps([0, self.id, name, params]).encode()
        self.s.sendall(str(len(m)).encode() + b':' + m); r = self.recv()
        if r[2]: raise RuntimeError(r[2])
        return r[3]
    def js(self, src, args, context):
        self.cmd('Marionette:SetContext', {'value': context})
        return self.cmd('WebDriver:ExecuteScript', {'script': src, 'args': args, 'scriptTimeout': 900000})['value']

CANDIDATES = '''var o = {};
InspectorUtils.getCSSPropertyNames({includeAliases: true, includeShorthands: true, includeExperimentals: true})
  .forEach(function (p) { try { o[p] = InspectorUtils.getCSSValuesForProperty(p); } catch (e) { o[p] = []; } });
return o;'''
JUDGE = '''var props = arguments[0], words = arguments[1], sels = arguments[2], o = {props: {}};
props.forEach(function (p) { if (!CSS.supports(p, 'inherit')) return;
  o.props[p] = {any: CSS.supports(p, 'frot-no-such-keyword'), dashed: CSS.supports(p, '--frot-no-such-name'), acc: words.filter(function (w) { return CSS.supports(p, w); })}; });
o.sel = sels.filter(function (s) { return CSS.supports('selector(' + s[1] + ')'); }).map(function (s) { return s[0]; });
o.fmt = arguments[3].filter(function (f) { return CSS.supports('font-format(' + f + ')'); });
o.tech = arguments[4].filter(function (f) { return CSS.supports('font-tech(' + f + ')'); });
return o;'''

def measure():
    srv = http.server.HTTPServer(('127.0.0.1', 0), Page)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    prof = tempfile.mkdtemp()
    open(os.path.join(prof, 'user.js'), 'w').write('user_pref("marionette.port", 0);\n')
    ff = subprocess.Popen([RIG, '--headless', '--marionette', '-remote-allow-system-access', '--no-remote',
                           '-profile', prof], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        pf = os.path.join(prof, 'MarionetteActivePort')
        while not (os.path.exists(pf) and open(pf).read().strip()): time.sleep(0.1)
        m = Marionette(int(open(pf).read()))
        m.cmd('WebDriver:NewSession', {'capabilities': {}})
        m.cmd('WebDriver:Navigate', {'url': 'http://127.0.0.1:%d/' % srv.server_port})
        advertised = m.js(CANDIDATES, [], 'chrome')
        words = set(COLORS)
        for values in advertised.values():
            for v in values: words.update(v.lower().split())
        words = sorted(w for w in words if re.fullmatch(r'-?[a-z_][a-z0-9_-]*', w))
        sels = []
        for name in PSEUDOS:
            for pre in (':', '::'):
                sels.append([pre + name, pre + name])
                sels += [[pre + name + '(', pre + name + '(' + a + ')'] for a in ARGS]
        got = m.js(JUDGE, [sorted(advertised), words, sels, FORMATS, TECHS], 'content')
        m.cmd('Marionette:Quit', {'flags': ['eForceQuit']})
    finally:
        ff.wait(30); shutil.rmtree(prof, ignore_errors=True)
    return got, words

def table(got, words):
    props = got['props']
    wide = set.intersection(*(set(p['acc']) for p in props.values()))
    color = set(props['color']['acc']) - wide
    sets = {}
    for name, p in sorted(props.items()):
        acc = set(p['acc']) - wide
        if p['any']:
            key = ('*',) + tuple('!' + w for w in sorted(set(words) - wide - acc))
        elif color <= acc:
            key = ('@color',) + tuple(sorted(acc - color))
        else:
            key = tuple(sorted(acc))
        sets.setdefault(('--',) * p['dashed'] + key, []).append(name)
    lines = ['# Generated by measure.py from Firefox 153.0esr (bl-07bb); do not edit.',
             '@wide: ' + ' '.join(sorted(wide)), '@color: ' + ' '.join(sorted(color)),
             '@selector: ' + ' '.join(sorted(set(got['sel']))),
             '@font-format: ' + ' '.join(got['fmt']), '@font-tech: ' + ' '.join(got['tech'])]
    lines += [' '.join(names) + ':' + ''.join(' ' + w for w in key) for key, names in sets.items()]
    return '\n'.join(lines) + '\n'

if __name__ == '__main__':
    got, words = measure()
    open(OUT, 'w').write(table(got, words))
    print('%s: %d properties' % (OUT, len(got['props'])))
