#!/usr/bin/env python3
"""Starling: the game built with ViaHorizon joins real vanilla servers of older versions.

    viahorizon_servers.py --client CLIENT --resources RESOURCES --work DIR VERSION...

For each VERSION (a Mojang release id: 1.8.9, 1.20.4, ...) its server jar is fetched from
Mojang's version list (checked against the SHA-1 Mojang gives) and run on this machine only:
offline mode, a flat world, no spawn protection, port 25565 on 127.0.0.1. The user accepted
Mojang's EULA for these test servers (2026-11-30), so eula.txt says so. The Java each needs is
JAVA_HOME_<n>_X64 (actions/setup-java), n from the version's own `javaVersion`.

The game (with ViaHorizon built in, which finds the server's version itself) joins each, and:
  1. is in the world: joined, the level loaded, at least 9 chunks, a position;
  2. its chat reaches the server (the server's log has the line);
  3. a block the server sets shows in the game (`setblock`, then the game's `getblock`);
  4. walks, and is still in the world afterwards;
  5. stays 20 s without being disconnected;
  6. leaves, and the game's log has no decode error for the time it was there.
Prints one line a version (`1.20.4: joins, chat, block, walk, stays, leaves`), and fails when any
version fails a check.
"""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import test_friends as tf  # noqa: E402
import world_upgrade as wu  # noqa: E402

MANIFEST = 'https://piston-meta.mojang.com/mc/game/version_manifest_v2.json'
AGENT = 'horizon-pe-ci/1.0 (server compatibility test)'
PORT = 25565


def fetch(url):
    request = urllib.request.Request(url, headers={'User-Agent': AGENT})
    with urllib.request.urlopen(request, timeout=120) as response:
        return response.read()


def server_jar(version, into):
    """The version's server jar (SHA-1 checked) and the Java major it asks for."""
    listing = json.loads(fetch(MANIFEST))
    entry = next((v for v in listing['versions'] if v['id'] == version), None)
    if entry is None:
        raise SystemExit(f'viahorizon_servers: Mojang lists no version {version}')
    meta = json.loads(fetch(entry['url']))
    server = meta['downloads']['server']
    data = fetch(server['url'])
    if hashlib.sha1(data).hexdigest() != server['sha1']:
        raise SystemExit(f'viahorizon_servers: {version}: the server jar is not the one Mojang lists')
    jar = into / 'server.jar'
    jar.write_bytes(data)
    return jar, int(meta.get('javaVersion', {}).get('majorVersion', 8))


def java_home(major):
    """The Java the version asks for, else the nearest newer one installed (actions/setup-java's
    JAVA_HOME_<n>_X64)."""
    found = {}
    for key, value in os.environ.items():
        m = re.fullmatch(r'JAVA_HOME_(\d+)_X64', key, re.I)
        if m and Path(value, 'bin', 'java').exists():
            found[int(m.group(1))] = value
    newer = sorted(n for n in found if n >= major)
    return found[newer[0]] if newer else None


def flat(version):
    """The flat world's level-type, as the version writes it."""
    parts = [int(p) for p in re.findall(r'\d+', version)[:2]]
    old = parts[0] == 1 and parts[1] < 19
    return 'FLAT' if old else 'minecraft:flat'


class Server:
    def __init__(self, version, folder):
        self.version, self.folder = version, folder
        folder.mkdir(parents=True, exist_ok=True)
        jar, java = server_jar(version, folder)
        home = java_home(java)
        if not home:
            raise SystemExit(f'viahorizon_servers: {version} needs Java {java}: none installed (JAVA_HOME_<n>_X64)')
        # The user accepted Mojang's EULA for these local test servers (2026-11-30).
        (folder / 'eula.txt').write_text('# Accepted by the project owner for local CI test servers\neula=true\n')
        (folder / 'server.properties').write_text('\n'.join([
            'online-mode=false', f'server-port={PORT}', 'server-ip=127.0.0.1', f'level-type={flat(version)}',
            'spawn-protection=0', 'gamemode=creative', 'difficulty=peaceful', 'spawn-monsters=false',
            'spawn-npcs=false', 'spawn-animals=false', 'view-distance=4', 'max-players=4',
            'enable-command-block=false', 'motd=Starling test', 'generate-structures=false',
            # 26.x's servers keep a whitelist unless told not to: the test's player is no one's.
            'white-list=false', 'enforce-whitelist=false', '',
        ]))
        self.log = (folder / 'server.log').open('w+')
        self.process = subprocess.Popen(
            [str(Path(home) / 'bin' / 'java'), '-Xmx1G', '-jar', str(jar), 'nogui'], cwd=folder,
            stdin=subprocess.PIPE, stdout=self.log, stderr=subprocess.STDOUT, text=True)
        self.wait_for(r'Done \(', 300, 'the server started')

    def text(self):
        self.log.flush()
        return (self.folder / 'server.log').read_text(encoding='utf-8', errors='replace')

    def wait_for(self, pattern, timeout, what):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if re.search(pattern, self.text()):
                return True
            if self.process.poll() is not None:
                raise RuntimeError(f'{self.version}: the server stopped before {what}:\n' + self.text()[-3000:])
            time.sleep(0.5)
        raise RuntimeError(f'{self.version}: no {what} in {timeout} s:\n' + self.text()[-3000:])

    def say(self, command):
        self.process.stdin.write(command + '\n')
        self.process.stdin.flush()

    def stop(self):
        if self.process.poll() is None:
            try:
                self.say('stop')
                self.process.wait(timeout=60)
            except Exception:
                self.process.kill()


def check_version(version, side, work):
    done, failed = [], []
    server = Server(version, work / f'server-{version}')
    home = work / f'game-{version}'
    home.mkdir(parents=True)
    (home / 'options.txt').write_text('tutorialStep:5\n', encoding='utf-8')
    game = wu.Game(side, home)
    start = len(Path(game.log.name).read_text(errors='replace'))

    def note(name, ok, detail=''):
        (done if ok else failed).append(name if ok else f'{name} ({detail})'[:300])

    try:
        game(f'connect 127.0.0.1:{PORT}')
        status = game.wait('status', lambda v: (v.get('server') or {}).get('loaded') and v['player'] is not None
                           and (v.get('server') or {}).get('chunks', 0) >= 9, 180, f'{version}: in the world')
        note('joins', True)
        name = status['server'].get('name') or ''
        # 2. Chat, as typed.
        line = f'hello from horizon {version}'
        game(f'chat {line}')
        try:
            server.wait_for(re.escape(line), 30, 'the chat line')
            note('chat', True)
        except RuntimeError as e:
            note('chat', False, str(e).splitlines()[0])
        # 3. A block the server sets, two above the player.
        x, y, z = (int(c // 1) for c in game('status')['player']['position'])
        server.say(f'setblock {x} {y + 2} {z} gold_block')
        try:
            game.wait(f'getblock {x} {y + 2} {z}', lambda v: str(v.get('block', '')).endswith('gold_block'), 30,
                      'the server\'s block')
            note('block', True)
        except Exception as e:  # the game's own message says what it saw
            note('block', False, str(e)[:200])
        # 4. Walking: the position moves and the game is still in the world.
        before = game('status')['player']['position']
        game('look 0 0')
        game('key w down')
        time.sleep(2.0)
        game('key w up')
        time.sleep(1.0)
        after = game('status')
        moved = after['player'] is not None and abs(after['player']['position'][2] - before[2]) + abs(
            after['player']['position'][0] - before[0]) > 0.5
        note('walk', moved and (after.get('server') or {}).get('joined'), f'from {before} to {after.get("player")}')
        # 5. Twenty seconds in the world.
        time.sleep(20)
        still = game('status')
        note('stays', bool((still.get('server') or {}).get('joined')) and still['player'] is not None,
             f'status {still.get("server")}')
        # 6. Leaves; no decode error while there.
        wu.close_world(game)
        log = Path(game.log.name).read_text(errors='replace')[start:]
        bad = [l for l in log.splitlines() if re.search(r'(?i)decode error|failed to decode|failed to read packet|unknown packet|bad packet', l)]
        note('leaves', not bad, '; '.join(bad[:3]))
        if name and not re.search(re.escape(name) + r'.*(left the game|lost connection)', server.text()):
            note('server saw it leave', False, 'no leave line')
    except Exception as error:
        note('the visit', False, f'{type(error).__name__}: {error}')
    finally:
        log = game.stop()
        server.stop()
    if failed:
        print(f'--- {version}: game log tail ---\n' + '\n'.join(log.splitlines()[-40:]))
        print(f'--- {version}: server log tail ---\n' + '\n'.join(server.text().splitlines()[-25:]))
    return done, failed


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--client', type=Path, required=True)
    parser.add_argument('--resources', type=Path, required=True)
    parser.add_argument('--work', type=Path)
    parser.add_argument('versions', nargs='+')
    args = parser.parse_args()
    tf.Game.prefix = ['xvfb-run', '-a']
    tf.Game.extra = ['--offscreen']
    side = (args.client.resolve(), args.resources.resolve())
    work = args.work or Path(tempfile.mkdtemp(prefix='vhs-', dir='/tmp'))
    work.mkdir(parents=True, exist_ok=True)
    results = {}
    for version in args.versions:
        done, failed = check_version(version, side, work)
        results[version] = (done, failed)
        print(f"{version}: {', '.join(done) or 'nothing'}" + (f"; FAILED: {'; '.join(failed)}" if failed else ''),
              flush=True)
    bad = [v for v, (_, f) in results.items() if f]
    print(f'{len(results) - len(bad)} of {len(results)} versions passed every check' + (f'; failed: {bad}' if bad else ''))
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
