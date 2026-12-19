"""Build data-only test inputs for the iOS mod importer; no compiler or network."""
import io
import json
from pathlib import Path
import tomllib
import zipfile

TEMPLATE = Path(__file__).resolve().parents[1] / 'crates/cargo-horizon-mod/template/content'
FILES = {
    'horizon-mod.toml': 'horizon-mod.toml',
    'block.json': 'data/{id}/horizon/block/glowing_amethyst.json',
    'blockstate.json': 'assets/{id}/blockstates/glowing_amethyst.json',
    'model.json': 'assets/{id}/models/block/glowing_amethyst.json',
    'item.json': 'assets/{id}/items/glowing_amethyst.json',
    'lang.json': 'assets/{id}/lang/en_us.json',
    'loot.json': 'data/{id}/loot_table/blocks/glowing_amethyst.json',
    'recipe.json': 'data/{id}/recipe/glowing_amethyst.json',
    'pickaxe.json': 'data/minecraft/tags/block/mineable/pickaxe.json',
}


def archive(entries):
    output = io.BytesIO()
    with zipfile.ZipFile(output, 'w') as z:
        for name, data in entries.items():
            z.writestr(zipfile.ZipInfo(name), data, zipfile.ZIP_DEFLATED)
    with zipfile.ZipFile(output) as z:
        assert z.testzip() is None
    return output.getvalue()


def main():
    entries = {}
    for source, dest in FILES.items():
        text = (TEMPLATE / source).read_text(encoding='utf8').replace('{id}', 'star_gems').replace('{name}', 'Star Gems')
        if source.endswith('.json'):
            json.loads(text)
        else:
            assert tomllib.loads(text)['id'] == 'star_gems'
        entries[dest.format(id='star_gems')] = text
    entries['assets/star_gems/lang/vi_vn.json'] = json.dumps({'block.star_gems.glowing_amethyst': 'Thạch anh tím phát sáng'})
    flat = archive(entries)
    Path('Star-Gems-samples.zip').write_bytes(archive({
        'Star-Gems.hmod': flat,
        'Star-Gems.hnmod': archive({'ios/content.hmod': flat}),
        'Star-Gems.dmod': archive({'Star-Gems/' + k: v for k, v in entries.items()}),
    }))


if __name__ == '__main__':
    main()
