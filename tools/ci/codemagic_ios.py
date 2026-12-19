"""Manual Mac build: reuse the audited GitHub steps, not the Linux mixins binary."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

import yaml

jobs = yaml.safe_load(Path('.github/workflows/ios.yml').read_text())['jobs']


def step(job, name):
    entry, = [s for s in jobs[job]['steps'] if s.get('name', '').startswith(name)]
    script = entry['run'].replace('${{ inputs.source_sha || github.sha }}', '$CM_COMMIT')
    if '${{' in script:
        raise ValueError(f'Unmapped GitHub expression: {name}')
    return script


mods = jobs['stage']['steps']
fetch, = [s for s in mods if s.get('name') == 'Fetch and check the native mods']
defaults = re.fullmatch(r"\$\{\{ inputs.mods \|\| '([a-z0-9_ ]+)' \}\}", fetch['env']['MODS'])
if not defaults:
    sys.exit('Check the default mod list in ios.yml')
steps = {
    'Rust': step('ipa', 'Install Rust and its iOS'),
    'Fetch': step('stage', 'Fetch and check'),
    'Stage': 'bash packaging/ios/native_stage.sh . "$RUNNER_TEMP/native/bundles" 2>&1 | tee native-stage.log',
    'Compile': step('ipa', 'Build the game'),
    'Prepare': step('ipa', 'Prepare the game files'),
    'Package': step('ipa', 'Bundle it'),
    'Verify assets': step('ipa', 'Check the distributable'),
    'TrollStore': step('ipa', 'Prepare a separate memory-entitled IPA'),
}
for script in steps.values():
    subprocess.run(['bash', '-n'], input=script, text=True, check=True)
if sys.argv[1:] == ['--check']:
    sys.exit(0)
with tempfile.TemporaryDirectory() as temp:
    env = dict(os.environ, RUNNER_TEMP=temp, GITHUB_RUN_NUMBER=os.environ['BUILD_NUMBER'],
               HORIZON_IOS_BRANCH=os.environ['CM_BRANCH'], MODS=defaults[1], OLDER_MODS='')
    for label, script in steps.items():
        print(label, flush=True)
        subprocess.run(['bash', '-eo', 'pipefail', '-c', script], env=env, check=True)
