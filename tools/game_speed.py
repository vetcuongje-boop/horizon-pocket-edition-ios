#!/usr/bin/env python3
"""Is one build of the game slower than another? The same play, timed, turn and turn about.

A game built another way (with the compiler's incremental state, or the 5-minute way for
older-format mods) must run no slower. This plays each program the same way several times, one
after the other on the same machine, and prints what each took:

  - `load`: seconds from asking for a world (a fixed seed, real terrain) until every chunk in
    view is made and drawn at the given render distance: the world's making and meshing;
  - `fly`: the frame times of a straight flight over new land, and the world's tick time during
    it, as the game's own benchmark gives them (`fly` of the control socket);
  - `still`: the frame times standing still afterwards (`bench`).

With `--server-jar` the world is a vanilla server's instead (the game's own version, from the jar
horizon-prepare used), started once on this machine for the whole run and joined by each play:
`load` is then from asking to join until the chunks the server sent stop coming and are drawn.
Before the first timed play one visit flies the path, so every timed one flies over land the
server already made. The user accepted Mojang's EULA for such local test servers (2026-11-30).

A software GPU draws the picture in both, so the picture's own cost is the same and only the
game's work differs. A shared machine is noisy: the runs alternate, and the medians are compared.

    python3 tools/game_speed.py --resources R --xvfb --offscreen --rounds 4 [--server-jar JAR] name=PROGRAM...
"""
import argparse
import json
import os
import re
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import test_friends as tf  # noqa: E402

SEED = 20261129
DISTANCE = 8
PORT = 25565
# The flight: 240 blocks east, 40 above where the play starts, in 30 seconds (8 blocks a second,
# well under what a server takes from a creative player), looking 15 degrees down.
FLIGHT = (240, 40, 30, 15)


class Game:
    def __init__(self, client, resources, home, prefix, extra):
        home.mkdir(parents=True)
        (home / 'options.txt').write_text('tutorialStep:5\n', encoding='utf-8')
        self.endpoint = home / 'c.sock'
        self.log = (home / 'client.log').open('w+')
        self.process = subprocess.Popen(prefix + [
            str(client), '--resources', str(resources), '--render-distance', str(DISTANCE),
            '--control-socket', str(self.endpoint), '--timeout-seconds', '900',
        ] + extra, cwd=home,
            env={**tf.game_environment({**tf.os.environ}, home), 'HORIZON_HOME': str(home)},
            stdout=self.log, stderr=subprocess.STDOUT)
        tf.wait_for(self.endpoint, 'screen', lambda v: v['screen'] == 'title', 180, 'the title')

    def __call__(self, line, check=True):
        return tf.command(self.endpoint, line, check)

    def wait(self, line, predicate, timeout, what):
        return tf.wait_for(self.endpoint, line, predicate, timeout, what)

    def stop(self):
        try:
            self('quit', check=False)
            self.process.wait(timeout=30)
        except Exception:
            self.process.kill()
        self.log.seek(0)
        return self.log.read()


class Server:
    """A vanilla server on this machine: offline mode, the speed world's seed, creative,
    peaceful, the game's render distance."""

    def __init__(self, jar, java, folder):
        self.folder = folder
        folder.mkdir(parents=True)
        # The user accepted Mojang's EULA for local CI test servers (2026-11-30).
        (folder / 'eula.txt').write_text('# Accepted by the project owner for local CI test servers\neula=true\n')
        (folder / 'server.properties').write_text('\n'.join([
            'online-mode=false', f'server-port={PORT}', 'server-ip=127.0.0.1', f'level-seed={SEED}',
            'gamemode=creative', 'force-gamemode=true', 'allow-flight=true', 'difficulty=peaceful',
            'spawn-monsters=false', 'spawn-protection=0', f'view-distance={DISTANCE}',
            f'simulation-distance={DISTANCE}', 'max-players=4', 'sync-chunk-writes=false',
            # 26.x's servers keep a whitelist unless told not to.
            'white-list=false', 'enforce-whitelist=false', 'motd=Starling speed test', '',
        ]))
        self.log = (folder / 'server.log').open('w+')
        self.process = subprocess.Popen(
            [str(java), '-Xmx2G', '-jar', str(jar), 'nogui'], cwd=folder,
            stdin=subprocess.PIPE, stdout=self.log, stderr=subprocess.STDOUT, text=True)
        self.wait_for(r'Done \(', 600, 'the server started')
        # The same light for every play, as in single player.
        self.say('gamerule advance_time false')
        self.say('time set 6000')

    def text(self):
        self.log.flush()
        return (self.folder / 'server.log').read_text(encoding='utf-8', errors='replace')

    def wait_for(self, pattern, timeout, what):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if re.search(pattern, self.text()):
                return
            if self.process.poll() is not None:
                raise RuntimeError(f'the server stopped before {what}:\n' + self.text()[-3000:])
            time.sleep(0.5)
        raise RuntimeError(f'no {what} in {timeout} s:\n' + self.text()[-3000:])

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


def numbers(reply):
    """The numbers of a benchmark's reply, by name, whatever shape it has."""
    found = {}

    def walk(value, name):
        if isinstance(value, bool):
            return
        if isinstance(value, (int, float)):
            found[name] = float(value)
        elif isinstance(value, dict):
            for key, inner in value.items():
                walk(inner, f'{name}.{key}' if name else key)

    walk(reply, '')
    return found


def settled(game, began, timeout=600):
    """A server's world in view: the time the last chunk came and was drawn (the count unchanged and
    nothing waiting for two seconds since), and the status then."""
    deadline = time.monotonic() + timeout
    last, changed = None, time.monotonic()
    while time.monotonic() < deadline:
        status = game('status')
        state = (status['chunks'], status['pending_chunks'])
        ready = status['player'] is not None and (status.get('server') or {}).get('loaded')
        if state != last or status['pending_chunks'] or not ready:
            last, changed = state, time.monotonic()
        elif time.monotonic() - changed >= 2.0 and status['chunks'] >= DISTANCE * DISTANCE:
            return changed - began, status
        time.sleep(0.1)
    raise RuntimeError(f'the server\'s world was not in view in {timeout} s: {last}')


def fly_and_stand(game, x, y, z, took):
    """The timed flight from (x, y, z) and the still frames after it, into `took`."""
    east, _, seconds, pitch = FLIGHT
    flight = game(f'fly {x} {y} {z} {x + east} {y} {z} {seconds} {pitch}')
    took.update({f'fly.{k}': v for k, v in numbers(flight).items()})
    game.wait('status', lambda v: v['pending_chunks'] == 0, 600, 'the land flown over')
    still = game('bench 10')
    took.update({f'still.{k}': v for k, v in numbers(still).items()})


def play(client, resources, prefix, extra):
    with tempfile.TemporaryDirectory(prefix='gs-', dir='/tmp') as directory:
        game = Game(client, resources, Path(directory) / 'g', prefix, extra)
        try:
            began = time.monotonic()
            game(f'open speed {SEED} creative')
            status = game.wait('status', lambda v: v['player'] is not None and v['pending_chunks'] == 0, 600, 'the world')
            took = {'load': time.monotonic() - began}
            x, y, z = status['player']['position']
            game('command gamerule advance_time false', check=False)
            game('command time set 6000', check=False)
            time.sleep(2.0)
            # Up 40 in one step, as ever: single player's own server lets it.
            fly_and_stand(game, x, y + FLIGHT[1], z, took)
            return took
        finally:
            log = game.stop()
            if 'panicked at' in log:
                print(log[-3000:])


def visit(client, resources, prefix, extra, server, start):
    """One play joined to `server`, from `start` (the spawn the first visit found: None for that
    one, which only flies the path for the server to make it). Returns the times and the start."""
    with tempfile.TemporaryDirectory(prefix='gs-', dir='/tmp') as directory:
        game = Game(client, resources, Path(directory) / 'g', prefix, extra)
        try:
            began = time.monotonic()
            game(f'connect 127.0.0.1:{PORT}')
            load, status = settled(game, began)
            took = {'load': load}
            name = status['server'].get('name') or ''
            if start is None:
                start = [round(c, 1) for c in status['player']['position']]
            x, y, z = start
            # Lifted by the server, which takes no 40-block step from a client: the flight
            # starts where the player is.
            y += FLIGHT[1]
            server.say(f'tp {name} {x} {y} {z}')
            game.wait('status', lambda v: v['player'] is not None and abs(v['player']['position'][1] - y) < 1.0
                      and abs(v['player']['position'][0] - x) < 1.0, 60, 'the lift')
            game.wait('status', lambda v: v['pending_chunks'] == 0, 600, 'the world under the lift')
            time.sleep(2.0)
            fly_and_stand(game, x, y, z, took)
            return took, start
        finally:
            log = game.stop()
            if 'panicked at' in log:
                print(log[-3000:])


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--resources', type=Path, required=True)
    parser.add_argument('--rounds', type=int, default=3)
    parser.add_argument('--offscreen', action='store_true')
    parser.add_argument('--xvfb', action='store_true')
    parser.add_argument('--server-jar', type=Path, help='join a vanilla server from this jar instead')
    parser.add_argument('--java', type=Path, default=Path(os.environ.get('JAVA_HOME', '/usr')) / 'bin' / 'java',
                        help="the server's Java (default: JAVA_HOME's)")
    parser.add_argument('programs', nargs='+', help='name=PROGRAM')
    args = parser.parse_args()
    prefix = ['xvfb-run', '-a'] if args.xvfb else []
    extra = ['--offscreen'] if args.offscreen else []
    programs = [p.split('=', 1) for p in args.programs]
    runs = {name: [] for name, _ in programs}
    server = start = None
    work = tempfile.TemporaryDirectory(prefix='gs-server-', dir='/tmp')
    try:
        if args.server_jar:
            server = Server(args.server_jar.resolve(), args.java, Path(work.name) / 'server')
            # The path made once, untimed, so no play pays for the server making land.
            _, start = visit(Path(programs[0][1]).resolve(), args.resources.resolve(), prefix, extra, server, None)
            print(f'the server is up and the path made, from {start}', flush=True)
        for turn in range(args.rounds):
            # Each round in another order: what warms up, or tires, is not always the same one's.
            order = programs if turn % 2 == 0 else programs[::-1]
            for name, program in order:
                client, resources = Path(program).resolve(), args.resources.resolve()
                if server:
                    took, _ = visit(client, resources, prefix, extra, server, start)
                else:
                    took = play(client, resources, prefix, extra)
                runs[name].append(took)
                print(f'round {turn + 1} {name}: ' + json.dumps({k: round(v, 3) for k, v in took.items()}), flush=True)
    finally:
        if server:
            server.stop()
        work.cleanup()
    names = sorted(set().union(*(run.keys() for all_ in runs.values() for run in all_)))
    first = programs[0][0]
    print(f'\nmedians of {args.rounds} rounds (and each against {first}):')
    for key in names:
        row = []
        base = None
        for name, _ in programs:
            values = [run[key] for run in runs[name] if key in run]
            if not values:
                continue
            median = statistics.median(values)
            spread = (max(values) - min(values))
            base = median if base is None else base
            against = f' ({(median / base - 1) * 100:+.1f}%)' if base and name != first else ''
            row.append(f'{name} {median:.3f} (spread {spread:.3f}){against}')
        print(f'  {key}: ' + '; '.join(row))


if __name__ == '__main__':
    main()
