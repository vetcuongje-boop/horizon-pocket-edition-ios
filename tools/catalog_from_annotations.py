#!/usr/bin/env python3
"""Horizon PE: put a catalog list back together from a run's annotations.

    catalog_from_annotations.py NAME CHECK_RUN_ID > packaging/ios/NAME.json

NAME is `catalog-buildable` or `catalog-content`; CHECK_RUN_ID the job of catalog-mods-check or
catalog-content-check whose "The list as annotations" step wrote it. Reads the annotations with
`gh api` (the run's artifacts need a download this does without).
"""
import json
import re
import subprocess
import sys


def main():
    name, job = sys.argv[1], sys.argv[2]
    raw = subprocess.run(
        ["gh", "api", "--paginate",
         f"repos/{{owner}}/{{repo}}/check-runs/{job}/annotations?per_page=100"],
        check=True, capture_output=True, text=True,
    ).stdout
    notes = []
    for page in re.findall(r"\[.*?\](?=\[|\s*$)", raw, re.S) or [raw]:
        notes += json.loads(page)
    parts = {}
    for note in notes:
        found = re.fullmatch(rf"{re.escape(name)} (\d+)/(\d+)", note.get("title") or "")
        if found:
            parts[int(found.group(1))] = (int(found.group(2)), note["message"])
    if not parts:
        sys.exit(f"no {name} annotations on check run {job}")
    total = next(iter(parts.values()))[0]
    if sorted(parts) != list(range(1, total + 1)):
        sys.exit(f"{name}: pieces {sorted(parts)} of {total}")
    data = json.loads("".join(parts[n][1] for n in range(1, total + 1)))
    print(json.dumps(data, indent=1))


if __name__ == "__main__":
    main()
