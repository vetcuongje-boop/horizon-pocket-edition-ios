#!/usr/bin/env python3
"""Starling: two reports of real_packs_read (crates/horizon-shaders/tests/integration/real_packs.rs,
with BACKENDS=1) compared, pack by pack, for .github/workflows/shader-packs.yml.

    shader_packs_compare.py BASE NEW

Fails when a pack NEW read is worse there than in BASE: missing, a panic, a program skipped that
BASE drew, a composite-style program that no longer translates, or more errors or panics from
the shader writers (Vulkan, DirectX 12, OpenGL, Metal).
"""
import re
import sys

HEADER = re.compile(r'^(\S.*?): shaders\.properties \d+ keys')
SUMMARY = re.compile(r'^SUMMARY (.*?) (?:skipped=\d+ \{(.*)\}|PANIC)$')
BACKENDS = re.compile(r'^\s+backends: \d+ modules, (\d+) errors, (\d+) panics')
COMPOSITE = re.compile(r'^\s+composite-style programs: \d+ translate, (\d+) fail')


def read(path):
    packs, current = {}, None
    for line in open(path, encoding='utf-8', errors='replace').read().splitlines():
        if m := HEADER.match(line):
            current = packs.setdefault(m.group(1), {
                'skipped': set(), 'panic': False, 'errors': 0, 'writer_panics': 0, 'failed': 0, 'done': False,
            })
        elif m := SUMMARY.match(line):
            pack = packs.setdefault(m.group(1), {
                'skipped': set(), 'panic': False, 'errors': 0, 'writer_panics': 0, 'failed': 0, 'done': False,
            })
            if m.group(2) is None:
                pack['panic'] = True
            else:
                pack['skipped'] = set(re.findall(r'"([^"]*)"', m.group(2)))
            pack['done'] = True
            current = None
        elif current is not None and (m := BACKENDS.match(line)):
            current['errors'] += int(m.group(1))
            current['writer_panics'] += int(m.group(2))
        elif current is not None and (m := COMPOSITE.match(line)):
            current['failed'] += int(m.group(1))
    return packs


def main():
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    base, new = read(sys.argv[1]), read(sys.argv[2])
    if not base:
        raise SystemExit(f'shader_packs_compare: no pack in {sys.argv[1]}')
    worse = []
    print(f"{'pack':60} {'skipped':>9} {'composite fails':>16} {'writer errors':>14} {'writer panics':>14}")
    for name in sorted(base):
        b, n = base[name], new.get(name)
        if n is None or not n['done']:
            worse.append(f'{name}: not read to its end')
            continue
        row = lambda key: f"{len(b[key]) if key == 'skipped' else b[key]}->{len(n[key]) if key == 'skipped' else n[key]}"
        print(f"{name[:60]:60} {row('skipped'):>9} {row('failed'):>16} {row('errors'):>14} {row('writer_panics'):>14}"
              + ('  PANIC' if n['panic'] else ''))
        if n['panic'] and not b['panic']:
            worse.append(f'{name}: panics')
        lost = sorted(n['skipped'] - b['skipped'])
        if lost:
            worse.append(f'{name}: skipped now: {", ".join(lost)}')
        for key, what in (('failed', 'composite-style programs failing'), ('errors', 'shader writer errors'),
                          ('writer_panics', 'shader writer panics')):
            if n[key] > b[key]:
                worse.append(f'{name}: {what} {b[key]} -> {n[key]}')
    for name in sorted(set(new) - set(base)):
        worse.append(f'{name}: read only in NEW')
    if worse:
        print('\nWORSE:')
        for w in worse:
            print('  ' + w)
        sys.exit(1)
    print(f'\n{len(base)} packs: none worse')


if __name__ == '__main__':
    main()
