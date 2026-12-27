"""Verify our Windows package with only Python's standard library (3.11+)."""
from __future__ import annotations

import argparse
import hashlib
import posixpath
import re
import subprocess
import struct
import sys
import tomllib
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]


def check(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def executable(data: bytes, version: str) -> list[str]:
    """Check PE32+, native GUI subsystem, resources and imported DLL names."""
    u16 = lambda offset: struct.unpack_from("<H", data, offset)[0]
    u32 = lambda offset: struct.unpack_from("<I", data, offset)[0]
    check(data[:2] == b"MZ", "Missing DOS signature")
    pe = u32(60)
    check(data[pe:pe+4] == b"PE\0\0", "Missing PE signature")
    check(u16(pe+4) == 0x8664, "Expected AMD64")
    optional = pe + 24
    check(u16(optional) == 0x20B, "Expected PE32+")
    check(u16(optional+68) == 2, "Expected GUI subsystem")
    first = optional + u16(pe+20)
    sections = []
    for i in range(u16(pe+6)):
        offset = first + 40*i
        entry = struct.unpack_from("<8sIIII", data, offset)
        sections.append(entry)

    def to_offset(address: int) -> int:
        for _, _, va, size, raw in sections:
            if va <= address < va+size:
                return raw + (address-va)
        raise ValueError("Missing section for the import table")

    check(any(name.startswith(b".rsrc") for name, *_ in sections), "Missing resources")
    check(b"Microsoft.Windows.Common-Controls" in data, "Missing controls manifest")
    check(b"PerMonitorV2" in data and b"asInvoker" in data, "Missing DPI or trust declaration")
    check(version.encode("utf-16-le") in data, "Missing version resource")
    check("LUMI · 星光小屋".encode("utf-16-le") in data, "Missing app name")
    descriptor = to_offset(u32(optional+120))
    imports = []
    while u32(descriptor+12):
        pos = to_offset(u32(descriptor+12))
        name = data[pos:data.index(b"\0", pos)].decode("ascii").lower()
        imports.append(name)
        descriptor += 20
    return sorted(set(imports))


def contents(path: Path, directory: str) -> dict[str, bytes]:
    files = {}
    with zipfile.ZipFile(path) as archive:
        check(archive.testzip() is None, "CRC mismatch")
        for member in archive.infolist():
            name = PurePosixPath(member.filename)
            check(not name.is_absolute() and ".." not in name.parts, f"Bad path {name}")
            check(name.parts[0] == directory, f"Unexpected top-level folder {name}")
            key = name.relative_to(directory).as_posix()
            check("\\" not in key and ":" not in key, f"Bad path {key}")
            check(key not in files, f"Duplicate entry {key}")
            files[key] = archive.read(member)
    return files


def check_links(files: dict[str, bytes]) -> int:
    """Validate relative Markdown links inside a package, including folders."""
    count = 0
    for name, data in files.items():
        if not name.endswith(".md"):
            continue
        for link in re.findall(r"\]\(([^)]+)\)", data.decode("utf-8")):
            if link.startswith(("https://", "http://", "#")):
                continue
            target = posixpath.normpath(posixpath.join(posixpath.dirname(name), link.split("#")[0]))
            check(target in files or any(key.startswith(target + "/") for key in files),
                  f"Broken link in {name} to {target}")
            count += 1
    return count


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, help="Inspect only this executable")
    args = parser.parse_args()
    meta = tomllib.loads((ROOT/"Cargo.toml").read_text(encoding="utf-8"))
    version = meta["package"]["version"]
    app = args.exe or ROOT/"LUMI.exe"
    data = app.read_bytes()
    imports = executable(data, version)
    print(f"Windows x64 GUI {version} | {len(data)} bytes")
    print("Imports", ", ".join(imports))
    if args.exe:
        return
    # Panic locations should use stable build paths, not a developer profile.
    lowered = data.lower()
    check(b":\\users\\" not in lowered and b":/users/" not in lowered,
          "A Windows user directory is embedded in the release")
    check(str(ROOT).lower().encode() not in lowered,
          "Local workspace path embedded in the release")
    expected = {
        "advapi32.dll", "bcrypt.dll", "bcryptprimitives.dll", "cfgmgr32.dll",
        "comctl32.dll", "comdlg32.dll", "crypt32.dll", "dwmapi.dll", "gdi32.dll",
        "imm32.dll", "kernel32.dll", "msvcrt.dll", "ntdll.dll", "ole32.dll",
        "oleaut32.dll", "powrprof.dll", "psapi.dll", "rpcrt4.dll", "secur32.dll",
        "shcore.dll", "shell32.dll", "shlwapi.dll", "ucrtbase.dll", "user32.dll",
        "userenv.dll", "version.dll", "winhttp.dll", "winmm.dll", "ws2_32.dll",
    }
    unexpected = {x for x in imports if x not in expected and not x.startswith("api-ms-win-")}
    check(not unexpected, f"Review additional runtime dependencies {unexpected}")
    base = "LUMI-" + version
    dist = ROOT / "dist"
    packages = [dist/f"{base}-windows-x64.zip", dist/f"{base}-source.zip"]
    lines = (dist/"SHA256SUMS.txt").read_text(encoding="utf-8-sig").splitlines()
    manifest = dict(reversed(line.split("  ", 1)) for line in lines)
    vendor = dist/f"{base}-dependencies.zip"
    if vendor.name in manifest:
        packages.append(vendor)
    check(len(manifest) == len(lines) and set(manifest) == {f.name for f in [app, *packages]},
          "Unexpected checksum list")
    for file in [app, *packages]:
        check(hashlib.sha256(file.read_bytes()).hexdigest() == manifest.get(file.name),
              f"Checksum mismatch {file.name}")
    if vendor in packages:
        subprocess.run([sys.executable, str(ROOT/"scripts"/"bundle-deps.py"), "--verify"], check=True)
    portable = contents(packages[0], base)
    source = contents(packages[1], base+"-source")
    print(f"Verified {check_links(portable)} portable and {check_links(source)} source links.")
    check(portable.get("LUMI.exe") == data, "Portable build differs")
    for name, content in portable.items():
        if name != "LUMI.exe":
            check(source.get(name) == content, f"Archive copies differ {name}")
    for name in [".cargo/config.toml","Cargo.toml","Cargo.lock","build.rs","LICENSE","README.md","src/main.rs",
                 "assets/lumi.ico","assets/lumi.manifest","scripts/check.ps1","tests/privacy.rs"]:
        check(name in source, f"Missing source file {name}")
    for name, content in source.items():
        root = PurePosixPath(name).parts[0]
        check(root not in {".git",".qa",".tools","target","dist",".env"}, f"Unexpected {root}")
        check(not name.lower().endswith((".lumi",".exe",".dll",".log",".dmp",".pdb",".pending")),
              f"Unexpected artifact {name}")
        check(content == (ROOT/name).read_bytes(), f"Source mismatch {name}")
    print(f"Verified checksums, {len(portable)} portable and {len(source)} source files.")


if __name__ == "__main__":
    main()

