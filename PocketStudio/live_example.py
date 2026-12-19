"""Generate opt-in Live UI examples. All four hooks use the pilot's margin(i32) ABI."""
import json
from pathlib import Path


def select(threshold, below, otherwise):
    assert all(0 <= n <= 63 for n in (threshold, below, otherwise))
    code = [65, below, 65, otherwise, 32, 0, 65, threshold, 72, 27, 11]
    prefix = bytes.fromhex('0061736d01000000 01060160017f017f 03020100 070a0106') + b'margin\0\0\x0a'
    return [*prefix, len(code)+3, 1, len(code)+1, 0, *code]


if __name__ == '__main__':
    here = Path(__file__).parent
    theme = json.loads((here/'StarlingUI.json').read_text())
    theme.update(json.loads((here/'margin-example.json').read_text()))
    theme.update(button_wasm=select(40, 8, 16), hp_wasm=select(7, 2, 0),
                 fps_wasm=select(30, 1, 0))
    print(json.dumps(theme))
