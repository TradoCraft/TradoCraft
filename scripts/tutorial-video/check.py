#!/usr/bin/env python3
"""check.py: is every tutorial video in docs/media whole? Its length is the one the README gives, and it has sound."""
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
ENTRY = re.compile(r"^\*\*Tutorial, part [^\n]*?\*\* \((?:(\d+):(\d\d)|(?:(\d+) min ?)?(?:(\d+) s)?)\)"
                   r"(?:(?!^\*\*Tutorial).)*?\]\((docs/media/[^)]+\.mp4)\)", re.M | re.S)

bad, seen = [], set()
for m in ENTRY.finditer((ROOT / "README.md").read_text(encoding="utf-8")):
    minutes, seconds, path = m[1] or m[3] or 0, m[2] or m[4] or 0, m[5]
    seen.add(path)
    if not (ROOT / path).is_file():
        bad.append(f"{path}: not there")
        continue
    info = json.loads(subprocess.check_output(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration:stream=codec_type", "-of", "json", ROOT / path]))
    told, length = int(minutes) * 60 + int(seconds), float(info["format"]["duration"])
    if abs(told - length) > 1.5:
        bad.append(f"{path}: {length:.0f} s, the README says {told} s")
    if "audio" not in [s["codec_type"] for s in info["streams"]]:
        bad.append(f"{path}: no sound")
for f in sorted((ROOT / "docs/media").glob("tradocraft-tutorial-part-*.mp4")):
    if str(f.relative_to(ROOT)) not in seen:
        bad.append(f"{f.relative_to(ROOT)}: no length in the README")
print("\n".join(bad) or f"{len(seen)} videos are whole")
sys.exit(bool(bad))
