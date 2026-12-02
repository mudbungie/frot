# usage: mask.py A B -- byte-compare two first-ClientHello records, modulo the per-connection random fields
import sys, struct
def load(fn):
    d = open(fn, 'rb').read()
    return bytes.fromhex(d.decode()) if fn.endswith('.hex') else d
def masked(b):
    l = int.from_bytes(b[3:5], 'big'); b = bytearray(b[:5+l]); notes = {}
    p = 11; b[p:p+32] = bytes(32); p += 32                      # client random
    sl = b[p]; b[p+1:p+1+sl] = bytes(sl); p += 1 + sl           # legacy session id (length kept)
    p += 2 + struct.unpack('>H', b[p:p+2])[0]; p += 1 + b[p]
    end = p + 2 + struct.unpack('>H', b[p:p+2])[0]; p += 2
    while p < end:
        t, n = struct.unpack('>HH', b[p:p+4]); d = p + 4
        if t == 51:                                             # key share payloads (groups, lengths kept)
            q = d + 2
            while q < d + n:
                m = struct.unpack('>H', b[q+2:q+4])[0]; b[q+4:q+4+m] = bytes(m); q += 4 + m
        if t == 65037:                                          # GREASE ECH: aead id in {1,3}, config id, enc, payload
            notes['aead'] = bytes(b[d+3:d+5]).hex(); assert notes['aead'] in ('0001', '0003')
            b[d+3:d+5] = bytes(2); b[d+5] = 0
            e = struct.unpack('>H', b[d+6:d+8])[0]; b[d+8:d+8+e] = bytes(e)
            pl = struct.unpack('>H', b[d+8+e:d+10+e])[0]; b[d+10+e:d+10+e+pl] = bytes(pl)
        p = d + n
    return bytes(b), notes
a, na = masked(load(sys.argv[1])); b, nb = masked(load(sys.argv[2]))
print(len(a), len(b), na, nb, 'IDENTICAL' if a == b else 'DIFFERENT')
if a != b:
    for i, (x, y) in enumerate(zip(a, b)):
        if x != y: print('first difference at byte', i, a[i-8:i+16].hex(), b[i-8:i+16].hex()); break
