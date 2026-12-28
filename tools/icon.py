"""Render Pulse's globe at each shell size and embed it using Win32 resources."""
import ctypes as C
from ctypes import wintypes as W
from functools import lru_cache
import math
from pathlib import Path
from struct import pack
import sys
import zlib

LAND = (Path(__file__).resolve().parents[1] / "src/earth.bin").read_bytes()
SIZES = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)


def blend(a, b, weight):
    k = min(1., max(0., weight))
    return (a[0]+(b[0]-a[0])*k, a[1]+(b[1]-a[1])*k, a[2]+(b[2]-a[2])*k)


def globe(x, y, size):
    # Tilt the grid and the orbital path together.
    u, v = .894427*x-.447214*y, .447214*x+.894427*y
    d = u*u + v*v
    orbit = abs(math.hypot(u, v*2.7)-1.21) / 2.2
    stroke = max(.019, .98/size)
    beacon = math.hypot(u-.83, v-.326)
    col = None
    if d < 1:
        z = math.sqrt(1-d)
        lat = math.asin(.34202*z-.939693*v)
        lon = .14+math.atan2(u, .939693*z+.34202*v)
        light = min(1., max(0., .6*z-.54*v-.28*u))
        col = blend((5, 23, 45), (11, 111, 121), light)
        if size >= 40:
            ix = int((lon/math.tau+.5)*2880) % 2880
            iy = min(1439, int((.5-lat/math.pi)*1440))
            i = iy*2880+ix
            if LAND[i//8] & (128 >> (i%8)):
                col = blend((12, 72, 81), (45, 202, 166), light)
        n = 3 if size <= 24 else 5 if size < 64 else 7
        grid = min(abs(math.sin(lat*n)), abs(math.sin(lon*n))*math.cos(lat)) / n
        if grid < max(.006, 1./size):
            col = blend(col, (108, 255, 227), (.73 if size <= 32 else .55)*min(1., z*3))
        col = blend(col, (96, 252, 213), max((1-z)**5,1-(1-d)*min(12,size/4)))
    if v > 0 or d >= 1:
        if orbit < stroke:
            col = (165, 255, 229) if v > 0 else (72, 218, 198)
        elif col and orbit < stroke*2:
            col = blend(col, (5, 26, 47), .65)
    r = max(.102, 2.35/size)
    if beacon < r:
        col = (247, 255, 249)
    elif beacon < r*1.35:
        col = (6, 116, 113)
    elif col:
        col = blend(col, (36, 255, 196), .6*math.exp(-28*beacon*beacon))
    return col


def chunk(tag, data):
    return pack(">I",len(data))+tag+data+pack(">I", zlib.crc32(tag+data))


@lru_cache(None)
def render(size):
    samples = 6 if size < 64 else 3
    scale = 2.46 / size
    offsets = [(i+.5)/samples for i in range(samples)]
    rows = bytearray()
    for y in range(size):
        rows.append(0)
        for x in range(size):
            r = g = b = count = 0
            for dy in offsets:
                for dx in offsets:
                    c = globe((x+dx-size/2)*scale, (y+dy-size/2)*scale, size)
                    if c:
                        r += c[0]
                        g += c[1]
                        b += c[2]
                        count += 1
            if count:
                rows.extend((round(r/count), round(g/count), round(b/count),
                             round(count*255/(samples*samples))))
            else:
                rows.extend(bytes(4))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR",pack(">IIBBBBB",size,size,8,6,0,0,0))
            + chunk(b"IDAT",zlib.compress(rows,9))+chunk(b"IEND",b""))


def version_info(version):
    # Windows PE version blocks use UTF-16 and DWORD-aligned values/children.
    def wide(text):
        return (text + chr(0)).encode("utf-16le")

    def aligned(raw):
        return raw + bytes(-len(raw) % 4)

    def block(name, value=b"", children=(), text=True):
        length = len(value) // 2 if text else len(value)
        raw = aligned(pack("<HHH", 0, length, int(text)) + wide(name)) + value
        for child in children:
            raw = aligned(raw) + child
        return pack("<H", len(raw)) + raw[2:]

    major, minor, patch = map(int, version.split("."))
    ms, ls = major << 16 | minor, patch << 16
    fixed = pack("<13I", 0xFEEF04BD, 0x10000, ms, ls, ms, ls, 0x3f, 0, 0x40004, 1, 0, 0, 0)
    fields = {"CompanyName":"maximpalych", "FileDescription":"Pulse for Windows",
              "FileVersion":version, "InternalName":"Pulse", "OriginalFilename":"Pulse.exe",
              "ProductName":"Pulse", "ProductVersion":version}
    table = block("040904B0", children=[block(k,wide(v)) for k,v in fields.items()])
    strings = block("StringFileInfo", children=[table])
    translation = block("Translation", pack("<HH",0x409,1200),text=False)
    variables = block("VarFileInfo", children=[translation])
    return block("VS_VERSION_INFO",fixed,[strings,variables],text=False)


def install(exe):
    k = C.WinDLL("kernel32", use_last_error=True)
    begin, update, end = k.BeginUpdateResourceW, k.UpdateResourceW, k.EndUpdateResourceW
    begin.argtypes, begin.restype = [W.LPCWSTR,W.BOOL], W.HANDLE
    update.argtypes = [W.HANDLE,C.c_void_p,C.c_void_p,W.WORD,C.c_void_p,W.DWORD]
    end.argtypes = [W.HANDLE,W.BOOL]
    header = pack("<HHH", 0,1,len(SIZES))
    group, directory, payload = bytearray(header), bytearray(header), bytearray()
    from package import VERSION
    images = [(16,1,version_info(VERSION))]
    for idx, size in enumerate(SIZES,1):
        png = render(size)
        entry = pack("<BBBBHHI",size%256,size%256,0,0,1,32,len(png))
        group.extend(entry+pack("<H",idx))
        directory.extend(entry+pack("<I",6+16*len(SIZES)+len(payload)))
        payload.extend(png)
        images.append((3,idx,png))
    handle = begin(str(exe.resolve()),False)
    if not handle:
        raise C.WinError(C.get_last_error())
    try:
        for kind,num,data in images+[(14,1,bytes(group))]:
            if not update(handle,kind,num,0,data,len(data)):
                raise C.WinError(C.get_last_error())
    except BaseException:
        end(handle,True)
        raise
    if not end(handle,False):
        raise C.WinError(C.get_last_error())
    if not all(data in exe.read_bytes() for _,_,data in images):
        raise RuntimeError("Missing embedded icon")
    exe.with_suffix(".ico").write_bytes(directory+payload)


if __name__ == "__main__":
    install(Path(sys.argv[1]))
