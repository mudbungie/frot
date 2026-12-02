# usage: ff.py URL [URL...]  -- one Firefox, fresh profile, navigates each URL in turn (2s apart)
import sys, os, json, time, subprocess, tempfile, shutil, random
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mn import M
FF = os.path.expanduser('~/.cache/frot-capture/rig/firefox/firefox')
port = random.randint(29000, 29900)
prof = tempfile.mkdtemp(prefix='ffprof-', dir=os.path.dirname(os.path.abspath(__file__)))
open(os.path.join(prof, 'user.js'), 'w').write(
    'user_pref("marionette.port", %d);\n' % port +
    'user_pref("browser.shell.checkDefaultBrowser", false);\n'
    'user_pref("datareporting.policy.dataSubmissionEnabled", false);\n'
    'user_pref("browser.aboutwelcome.enabled", false);\n')
p = subprocess.Popen([FF, '--headless', '--marionette', '--no-remote', '--profile', prof],
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=dict(os.environ, MOZ_HEADLESS='1'))
try:
    m = M(port); m.cmd('WebDriver:NewSession', {'capabilities': {'pageLoadStrategy': 'eager', 'acceptInsecureCerts': True}, 'acceptInsecureCerts': True})
    m.cmd('WebDriver:SetTimeouts', {'pageLoad': 8000})
    for url in sys.argv[1:]:
        try:
            m.cmd('WebDriver:Navigate', {'url': url})
            print(url, m.js("return document.title+'|'+document.body.innerText.slice(0,60)"))
        except Exception as e: print(url, 'ERR', str(e)[:120])
        time.sleep(2)
finally:
    try: m.cmd('Marionette:Quit', {'flags': ['eForceQuit']})
    except Exception: pass
    try: p.wait(10)
    except Exception: p.kill()
    shutil.rmtree(prof, ignore_errors=True)
