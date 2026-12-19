# Atelier Ledger app icon

**The hidden sun behind a ledger sheet**: an ivory disc rising behind an ochre sheet with a black
header band and ruled columns and rows, on a volcanic black field. Three colours, from the Nation's
palette: volcanic black `#141210`, ivory `#efe6d2`, ochre `#d9a441`.

**Tile:** 512 × 512 viewBox, rounded square `rx=112`, as all the Atelier icons. The macOS files add
Apple's 824/1024 margin (`gridcraft-macos-512.png`, `.icns`).

**Provenance:** drawn for Atelier Ledger by hand as SVG (2026). It replaces GridCraft's placeholder
icon. Licence: `LICENSE.txt` (MIT OR Apache-2.0). The file names keep their upstream `gridcraft`
names so packaging stays untouched. The committed renders were made from the same SVG with cairosvg
and Pillow; `packaging/icons.sh` regenerates them.

## Nightly channel

The nightly (`nightly-v1`) derivatives keep the artwork, geometry and the Mac padding unchanged and
change only the ledger sheet: ochre `#d9a441` in the stable icon, a deeper bronze `#a06a1c` in
`gridcraft-nightly.svg`. There is no letter or badge; the app and the Launcher name the channel in
text.

`gridcraft-nightly.svg` is the vector master. `packaging/nightly-icons.py` renders every frame from
it at its own size (never an upscale) and packs the nine-frame ICO and the eleven-slot ICNS. Each
output's SHA-256, the colours and the method are recorded in
[`nightly-provenance.json`](nightly-provenance.json), and
`python3 packaging/nightly-icons.py --check` verifies the committed files still match it.
