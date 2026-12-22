#!/usr/bin/env bash
# Optional: recuts the fonts in `web/fonts` so the first download holds exactly the characters the
# page uses. Without it new characters still show, from the bigger second file or the system's fonts.
# Needs uv (https://docs.astral.sh/uv/) and about 20 MB of downloads.
set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

curl -fsSL -o "$work/full.ttf" 'https://raw.githubusercontent.com/google/fonts/main/ofl/notosanssc/NotoSansSC%5Bwght%5D.ttf'

python3 - "$work" <<'PY'
import pathlib, sys
work = pathlib.Path(sys.argv[1])
latin = "".join(map(chr, range(0x20, 0x17F))) + "–—‘’“”…·•"
marks = "、。！？：；，（）《》「」"
# Every wide character in the page's own files.
files = [*pathlib.Path("src").glob("*.rs"), pathlib.Path("web/index.html")]
used = {c for f in files for c in f.read_text("utf-8") if "\u2e80" <= c <= "\uffef"}
# The 3,755 most common characters: level 1 of GB 2312.
common = "".join(bytes([h, l]).decode("gb2312", "ignore") for h in range(0xB0, 0xD8) for l in range(0xA1, 0xFF))
(work / "page.txt").write_text(latin + marks + "".join(sorted(used)), "utf-8")
(work / "common.txt").write_text(latin + marks + common + "".join(sorted(used)), "utf-8")
PY

tools=(uvx --from 'fonttools[woff]==4.60.1')
"${tools[@]}" fonttools varLib.instancer "$work/full.ttf" wght=400:600 -q -o "$work/cut.ttf"
for name in page common; do
    "${tools[@]}" pyftsubset "$work/cut.ttf" --text-file="$work/$name.txt" --layout-features='*' \
        --flavor=woff2 --output-file="web/fonts/noto-sans-sc-$name.woff2" &
done
wait
ls -l web/fonts
