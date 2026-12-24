"""Packs three fur shell cut-outs into one RGBA atlas from the fuzz height and the baked fleece."""
import sys
import numpy as np
from PIL import Image, ImageFilter
mm, tex, cfg = sys.argv[1:4]
q = 512
load = lambda p, m: np.asarray(Image.open(p).convert(m).resize((q, q), Image.LANCZOS)).astype(float) / 255
n = np.asarray(Image.open(f"{mm}/woolg_fuzz_albedo.png").convert("L")).astype(float) / 255
lo, hi = np.percentile(n, [2, 98]); n = np.clip((n - lo) / (hi - lo), 0, 1)
n = np.asarray(Image.fromarray((n * 255).astype("uint8")).resize((q, q), Image.LANCZOS)).astype(float) / 255
col, fleece = load(f"{tex}/sheep_albedo.png", "RGB"), load(f"{tex}/sheep_fleece.png", "L")
fleece = np.asarray(Image.fromarray((fleece * 255).astype("uint8")).filter(ImageFilter.MinFilter(3))).astype(float) / 255
full = np.asarray(Image.open(f"{tex}/sheep_albedo.png").convert("RGB")).astype(float) / 255
hit = (full.sum(-1) > 0.02).astype(float)
hit = np.asarray(Image.fromarray((hit * 255).astype("uint8")).filter(ImageFilter.MinFilter(5))).astype(float) / 255
acc, wgt = full * hit[..., None], hit.copy()
for r in (4, 16, 64, 200):
    def blur(x):
        for ax in (0, 1):
            p = np.cumsum(np.pad(x, [(r + 1, r) if i == ax else (0, 0) for i in (0, 1)], mode="constant"), axis=ax)
            n0 = x.shape[ax]
            x = (np.take(p, range(2 * r + 1, 2 * r + 1 + n0), ax) - np.take(p, range(n0), ax)) / (2 * r + 1)
        return x
    w2 = blur(wgt); c2 = np.dstack([blur(acc[..., i]) for i in range(3)]) / np.maximum(w2, 1e-6)[..., None]
    new = (wgt < 0.5) & (w2 > 1e-4)
    acc[new] = c2[new]; wgt[new] = 1
col = np.asarray(Image.fromarray((np.clip(acc, 0, 1) * 255).astype("uint8")).resize((q, q), Image.LANCZOS)).astype(float) / 255
mean = np.median(col[fleece > 0.6], axis=0)
col = np.where((fleece > 0.6)[..., None], np.maximum(col, mean * 0.82), col)
out = np.zeros((q * 2, q * 2, 4))
for k, (t, top) in enumerate(((0.34, 0.95), (0.48, 0.85), (0.60, 0.70))):
    a = np.clip((n - t) / 0.22, 0, 1); a = a * a * (3 - 2 * a) * top * (fleece > 0.6)
    y, x = divmod(k, 2)
    out[y * q:(y + 1) * q, x * q:(x + 1) * q] = np.dstack([np.clip(col * (1.02 + 0.03 * k), 0, 1), a])
Image.fromarray((out * 255).astype("uint8"), "RGBA").save(f"{tex}/sheep_fur.png")
