# Compare a rebuilt libvillain_wear.so with the released one.
# Usage: python3 compare-elf.py released/libvillain_wear.so target/release/libvillain_wear.so
# Compares every ELF section byte for byte, then compares the symbol tables with the ThinLTO
# ".llvm.<number>" suffix of local symbol names removed. That number is a hash rustc derives from the
# crate's source files, so any edit to any file in the crate (comments included) changes it, without
# changing code or data.
import struct, sys, hashlib, re
def load(p):
    d = open(p, 'rb').read()
    assert d[:4] == b'\x7fELF' and d[4] == 2
    shoff, = struct.unpack_from('<Q', d, 0x28)
    shentsize, shnum, shstrndx = struct.unpack_from('<HHH', d, 0x3a)
    sh = [struct.unpack_from('<IIQQQQIIQQ', d, shoff + i * shentsize) for i in range(shnum)]
    so = sh[shstrndx][4]
    secs = {}
    for s in sh:
        name = d[so + s[0]:d.index(b'\0', so + s[0])].decode()
        secs[name] = (s, b'' if s[1] == 8 else d[s[4]:s[4] + s[5]])
    return secs
def symbols(secs):
    (sym, body), (_, strtab) = secs['.symtab'], secs['.strtab']
    out = []
    for i in range(0, len(body), 24):
        nm, info, other, shndx, val, size = struct.unpack_from('<IBBHQQ', body, i)
        name = strtab[nm:strtab.index(b'\0', nm)].decode('utf-8', 'replace')
        out.append((re.sub(r'\.llvm\.\d+$', '', name), info, other, shndx, val, size))
    return out
a, b = load(sys.argv[1]), load(sys.argv[2])
same = 0
for n in a:
    if n in b and a[n][1] == b[n][1] and a[n][0][5] == b[n][0][5]:
        same += 1
    else:
        print(f"differs: {n}")
print(f"identical sections: {same} of {len(a)} (sections only in the rebuild: {sorted(set(b) - set(a)) or 'none'})")
sa, sb = symbols(a), symbols(b)
print("symbol tables with .llvm.<hash> suffixes removed:", "identical" if sa == sb else "DIFFERENT")
