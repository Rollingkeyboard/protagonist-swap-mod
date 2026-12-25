"""Combine two local Vicki VVPK files losslessly, preserving separate archive indexes."""
from pathlib import Path
import argparse
import hashlib
import shutil
import struct

def merge(story, fx, dest):
    tmp = dest.with_suffix(".building")
    if dest.exists():
        raise FileExistsError(dest)
    with tmp.open("xb") as out:
        for path in (story, fx):
            with path.open("rb") as src:
                if src.read(4) != b"VVPK":
                    raise ValueError(path)
                src.seek(-8, 2)
                if src.read() == b"BMVFX001":
                    raise ValueError("Already combined")
                src.seek(0)
                shutil.copyfileobj(src, out, 1 << 20)
        footer = struct.pack("<Q8s", story.stat().st_size, b"BMVFX001")
        out.write(footer)
    with tmp.open("rb") as out:
        for path in (story, fx):
            with path.open("rb") as src:
                for block in iter(lambda: src.read(1 << 20), b""):
                    if block != out.read(len(block)):
                        raise ValueError("Mismatch during readback")
        if out.read() != footer:
            raise ValueError("Invalid footer")
    tmp.rename(dest)
    with dest.open("rb") as f:
        print(hashlib.file_digest(f, "sha256").hexdigest())

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    for name in ("story", "fx", "dest"):
        p.add_argument(name, type=Path)
    merge(**vars(p.parse_args()))
