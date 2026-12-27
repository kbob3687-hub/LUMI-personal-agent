"""Build or check a separate, optional cargo-vendor bundle. Python 3.11+."""
from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import tempfile
import tomllib
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
PREFIX = f"LUMI-{VERSION}-source/"
DEST = ROOT / "dist" / f"LUMI-{VERSION}-dependencies.zip"
CONFIG = b"""[source.crates-io]
replace-with = "lumi-offline"

[source.lumi-offline]
directory = "vendor"
"""


def check(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def locked() -> dict[str, str]:
    contents = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    packages = {}
    for package in contents["package"]:
        if "source" in package:
            check(package["source"] == "registry+https://github.com/rust-lang/crates.io-index",
                  "Only crates.io registry packages are handled")
            name = f"{package['name']}-{package['version']}"
            packages[name] = package["checksum"]
    return packages


def verify(archive: Path) -> None:
    packages = locked()
    with zipfile.ZipFile(archive) as z:
        names = z.namelist()
        check(len(names) == len(set(names)), "Duplicate dependencies")
        check(len(names) == len({n.casefold() for n in names}), "Case-insensitive collision")
        for name in names:
            p = PurePosixPath(name)
            check(name.startswith(PREFIX) and str(p) == name and ".." not in p.parts
                  and "\\" not in name and ":" not in name, f"Invalid vendor path {name}")
        config = PREFIX + ".cargo/offline.toml"
        check(z.read(config) == CONFIG, "Unexpected Cargo configuration")
        allowed = {config}
        for package, digest in packages.items():
            directory = PREFIX + "vendor/" + package + "/"
            checksum = directory + ".cargo-checksum.json"
            info = json.loads(z.read(checksum))
            check(info["package"] == digest, f"Different locked checksum for {package}")
            allowed.add(checksum)
            check("Cargo.toml" in info["files"], f"Missing manifest in {package}")
            for relative, expected in info["files"].items():
                item = directory + relative
                check(hashlib.sha256(z.read(item)).hexdigest() == expected,
                      f"Vendor file checksum mismatch {item}")
                allowed.add(item)
        other = set(names).symmetric_difference(allowed)
        check(not other, f"Unexpected dependency contents {sorted(other)[:4]}")
    print(f"Verified {len(packages)} locked dependencies and {len(names)} files.")


def add(z: zipfile.ZipFile, name: str, data: bytes) -> None:
    info = zipfile.ZipInfo(PREFIX + name, (2000, 1, 1, 0, 0, 0))
    info.create_system = 3
    info.external_attr = 0o100644 << 16
    z.writestr(info, data, compress_type=zipfile.ZIP_DEFLATED, compresslevel=6)


def build() -> None:
    scratch = ROOT / ".qa"
    scratch.mkdir(exist_ok=True)
    check(scratch.resolve().parent == ROOT and scratch.resolve().name == ".qa",
          "Use a local project scratch directory")
    DEST.parent.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch, prefix="cargo-vendor-") as tmp:
        staging = Path(tmp).resolve()
        check(staging.parent == scratch.resolve(), "Unexpected temporary directory")
        vendor = staging / "vendor"
        # Cargo checks the locked registry tarballs. Only a new, private
        # temporary directory is used as the vendor destination.
        subprocess.run(["cargo", "vendor", "--locked", "--versioned-dirs", "--no-delete",
                        "--quiet", str(vendor)], cwd=ROOT, stdout=subprocess.DEVNULL, check=True)
        output = staging / "dependencies.zip"
        with zipfile.ZipFile(output, "w") as z:
            add(z, ".cargo/offline.toml", CONFIG)
            for source in sorted(vendor.rglob("*")):
                check(not source.is_symlink() and source.resolve().is_relative_to(vendor),
                      "Indirect dependency file")
                if source.is_file():
                    add(z, source.relative_to(staging).as_posix(), source.read_bytes())
        verify(output)
        output.replace(DEST)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="Verify the existing bundle only")
    if parser.parse_args().verify:
        verify(DEST)
    else:
        build()

