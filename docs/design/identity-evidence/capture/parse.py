# usage: parse.py FILE...  -- dump the first ClientHello in each file
import sys, struct, hashlib
def parse(b):
    assert b[0] == 22, 'not handshake'
    rl = struct.unpack('>H', b[3:5])[0]
    o = {'record_ver': b[1:3].hex(), 'record_len': rl, 'hs_type': b[5], 'hs_len': int.from_bytes(b[6:9], 'big'), 'legacy_ver': b[9:11].hex()}
    p = 11 + 32
    sl = b[p]; o['sid_len'] = sl; p += 1 + sl
    cl = struct.unpack('>H', b[p:p+2])[0]; p += 2
    o['ciphers'] = [b[i:i+2].hex() for i in range(p, p+cl, 2)]; p += cl
    o['comp'] = b[p+1:p+1+b[p]].hex(); p += 1 + b[p]
    el = struct.unpack('>H', b[p:p+2])[0]; p += 2; end = p + el
    o['exts'] = []
    while p < end:
        t, l = struct.unpack('>HH', b[p:p+4]); o['exts'].append((t, l, b[p+4:p+4+l])); p += 4 + l
    o['trailing'] = len(b) - end
    return o
for fn in sys.argv[1:]:
    b = open(fn, 'rb').read()
    if not b: print(fn, 'EMPTY'); continue
    try: o = parse(b)
    except Exception as e: print(fn, 'ERR', e, b[:8].hex()); continue
    print('==', fn, 'record', o['record_ver'], o['record_len'], 'hs_len', o['hs_len'], 'legacy', o['legacy_ver'], 'sid', o['sid_len'], 'comp', o['comp'], 'trailing', o['trailing'])
    print('  ciphers', ','.join(o['ciphers']))
    print('  ext order', ','.join(str(t) for t, _, _ in o['exts']))
    for t, l, d in o['exts']:
        if t == 51:
            q = 2; ks = []
            while q < l:
                g, n = struct.unpack('>HH', d[q:q+4]); ks.append('%d:%d' % (g, n)); q += 4 + n
            print('  51 key_share', ks)
        elif t == 65037:
            # type(1) kdf(2) aead(2) config_id(1) enc_len(2) enc payload_len(2) payload
            enc = struct.unpack('>H', d[6:8])[0]; pl = struct.unpack('>H', d[8+enc:10+enc])[0]
            print('  65037 ech type', d[0], 'kdf', d[1:3].hex(), 'aead', d[3:5].hex(), 'cfg', d[5], 'enc', enc, 'payload', pl, 'total', l)
        elif t == 41:
            il = struct.unpack('>H', d[0:2])[0]; idl = struct.unpack('>H', d[2:4])[0]
            print('  41 psk total', l, 'identities', il, 'first identity', idl, 'binders', l - 2 - il)
        elif t == 0:
            print('  0 sni', d[5:].decode())
        else:
            print('  %d len %d %s' % (t, l, d.hex() if l <= 80 else d[:40].hex() + '...'))
