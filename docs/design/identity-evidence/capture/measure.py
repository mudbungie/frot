# usage: BEFORE=path/to/frot AFTER=path/to/frot [ONLY=rig,after] measure.py OUT.jsonl SESSIONS ROUNDS GAP_SECONDS
# Challenge rate on medium.com and npmjs.com (identity.md §3.24): two frot builds and the rig, a fresh client per
# request, variants shuffled per round, the two sites alternating GAP_SECONDS apart. Appends one JSON line per request.
import sys, os, json, time, subprocess, tempfile, shutil, random
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mn import M
HERE = os.path.dirname(os.path.abspath(__file__))
FF = os.path.expanduser('~/.cache/frot-capture/rig/firefox/firefox')
SITES = {'medium': 'https://medium.com/', 'npmjs': 'https://www.npmjs.com/package/react'}

def frot(binary, url):
    try:
        out = subprocess.run([binary, url, '--out', 'text'], capture_output=True, timeout=60).stdout
        d = json.loads(out)
    except Exception as e:
        return {'err': str(e)[:80]}
    http = d.get('http') or {}
    cf = [h['value'] for h in http.get('headers', []) if h['name'].lower() == 'cf-mitigated']
    return {'status': d.get('status'), 'kind': (d.get('error') or {}).get('kind'), 'http': http.get('status'),
            'cf': cf[0] if cf else None, 'needs': d.get('needs'),
            'challenged': bool(cf) or http.get('status') == 403}

def rig(url):
    port = random.randint(29000, 29900)
    prof = tempfile.mkdtemp(prefix='ffprof-', dir=HERE)
    open(os.path.join(prof, 'user.js'), 'w').write(
        'user_pref("marionette.port", %d);\n' % port +
        'user_pref("browser.shell.checkDefaultBrowser", false);\n'
        'user_pref("datareporting.policy.dataSubmissionEnabled", false);\n'
        'user_pref("browser.aboutwelcome.enabled", false);\n')
    p = subprocess.Popen([FF, '--headless', '--marionette', '--no-remote', '--profile', prof],
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=dict(os.environ, MOZ_HEADLESS='1'))
    r = {}
    m = None
    try:
        m = M(port); m.cmd('WebDriver:NewSession', {'capabilities': {'pageLoadStrategy': 'eager'}})
        m.cmd('WebDriver:SetTimeouts', {'pageLoad': 20000})
        try:
            m.cmd('WebDriver:Navigate', {'url': url})
        except Exception as e:
            r['nav'] = str(e)[:80]
        v = m.js("const n=performance.getEntriesByType('navigation')[0]; return [document.title, n ? n.responseStatus : null]")
        r.update(title=v[0][:60], http=v[1])
        r['challenged'] = v[1] == 403 or v[0].startswith('Just a moment')
    except Exception as e:
        r['err'] = str(e)[:80]
    finally:
        try:
            if m: m.cmd('Marionette:Quit', {'flags': ['eForceQuit']})
        except Exception: pass
        try: p.wait(10)
        except Exception: p.kill()
        shutil.rmtree(prof, ignore_errors=True)
    return r

VARIANTS = {'rig': rig, 'before': lambda u: frot(os.environ['BEFORE'], u), 'after': lambda u: frot(os.environ['AFTER'], u)}
VARIANTS = {k: v for k, v in VARIANTS.items() if k in os.environ.get('ONLY', 'rig,before,after').split(',')}
out = open(sys.argv[1], 'a')
sessions, rounds, gap = int(sys.argv[2]), int(sys.argv[3]), float(sys.argv[4])
for s in range(sessions):
    for rnd in range(rounds):
        order = list(VARIANTS); random.shuffle(order)
        for v in order:
            for site in SITES:  # sites alternate: one site sees a request every 2*gap
                t = time.time()
                r = VARIANTS[v](SITES[site])
                r.update(variant=v, site=site, session=s, round=rnd, utc=time.strftime('%H:%M', time.gmtime(t)))
                out.write(json.dumps(r) + '\n'); out.flush()
                time.sleep(max(0, gap - (time.time() - t)))
