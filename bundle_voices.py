"""Bundle local VVPK inputs into a fresh Windows build. No audio is stored in git."""
import argparse
import hashlib
import shutil
import struct
from pathlib import Path

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def build(dll, mandy, fx, vicki, output):
    inputs = [dll, mandy, fx, vicki]
    if output.resolve() in [p.resolve() for p in inputs]:
        raise ValueError("output must not replace any input")
    temp = output.with_suffix(".building")
    with temp.open("xb") as out:
        for i, path in enumerate(inputs):
            if i == 1:
                m = out.tell()
            elif i == 2:
                f = out.tell()
            elif i == 3:
                out.write(struct.pack("<QQ8s", m, f, b"BMVOICE1"))
                v = out.tell()
            with path.open("rb") as src:
                if not src.read(4).startswith(b"VVPK" if i else b"MZ"):
                    raise ValueError(path)
                src.seek(0)
                shutil.copyfileobj(src, out, 1024*1024)
        out.write(struct.pack("<Q8s",v,b"VVPKTAIL"))
    with temp.open("rb") as out:
        for path, start in zip(inputs,[0,m,f,v]):
            out.seek(start)
            with path.open("rb") as src:
                for block in iter(lambda:src.read(1024*1024),b""):
                    if out.read(len(block)) != block:
                        raise ValueError("readback failed: "+str(path))
    temp.replace(output)
    checksum = digest(output)
    Path(str(output)+".sha256").write_text(checksum, encoding="ascii")
    print(output,output.stat().st_size,checksum)

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for field in ("dll","mandy","fx","vicki","output"):
        parser.add_argument(field,type=Path)
    build(**vars(parser.parse_args()))
