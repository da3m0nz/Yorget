"""Dumps every table of a keyboard layout DLL (x86, x64, WOW64 or ARM64
build) without addresses, and compares it with tables.txt.

    python compare.py kbdfapl.dll tables.txt     exit 1 on any difference
    python compare.py kbdfapl.dll                 print the dump
"""
import difflib, struct, sys
import pefile

def dump(path):
    pe = pefile.PE(path)
    base = pe.OPTIONAL_HEADER.ImageBase
    mm = pe.get_memory_mapped_image()
    rd = lambda va, n: mm[va - base:va - base + n]
    u8 = lambda va: rd(va, 1)[0]
    u16 = lambda va: struct.unpack('<H', rd(va, 2))[0]
    u32 = lambda va: struct.unpack('<I', rd(va, 4))[0]
    u64 = lambda va: struct.unpack('<Q', rd(va, 8))[0]
    rva = pe.DIRECTORY_ENTRY_EXPORT.symbols[0].address
    code = rd(base + rva, 16)
    machine = pe.FILE_HEADER.Machine
    if machine == 0x8664:                              # lea rax, [rip+x]
        i = code.index(b'\x48\x8d\x05')
        P, T = 8, base + rva + i + 7 + struct.unpack('<i', code[i + 3:i + 7])[0]
    elif machine == 0xaa64:                            # adrp x0 + add x0
        a, b = struct.unpack('<II', code[:8])
        imm = (((a >> 5) & 0x7ffff) << 2 | (a >> 29) & 3)
        imm = imm - (1 << 21) if imm & (1 << 20) else imm
        page = ((base + rva) & ~0xfff) + (imm << 12)
        P, T = 8, page + ((b >> 10) & 0xfff)
    else:                                              # mov eax, x (+ edx for WOW64)
        i = code.index(b'\xb8')
        T = struct.unpack('<I', code[i + 1:i + 5])[0]
        wow = b'\x99' in code[:10] or b'\x31\xd2' in code[:10] or b'\x33\xd2' in code[:10]
        P = 8 if wow else 4
    ptr = lambda va: u64(va) if P == 8 else u32(va)
    al = lambda x: (x + P - 1) // P * P
    out = []
    o, F = 0, {}
    for n in ['mods', 'vk', 'dead', 'kn', 'kne', 'knd', 'vsc']:
        F[n] = ptr(T + o); o += P
    maxvsc = u8(T + o); o = al(o + 1)
    F['e0'] = ptr(T + o); o += P
    F['e1'] = ptr(T + o); o += P
    flags = u32(T + o); o += 4
    nlg, cblg = u8(T + o), u8(T + o + 1); o = al(o + 2)
    lig = ptr(T + o)
    out.append(f"flags {hex(flags)} nLgMax {nlg} cbLg {cblg} lig {lig != 0}")
    m = F['mods']; a = ptr(m); bits = []
    while u8(a):
        bits.append((u8(a), u8(a + 1))); a += 2
    w = u16(m + P)
    out.append(f"vk2bit {bits} maxmod {w} modnum {[u8(m + P + 2 + i) for i in range(w + 1)]}")
    a = F['vk']; stride = al(P + 2)
    while ptr(a):
        t, n, sz = ptr(a), u8(a + P), u8(a + P + 1)
        out.append(f"-- table n={n} size={sz}"); a += stride; e = t
        while True:
            vk = u8(e)
            out.append(f"  vk={vk:02x} attr={u8(e + 1)} " + ' '.join(f"{u16(e + 2 + 2 * i):04x}" for i in range(n)))
            if vk == 0:
                break
            e += sz
    out.append(f"VSCtoVK max {maxvsc} {[f'{u16(F['vsc'] + 2 * i):04x}' for i in range(maxvsc)]}")
    for nm in ('e0', 'e1'):
        e = F[nm]; r = []
        while u8(e):
            r.append(f"{u8(e):02x}:{u16(e + 2):04x}"); e += 4
        out.append(f"{nm.upper()} {r}")
    def wstr(va):
        s = ''
        while u16(va):
            s += chr(u16(va)); va += 2
        return s
    for nm, label in (('kn', 'names'), ('kne', 'namesExt')):
        e = F[nm]; r = []
        while F[nm] and u8(e):
            r.append(f"{u8(e):02x}={wstr(ptr(e + P))}"); e += 2 * P
        out.append(f"{label} {r}")
    r = []; e = F['knd']
    while F['knd'] and ptr(e):
        r.append(wstr(ptr(e))); e += P
    out.append(f"namesDead {r} deadkeys {F['dead']}")
    return out

if __name__ == '__main__':
    got = dump(sys.argv[1])
    if len(sys.argv) < 3:
        print('\n'.join(got)); sys.exit(0)
    want = open(sys.argv[2], encoding='utf-8').read().splitlines()
    diff = list(difflib.unified_diff(want, got, 'expected', sys.argv[1], lineterm=''))
    if diff:
        print('\n'.join(diff)); sys.exit(1)
    print(f'{sys.argv[1]}: all tables match')
