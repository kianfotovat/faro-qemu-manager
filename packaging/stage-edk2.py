import bz2
import hashlib
import json
import sys
from pathlib import Path
from urllib.request import urlopen


def main(share):
    pin = json.loads(Path(__file__).with_name("winq-backend.json").read_text(encoding="utf-8"))
    base = f"https://raw.githubusercontent.com/{pin['qemuRepository']}/{pin['qemuBase']}/pc-bios"
    for name, expected in pin["edk2Files"].items():
        with urlopen(f"{base}/{name}", timeout=30) as response:
            data = response.read()
        if hashlib.sha256(data).hexdigest() != expected.lower():
            raise ValueError(f"EDK2 input checksum mismatch: {name}")
        if name.endswith(".bz2"):
            data = bz2.decompress(data)
        (share / name.removesuffix(".bz2")).write_bytes(data)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
