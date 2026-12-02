import socket, json, sys, subprocess, time, os
class M:
    def __init__(s, port=2828):
        for _ in range(100):
            try:
                s.s = socket.create_connection(('127.0.0.1', port)); break
            except OSError: time.sleep(0.2)
        s.id = 0; s.recv()
    def recv(s):
        buf = b''
        while b':' not in buf: buf += s.s.recv(1)
        n, rest = buf.split(b':', 1); n = int(n)
        while len(rest) < n: rest += s.s.recv(n - len(rest))
        return json.loads(rest)
    def cmd(s, name, params=None):
        s.id += 1
        msg = json.dumps([0, s.id, name, params or {}]).encode()
        s.s.sendall(str(len(msg)).encode() + b':' + msg)
        r = s.recv()
        if r[2]: raise RuntimeError(r[2])
        return r[3]
    def js(s, src, args=None):
        return s.cmd('WebDriver:ExecuteScript', {'script': src, 'args': args or []})['value']
    def ajs(s, src):
        return s.cmd('WebDriver:ExecuteAsyncScript', {'script': src, 'args': [], 'scriptTimeout': 5000})['value']
