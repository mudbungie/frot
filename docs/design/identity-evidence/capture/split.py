# usage: split.py FILE -- write each plaintext ClientHello record in FILE to FILE.chN, list all records
import sys
fn = sys.argv[1]; b = open(fn, 'rb').read(); p = 0; n = 0
while p + 5 <= len(b):
    t, l = b[p], int.from_bytes(b[p+3:p+5], 'big')
    print('rec type', t, 'ver', b[p+1:p+3].hex(), 'len', l, 'hs' if t == 22 else '', b[p+5] if t == 22 else '')
    if t == 22 and b[p+5] == 1:
        n += 1; open('%s.ch%d' % (fn, n), 'wb').write(b[p:p+5+l])
    p += 5 + l
