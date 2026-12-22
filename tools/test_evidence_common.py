#!/usr/bin/env python3
"""Regression checks for the atomic JSON writer shared by campaign tools."""

import json
from pathlib import Path
import tempfile

from evidence_common import ROOT, save, load, lines

(ROOT / "target").mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=ROOT / "target") as directory:
    path = Path(directory) / "report.json"

    # A value that cannot be encoded must not leave a temp file that blocks
    # every later save to the same path.
    try:
        save(path, {"loss": float("nan")})
    except ValueError:
        pass
    else:
        raise SystemExit("nonfinite JSON was accepted")
    save(path, {"loss": 1})
    assert json.loads(path.read_text()) == {"loss": 1}

    # A temp file left by a crashed writer must not block saves either.
    path.with_suffix(path.suffix + ".tmp").write_text("partial")
    save(path, {"loss": 2})
    assert json.loads(path.read_text()) == {"loss": 2}
    assert path.stat().st_mode & 0o777 == 0o644, oct(path.stat().st_mode)
    leftovers = sorted(p.name for p in Path(directory).iterdir() if p.name != "report.json.tmp")
    assert leftovers == ["report.json"], leftovers
    # A receipt has one interpretation, regardless of the JSON decoder.
    for bad in ('{"wins":1,"wins":2}', '{"stats":{"wins":1,"wins":2}}',
                '{"score":NaN}', '{"score":1e999}'):
        path.write_text(bad + "\n")
        for read in (load, lambda p: list(lines(p))):
            try:
                read(path)
            except ValueError:
                pass
            else:
                raise SystemExit(f"ambiguous or non-finite evidence accepted: {bad}")
    path.write_text('{"stats":{"wins":1},"score":-1.5e2}\n')
    expected = {"stats": {"wins": 1}, "score": -150.0}
    if load(path) != expected or list(lines(path)) != [expected]:
        raise SystemExit("valid evidence rejected")
print("evidence writer checks passed")
