#!/usr/bin/env python3
"""Replay an extracted preview through the executable and browser API."""

import json
import os
from pathlib import Path
import selectors
import subprocess
import sys
import tarfile
import tempfile
from urllib.request import Request, urlopen

from evidence_common import ROOT, storage

archive = Path(sys.argv[1]).resolve()
storage(ROOT)
dist = ROOT / "dist"
dist.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=dist) as destination:
    with tarfile.open(archive, "r:gz") as bundle:
        bundle.extractall(destination, filter="data")
    roots = list(Path(destination).iterdir())
    if len(roots) != 1:
        raise SystemExit("Expected one package root")
    root = roots[0]
    perft = subprocess.check_output([root / "bin/crownline", "perft", "8"], text=True, timeout=10)
    if perft.strip() != "845931":
        raise SystemExit(f"Unexpected depth-eight perft: {perft.strip()}")
    if not (root / "third-party-notices/index.txt").is_file():
        raise SystemExit("Missing third-party notice index")
    env = dict(os.environ, CROWNLINE_PORT="0", CROWNLINE_HOST="127.0.0.1")
    env.pop("CROWNLINE_ORIGIN", None)
    server = subprocess.Popen([root / "run-board"], cwd=root, env=env, stdout=subprocess.PIPE, text=True)
    try:
        with selectors.DefaultSelector() as ready:
            ready.register(server.stdout, selectors.EVENT_READ)
            if not ready.select(timeout=8):
                raise RuntimeError("packaged board did not start")
            url = server.stdout.readline().strip().removeprefix("Crownline at ")
        with urlopen(url, timeout=5) as page:
            if b"English draughts" not in page.read(64 * 1024):
                raise SystemExit("Packaged board did not serve the expected page")
        request = Request(url + "/api/session", data=b'{"mode":"local"}', headers={"Content-Type": "application/json"})
        with urlopen(request, timeout=5) as response:
            session = json.load(response)
        if session["state"]["side"] != "Black" or len(session["state"]["legal"]) != 7:
            raise SystemExit("Unexpected initial state from the packaged board")
    finally:
        server.terminate()
        try:
            server.wait(timeout=5)
        except subprocess.TimeoutExpired:
            server.kill()
            server.wait()
print("Packaged executable and real browser API replay passed")
