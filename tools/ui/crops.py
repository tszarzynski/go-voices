# Close-ups for the docs: a crop of a screenshot with what the page talks
# about at full brightness and the rest dimmed, fading softly between them.
# Boxes are in the screenshot's own pixels.
import sys
from PIL import Image, ImageDraw, ImageFilter
S = sys.argv[1] + '/new/'
O = sys.argv[1] + '/out/crops/'
R = 70     # how wide the fade is, in pixels
DIM = 0.5  # how bright the surroundings stay
def c(src, name, crop, focus):
    im = Image.open(S + src).convert('RGB')
    X0, Y0, X1, Y1 = crop
    im = im.crop(crop)
    fx0, fy0, fx1, fy1 = focus
    box = (fx0 - X0 - R // 2, fy0 - Y0 - R // 2, fx1 - X0 + R // 2, fy1 - Y0 + R // 2)
    mask = Image.new('L', (im.width + 4 * R, im.height + 4 * R), 0)
    mask.paste(255, tuple(v + 2 * R for v in box))
    mask = mask.filter(ImageFilter.GaussianBlur(R / 2)).crop((2 * R, 2 * R, 2 * R + im.width, 2 * R + im.height))
    Image.composite(im, im.point(lambda v: int(v * DIM)), mask).save(O + name, optimize=True)
    print(name, im.size)
k = 2858 / 2303
K = lambda *b: tuple(round(v * k) for v in b)
c('split.png', 'split-lanes.png', K(105, 127, 1700, 800), K(105, 127, 1700, 495))
c('layer.png', 'layer-lanes.png', K(105, 127, 1700, 800), K(105, 127, 1700, 495))
c('split.png', 'part-play.png', K(560, 500, 2197, 1462), K(925, 575, 2197, 1390))
c('layer.png', 'part-offsets.png', K(560, 690, 2197, 1462), K(925, 745, 2197, 1462))
c('keyboard-settings.png', 'keyboard-sheet.png', (521, 230, 2358, 1690), (910, 324, 1950, 1582))
c('keyboard-settings.png', 'keyboard-bluetooth.png', (695, 124, 2726, 1010), (910, 324, 1950, 690))
c('modulation.png', 'red-pad-moves.png', (123, 430, 2212, 1300), (134, 735, 2201, 1232))
# The same preset in both themes, side by side.
box = (112, 76, 1560, 1150); gap = 56; r = 24
a = Image.open(S + 'split.png').convert('RGBA').crop(box)
b = Image.open(S + 'dark.png').convert('RGBA').crop(box)
out = Image.new('RGBA', (a.width * 2 + gap, a.height), (0, 0, 0, 0))
for im, x in ((a, 0), (b, a.width + gap)):
    m = Image.new('L', im.size, 0); ImageDraw.Draw(m).rounded_rectangle((0, 0, im.width - 1, im.height - 1), r, fill=255)
    out.paste(im, (x, 0), m)
out.save(O + 'themes.png', optimize=True); print('themes.png', out.size)
