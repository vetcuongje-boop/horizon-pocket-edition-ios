"""Embed current scripts so an older cached panel resource cannot break send."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

root = Path(__file__).resolve().parent
html = (root / 'panel.html').read_text()
with ZipFile(root.parent / 'Companion054.zip', 'w', ZIP_DEFLATED) as z:
    for name in ['__main__.py','manifest.json','backend.js','companion.js','center.js','report.js']:
        z.write(root / name, name)
        if name in ('companion.js','center.js','report.js'):
            script = (root / name).read_text()
            assert '</script' not in script.lower()
            html = html.replace(f'<script src="{name}"></script>',f'<script>{script}</script>')
    assert '<script src=' not in html
    z.writestr('panel.html', html)
