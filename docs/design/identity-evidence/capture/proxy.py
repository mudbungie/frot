# usage: proxy.py LISTEN_PORT UPSTREAM_PORT OUTDIR   (UPSTREAM_PORT 0 = record then close)
import socket, sys, threading, os, time
lp, up, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
os.makedirs(out, exist_ok=True)
ls = socket.socket(); ls.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
ls.bind(('127.0.0.1', lp)); ls.listen(64)
n = [0]
def pump(a, b, f):
    try:
        while True:
            d = a.recv(65536)
            if not d: break
            if f: f.write(d); f.flush()
            b.sendall(d)
    except OSError: pass
    for s in (a, b):
        try: s.shutdown(socket.SHUT_RDWR)
        except OSError: pass
def handle(c, i):
    f = open(os.path.join(out, 'c%03d.bin' % i), 'wb')
    g = open(os.path.join(out, 's%03d.bin' % i), 'wb')
    if up == 0:
        c.settimeout(2)
        try:
            d = c.recv(65536); f.write(d)
        except OSError: pass
        f.close(); c.close(); return
    u = socket.create_connection(('127.0.0.1', up))
    threading.Thread(target=pump, args=(c, u, f), daemon=True).start()
    pump(u, c, g)
while True:
    c, _ = ls.accept(); n[0] += 1
    threading.Thread(target=handle, args=(c, n[0]), daemon=True).start()
