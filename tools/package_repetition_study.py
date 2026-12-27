"""Deterministic source-only archive for Crownline's fictional graph study."""

import argparse
import gzip
import io
from pathlib import Path
import tarfile


FILES = (
    "docs/ABSTRACT_REPETITION_STUDY.md",
    "src/abstract_repetition_study.rs",
    "study/crownline_repetition.rs",
)


def package(destination: Path) -> None:
    root = Path(__file__).resolve().parents[1]
    with destination.open("wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as compressed:
            with tarfile.open(fileobj=compressed, mode="w", format=tarfile.USTAR_FORMAT) as archive:
                for name in FILES:
                    data = (root / name).read_bytes()
                    entry = tarfile.TarInfo(name)
                    entry.size = len(data)
                    entry.mode = 0o644
                    entry.mtime = 0
                    archive.addfile(entry, io.BytesIO(data))


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("destination", type=Path)
    package(parser.parse_args().destination)


if __name__ == "__main__":
    main()
