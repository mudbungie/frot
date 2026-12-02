# usage: survey.py HOSTS OUT -- real Firefox, chrome-context channel per host, record negotiated TLS parameters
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
    'user_pref("network.http.http3.enable", false);\n'
    'user_pref("browser.aboutwelcome.enabled", false);\n')
p = subprocess.Popen([FF, '--headless', '--marionette', '--no-remote', '-remote-allow-system-access', '--profile', prof],
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=dict(os.environ, MOZ_HEADLESS='1'))
JS = r'''
const [url, cb] = arguments;
try {
  const {NetUtil} = ChromeUtils.importESModule("resource://gre/modules/NetUtil.sys.mjs");
  let ch = NetUtil.newChannel({uri: url, loadUsingSystemPrincipal: true});
  ch.loadFlags |= Ci.nsIRequest.LOAD_BYPASS_CACHE | Ci.nsIRequest.INHIBIT_CACHING | Ci.nsIRequest.LOAD_ANONYMOUS;
  let t = setTimeout(() => cb({err: 'timeout'}), 15000);
  ch.asyncOpen({
    onStartRequest(r) {},
    onDataAvailable(r, s, o, c) { let b = Cc["@mozilla.org/binaryinputstream;1"].createInstance(Ci.nsIBinaryInputStream); b.setInputStream(s); b.readBytes(c); },
    onStopRequest(r, st) {
      clearTimeout(t);
      let si = ch.securityInfo, o = {status: st};
      try { o.http = ch.QueryInterface(Ci.nsIHttpChannel).responseStatus; } catch (e) {}
      if (si) { try { si.QueryInterface(Ci.nsITransportSecurityInfo);
        o.ver = si.protocolVersion; o.cipher = si.cipherName; o.group = si.keaGroupName; o.sig = si.signatureSchemeName;
        o.dc = si.isDelegatedCredential; o.resumed = si.resumed; o.alpn = si.negotiatedNPN; o.err = si.errorCodeString; } catch (e) { o.err = String(e); } }
      cb(o);
    }
  });
} catch (e) { cb({err: String(e)}); }
'''
out = open(sys.argv[2], 'w')
try:
    m = M(port); m.cmd('WebDriver:NewSession', {'capabilities': {}})
    m.cmd('Marionette:SetContext', {'value': 'chrome'})
    for h in open(sys.argv[1]).read().split():
        try:
            r = m.cmd('WebDriver:ExecuteAsyncScript', {'script': JS, 'args': ['https://' + h + '/'], 'scriptTimeout': 20000})['value']
        except Exception as e: r = {'err': str(e)[:100]}
        r['host'] = h; out.write(json.dumps(r) + '\n'); out.flush()
        time.sleep(0.3)
finally:
    try: m.cmd('Marionette:Quit', {'flags': ['eForceQuit']})
    except Exception: pass
    try: p.wait(10)
    except Exception: p.kill()
    shutil.rmtree(prof, ignore_errors=True)
