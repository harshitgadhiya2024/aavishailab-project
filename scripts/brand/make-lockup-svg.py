# Usage (needs fonttools):
#   python make-lockup-svg.py "packaging/icons/fonts/Sora[wght].ttf" \
#     frontend/company-dashboard/src/components/brand/BrandLogo.tsx \
#     services/endpoint-agent/assets/logo-lockup.svg
# The word path has class="word" so the page colours it for light/dark.
#
# Builds the Aavishield lockup (mark + "Aavishield" in Sora SemiBold) as one
# self-contained SVG, laid out like BrandLogo.tsx: mark 1.22em tall, 0.28em gap,
# word 1em with leading-none, items centred, word nudged down 0.04em.
import sys, re
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen

src = sys.argv[1]; tsx = open(sys.argv[2]).read()
MARK = re.search(r'export const MARK =\s*"([^"]+)"', tsx).group(1)
font = instantiateVariableFont(TTFont(src), {"wght": 600})
upm = font["head"].unitsPerEm
F = 100.0; s = F / upm
asc, desc = font["hhea"].ascent, -font["hhea"].descent
# line box = 1em (leading-none); content area centred in it
baseline = (F - (asc + desc) * s) / 2 + asc * s + 0.04 * F
mark_h = 1.22 * F; mark_w = mark_h * 181 / 190
# items-center: both boxes centred on the row; row height = max(mark_h, F)
row = max(mark_h, F)
mark_y = (row - mark_h) / 2
text_y = (row - F) / 2
x = mark_w + 0.28 * F
gs = font.getGlyphSet(); cmap = font.getBestCmap(); hmtx = font["hmtx"]
pen = SVGPathPen(gs)
for ch in "Aavishield":
    g = cmap[ord(ch)]
    tp = TransformPen(pen, (s, 0, 0, -s, x, text_y + baseline))
    gs[g].draw(tp)
    x += hmtx[g][0] * s
word = pen.getCommands()
W = round(x, 1); H = round(row, 1)
# mark: map its viewBox 446 445 181 190 into (0,mark_y,mark_w,mark_h)
k = mark_h / 190
svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" role="img" aria-label="Aavishield">'
       f'<path fill="#FF7000" transform="translate(0 {mark_y:.2f}) scale({k:.5f}) translate(-446 -445)" d="{MARK}"/>'
       f'<path class="word" d="{word}"/></svg>')
open(sys.argv[3], "w").write(svg)
print(W, H, len(svg))
