"""Assemble reviewed source and OpenWrt bundles only, without Git metadata."""
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import argparse
import hashlib
import json
import re
import audit

ROOT = audit.ROOT

VERSION = audit.VERSION
OUT = ROOT / "dist" / VERSION.rsplit(".", 1)[0]


def update_manifest(folder, version):
    setup = folder / f"Pulse-{version}-Setup.exe"
    if not setup.is_file() or getattr(setup.lstat(), "st_file_attributes", 0) & 0x400 or setup.is_symlink():
        raise ValueError("Expected a regular installer file")
    data = setup.read_bytes()
    pe = int.from_bytes(data[60:64], "little")
    if pe < 64 or data[pe:pe+4] != b"PE\0\0":
        raise ValueError("Invalid installer executable")
    # Inno's embedded help contains literal password placeholders. Exclude only
    # those help strings and the two known version resources from text scans.
    scan = data.replace(b'version="1.0.' b'0.0"\r\n    type="win32"', b"win32-manifest")
    for marker in ("/PASSWORD=" "password\r\nSp", "/PASSWORD=" " command line"):
        scan = scan.replace(marker.encode("utf-16le"), b"help-placeholder")
    ver = (version + ".0").encode("utf-16le")
    for field in ("FileVersion", "ProductVersion"):
        name = field.encode("utf-16le")
        scan = re.sub(re.escape(name) + rb"\x00{2,6}" + re.escape(ver) + rb"(?: \x00){0,24}\x00\x00", b"version-resource", scan)
    issues = list(audit.audit_exe(scan))
    if issues:
        raise ValueError("Installer audit failed: " + ", ".join(sorted(set(issues))))
    doc = dict(version=version, file=setup.name, sha256=hashlib.sha256(data).hexdigest(), size=len(data))
    destination = folder / "Pulse-update.json"
    temp = destination.with_suffix(".tmp")
    with temp.open("xb") as f:
        f.write(json.dumps(doc, separators=(",", ":")).encode("ascii"))
    temp.replace(destination)
    print(destination.name, "verified", setup.name)



def bundle(name, entries):
    path = OUT / name
    if path.is_symlink() or (path.exists() and getattr(path.lstat(), "st_file_attributes", 0) & 0x400):
        raise ValueError("Archive path is a link")
    if len(set(entries)) != len(entries) or any(not audit.ALLOW.fullmatch(name) for name in entries):
        raise ValueError("Unreviewed source file")
    with ZipFile(path, "w") as archive:
        for rel in entries:
            info = ZipInfo(rel)
            info.create_system = 3
            mode = 0o755 if rel in {"openwrt/pulse-monitor", "openwrt/import-targets", "openwrt/refresh"} else 0o644
            info.external_attr = (0o100000 | mode) << 16
            archive.writestr(info, (ROOT / rel).read_bytes(), compress_type=ZIP_DEFLATED)
    with ZipFile(path) as archive:
        if archive.namelist() != entries or any(
            archive.read(rel) != (ROOT / rel).read_bytes() for rel in entries
        ):
            raise RuntimeError("Archive verification failed")
    print(name, len(entries), "files verified")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--documents", action="store_true", help="Stage Windows documentation only")
    parser.add_argument("--installer", action="store_true", help="Require a verified installer and write Pulse-update.json")
    args = parser.parse_args()
    names = []
    if list(audit.audit_sources(ROOT, names)):
        raise SystemExit("Run source audit before packaging")
    OUT.mkdir(parents=True, exist_ok=True)
    if args.documents:
        for name in audit.WINDOWS_DOCS:
            dest = OUT / name
            if dest.is_symlink() or (dest.exists() and getattr(dest.lstat(), "st_file_attributes", 0) & 0x400):
                raise ValueError("Unexpected document link")
            dest.write_bytes(audit.windows_doc((ROOT / name).read_bytes(), VERSION))
        raise SystemExit(0)
    names.sort()
    bundle(f"Pulse-{VERSION}-source.zip", names)
    bundle(f"Pulse-{VERSION}-OpenWrt.zip", [n for n in names if n.startswith("openwrt/")
                                      or n in {"OPENWRT.md", "TELEMETRY.md", "CHECKS.md", "LICENSE", "THIRD_PARTY.md"}])
    if args.installer:
        update_manifest(OUT, VERSION)
