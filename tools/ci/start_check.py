#!/usr/bin/env python3
"""Does the game still start when an app carries every catalog mod?

The app's build compiles whatever `catalog_mods` names into the program (tools/ios_native_sdk.py), and
nothing ran the game with them all before a phone did: ios.yml's `compile-check` only type-checks, and
its Simulator needs a Mac. This plays the same set on Linux: the packages and the generated
`built_mods.rs` of an iOS build, wired into the desktop's program (`wire`), started with every mod
switched off, as an app that was just installed has them (`play`).

    start_check.py mods                       the recipe's catalog mods (ONE-BUILD-RECIPE.txt)
    start_check.py rules FOLDER               what the packages ask of each other
    start_check.py wire                       after `ios_native_sdk.py add`: the desktop's program takes them
    start_check.py play --client C --resources R [--built LIST] [--on ID,ID]
    start_check.py each --client C --resources R --built LIST

What it finds is said as annotations too: a run's logs can't always be read.
"""
import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
import threading
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
RECIPE = ROOT / 'ONE-BUILD-RECIPE.txt'
# Calls Apple's own frameworks: no Linux build has it.
APPLE_ONLY = {'voice_chat', 'voicechat_client'}
MOST = 3600


def say(title, text, level='notice'):
    """One annotation, in as many pieces as GitHub's limit asks for."""
    print(f'--- {title}\n{text}', flush=True)
    pieces = [text[i:i + MOST] for i in range(0, len(text), MOST)][:4] or ['']
    for n, piece in enumerate(pieces, 1):
        piece = piece.replace('%', '%25').replace('\r', '').replace('\n', '%0A')
        part = f' {n}/{len(pieces)}' if len(pieces) > 1 else ''
        print(f'::{level} title={title}{part}::{piece}', flush=True)


def recipe_mods():
    found = re.search(r'catalog_mods="([^"]+)"', RECIPE.read_text(encoding='utf-8'))
    if not found:
        sys.exit(f'start_check: {RECIPE.name} names no catalog_mods')
    return [m for m in found[1].split(',') if m.partition('@')[0] not in APPLE_ONLY]


def rules(folder):
    manifests = {}
    for path in sorted(folder.glob('*/horizon-mod.toml')):
        data = tomllib.loads(path.read_text(encoding='utf-8'))
        manifests[data['id']] = data
    lines = []
    for mod, data in manifests.items():
        for table in ('dependencies', 'incompatible', 'discouraged'):
            for target, rule in (data.get(table) or {}).items():
                rule = rule if isinstance(rule, dict) else {'version': rule}
                have = manifests.get(target, {}).get('version')
                if table != 'dependencies' and have is None:
                    continue
                if table == 'dependencies' and have is None and rule.get('optional'):
                    continue
                lines.append(f"{table[:5]} {mod} -> {target} {rule.get('version')} "
                             f"{'opt ' if rule.get('optional') else ''}has {have} order={rule.get('order')}")
    say(f'rules among {len(manifests)} mods', '\n'.join(lines) or 'none')


def wire():
    ios = ROOT / 'crates/horizon-ios-game'
    game = ROOT / 'crates/horizon-game'
    lines = re.findall(r'^hmod-.+$', (ios / 'Cargo.toml').read_text(encoding='utf-8'), re.M)
    if not lines:
        sys.exit('start_check: run tools/ios_native_sdk.py add first')
    manifest = game / 'Cargo.toml'
    text = manifest.read_text(encoding='utf-8')
    head = '[dependencies]\n'
    api = 'mod_platform = { package = "horizon-mod-api", path = "../horizon-mod-api" }\n'
    manifest.write_text(text.replace(head, head + api + '\n'.join(lines) + '\n', 1), encoding='utf-8')
    (game / 'src/built_mods.rs').write_text((ios / 'src/built_mods.rs').read_text(encoding='utf-8'), encoding='utf-8')
    lib = game / 'src/lib.rs'
    text = lib.read_text(encoding='utf-8')
    old = '    horizon_mod_host::main_with(Vec::new(), &[], &[], startup);\n'
    if text.count(old) != 1:
        sys.exit("start_check: horizon-game's main is not the one this knows")
    text = text.replace(old, '    let (entries, slots, native) = built_mods::built();\n'
                             '    horizon_mod_host::main_with(entries, &slots, native.built(), startup);\n')
    text = text.replace('built_mods::built();\n', 'built_mods::built();\n'
                        '    let (entries, native) = horizon_mod_host::switched_on(\n'
                        '        entries, native, &std::env::current_dir().unwrap_or_default());\n')
    text = text.replace('#![forbid(unsafe_code)]\n', '#![forbid(unsafe_code)]\nmod built_mods;\n', 1)
    lib.write_text(text, encoding='utf-8')
    print(f'{len(lines)} mods wired into horizon-game')


class Memory(threading.Thread):
    """The client's resident memory, twice a second."""

    def __init__(self, client):
        super().__init__(daemon=True)
        self.client, self.now, self.peak, self.done = client.resolve(), 0, 0, False

    def run(self):
        while not self.done:
            for process in Path('/proc').glob('[0-9]*'):
                try:
                    if (process / 'exe').resolve() != self.client:
                        continue
                    status = (process / 'status').read_text()
                    self.now = int(re.search(r'VmRSS:\s+(\d+)', status)[1]) >> 10
                    self.peak = max(self.peak, self.now)
                except (OSError, TypeError):
                    continue
            time.sleep(0.5)


def start(client, resources, built, on, stay=15):
    """One start with `on` switched on and the rest of `built` off, up to a world: a report and the log."""
    import test_friends as tf
    import world_upgrade as wu
    report, log = {'on': sorted(on)}, ''
    memory = Memory(client) if stay else None
    if memory:
        memory.start()
    with tempfile.TemporaryDirectory(prefix='sc-', dir='/tmp') as directory:
        home = Path(directory) / 'g'
        home.mkdir()
        (home / 'options.txt').write_text('tutorialStep:5\n', encoding='utf-8')
        (home / 'horizon-mods.txt').write_text(
            ''.join(f"mod.{m}:{'true' if m in on else 'false'}\n" for m in built), encoding='utf-8')
        endpoint = home / 'c.sock'
        out = (home / 'client.log').open('w+')
        started = time.monotonic()
        # One virtual screen for a run of many (`xvfb-run start_check.py each`), else one of its own.
        screen = [] if os.environ.get('DISPLAY') else ['xvfb-run', '-a']
        process = subprocess.Popen(
            screen + [str(client.resolve()), '--resources', str(resources.resolve()),
                      '--render-distance', '4', '--test-terrain', '--control-socket', str(endpoint),
                      '--timeout-seconds', '1500', '--offscreen'], cwd=home,
            env={**tf.game_environment({**os.environ}, home), 'HORIZON_HOME': str(home)},
            stdout=out, stderr=subprocess.STDOUT)

        def until(line, predicate, seconds, what):
            deadline = time.monotonic() + seconds
            last = None
            while time.monotonic() < deadline:
                if process.poll() is not None:
                    raise AssertionError(f'the game ended (code {process.returncode}) before {what}')
                try:
                    last = tf.command(endpoint, line, check=False)
                    if predicate(last):
                        return
                except (OSError, ValueError, KeyError, TypeError):
                    pass
                time.sleep(0.3)
            raise AssertionError(f'no {what} in {seconds} s: {str(last)[:300]}')

        try:
            until('screen', lambda v: v['screen'] == 'title', 600, 'title')
            report['title_seconds'] = round(time.monotonic() - started, 1)
            if memory:
                report['title_mb'] = memory.now
            tf.command(endpoint, f'open {wu.WORLD} 0 creative')
            opened = time.monotonic()
            until('status', lambda v: v['player'] is not None and v['pending_chunks'] == 0, 300, 'world')
            report['world_seconds'] = round(time.monotonic() - opened, 1)
            time.sleep(stay or 2)
            until('status', lambda v: v['player'] is not None, 30, 'player after a while')
            if memory:
                report['world_mb'] = memory.now
            report['passed'] = True
        except Exception as error:
            report['passed'] = False
            report['error'] = f'{type(error).__name__}: {error}'
        finally:
            if memory:
                report['peak_mb'] = memory.peak
                memory.done = True
            if process.poll() is None:
                try:
                    tf.command(endpoint, 'quit', check=False)
                    process.wait(timeout=30)
                except Exception:
                    process.kill()
            out.seek(0)
            log = out.read()
    return report, log


def built_ids(path):
    return [m['id'] for m in json.loads(path.read_text())['mods']] if path else []


def play(args):
    report, log = start(args.client, args.resources, built_ids(args.built), set(filter(None, args.on.split(','))))
    if args.log:
        args.log.write_text(log, encoding='utf-8')
    lines = log.splitlines()
    marks = [l[:300] for l in lines if re.search(r'panicked|ERROR|refused|left out|are on|isolating|validated subset', l)]
    say(f'start: {args.name}', json.dumps(report, indent=1), 'notice' if report['passed'] else 'error')
    say(f'log marks: {args.name}', '\n'.join(marks[:60])[:MOST * 2])
    if not report['passed']:
        say(f'log tail: {args.name}', '\n'.join(l[:400] for l in lines[-45:])[-MOST * 2:], 'error')
        sys.exit(1)


def each(args):
    """Every mod on by itself: which of them a player can install and still start."""
    from concurrent.futures import ThreadPoolExecutor
    built = built_ids(args.built)
    failed = []

    def one(mod):
        report, log = start(args.client, args.resources, built, {mod}, stay=0)
        if args.log:
            args.log.mkdir(parents=True, exist_ok=True)
            (args.log / f'{mod}.txt').write_text(log, encoding='utf-8')
        # What the log says went wrong, the last of it: the crash report's own path says nothing.
        told = [l for l in log.splitlines() if l.strip() and 'crash report' not in l]
        why = next((l for l in told if 'panicked at' in l), told[-1] if told else '')
        return mod, report, why

    with ThreadPoolExecutor(args.at_once) as pool:
        for mod, report, why in pool.map(one, built):
            print(mod, 'ok' if report['passed'] else report['error'], flush=True)
            if not report['passed']:
                failed.append(f"{mod}: {report['error'][:120]} | {why[:260]}")
    say(f'each mod alone: {len(built) - len(failed)} of {len(built)} start and open a world',
        '\n'.join(failed) or 'all of them', 'warning' if failed else 'notice')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ways = parser.add_subparsers(dest='way', required=True)
    ways.add_parser('mods')
    ways.add_parser('rules').add_argument('folder', type=Path)
    ways.add_parser('wire')
    p = ways.add_parser('play')
    p.add_argument('--client', type=Path, required=True)
    p.add_argument('--resources', type=Path, required=True)
    p.add_argument('--name', default='the app as installed')
    p.add_argument('--built', type=Path, help="the build's list of catalog mods (ios_native_sdk.py add's output)")
    p.add_argument('--on', default='', help='ids switched on, by commas; every other built mod is off')
    p.add_argument('--log', type=Path)
    p = ways.add_parser('each')
    p.add_argument('--client', type=Path, required=True)
    p.add_argument('--resources', type=Path, required=True)
    p.add_argument('--built', type=Path, required=True)
    p.add_argument('--at-once', type=int, default=3)
    p.add_argument('--log', type=Path)
    args = parser.parse_args()
    if args.way == 'mods':
        print(' '.join(recipe_mods()))
    elif args.way == 'rules':
        rules(args.folder)
    elif args.way == 'wire':
        wire()
    elif args.way == 'each':
        each(args)
    else:
        play(args)


if __name__ == '__main__':
    main()
