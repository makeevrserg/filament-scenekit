"""Turns the rendered layers into scene textures: colour bleed, crop, grade, and the frame rectangle of each card."""
import json, sys
import numpy as np
from PIL import Image, ImageFilter
R, OUT = sys.argv[1:3]
FW, FH, F = 1620, 2341, 2341 / 2 / np.tan(np.radians(21.3))
meta = {"frame": [FW, FH], "focal": F}


def load(name):
    return np.asarray(Image.open(f"{R}/{name}.png").convert("RGBA")).astype(float) / 255


def blur(x, r):
    for ax in (0, 1):
        pad = [(0, 0)] * x.ndim; pad[ax] = (r + 1, r)
        p = np.cumsum(np.pad(x, pad, mode="edge"), axis=ax); n = x.shape[ax]
        x = (np.take(p, range(2 * r + 1, 2 * r + 1 + n), ax) - np.take(p, range(n), ax)) / (2 * r + 1)
    return x


def bleed(im):
    rgb, a = im[..., :3], im[..., 3:]
    acc, w = rgb * a, a.copy(); out = np.where(a > 0.6, rgb, 0); done = a[..., 0] > 0.6
    for r in (2, 6, 20, 60, 180, 500):
        r = min(r, min(im.shape[:2]) - 1)
        wb, cb = blur(w, r), blur(acc, r)
        c = cb / np.maximum(wb, 1e-5); new = ~done & (wb[..., 0] > 2e-3)
        out[new] = c[new]; done |= new
    keep = np.clip(a, 0, 1)
    return np.dstack([np.where(done[..., None], out * (1 - keep) + rgb * keep, out), a[..., 0]])


def save(name, im, size=None):
    p = Image.fromarray((np.clip(im, 0, 1) * 255 + 0.5).astype("uint8"), "RGBA")
    if size:
        p = p.resize(size, Image.LANCZOS)
    p.save(f"{OUT}/{name}.png")


def rows(im, t=0.02):
    r = np.where(im[..., 3].max(1) > t)[0]
    return int(r[0]), int(r[-1]) + 1


def grade(im, gain, sat=1.0):
    c = im[..., :3] * np.asarray(gain); l = c.mean(-1, keepdims=True)
    return np.dstack([np.clip(l + (c - l) * sat, 0, 1), im[..., 3]])


def rim(im, color, depth, strength):
    a = (im[..., 3] > 0.5).astype(float); top = np.argmax(a > 0, 0); yy = np.arange(im.shape[0])[:, None] - top[None]
    lum = blur(im[..., :3].mean(-1, keepdims=True), 5)[..., 0]; loc = blur(lum[..., None], 60)[..., 0]
    wob = np.clip((lum / np.maximum(loc, 1e-3) - 0.75) * 1.6, 0.25, 1.3)
    m = np.clip(np.exp(-np.clip(yy, 0, None) / (depth * wob)) * strength, 0, 0.92) * (yy >= -2)
    return np.dstack([im[..., :3] * (1 - m[..., None]) + np.asarray(color) / 255 * m[..., None], im[..., 3]])


for n, color, depth, s in (("hillFar", (110, 118, 88), 30, 0.50), ("hillVal", (96, 112, 62), 26, 0.85)):
    im = bleed(rim(load(n), color, depth, s)); y0, y1 = rows(im); y0 = max(0, y0 - 4); y1 = min(y1, 1230)
    save(n, im[y0:y1], (1024, 256)); meta[n] = [0, y0, FW, y1]
for n in ("cloudL", "cloudR", "puff", "lobeA", "lobeB"):
    im = load(n); im = grade(im, (0.985, 0.972, 0.965), 0.85); im[..., 3] *= np.clip(np.minimum.reduce([*np.meshgrid(np.minimum(np.arange(im.shape[1]), np.arange(im.shape[1])[::-1]), np.minimum(np.arange(im.shape[0]), np.arange(im.shape[0])[::-1]))]) / 12, 0, 1)
    save(n, bleed(im), (256, 256) if n.startswith("lobe") else None)
sky = np.asarray(Image.open(f"{R}/sky.png").convert("RGBA")).astype(float) / 255
save("sky", sky)
im = grade(load("meadow"), (0.96, 0.92, 0.95), 0.88); y0, y1 = rows(im, 0.03); y1 = min(y1, FH); im = bleed(im)
im[..., 2] += 0.075 * np.clip(1 - (np.arange(im.shape[0]) - y0 - 120) / 420, 0, 1)[:, None] * np.clip(im[..., 1] - im[..., 2], 0, 0.2) / 0.2
meta["meadow"] = [0, y0, FW, y1]
for i, n in enumerate(("meadowL", "meadowR")):
    save(n, im[y0:y1, i * FW // 2:(i + 1) * FW // 2], (1024, 1024))
for n in ("fgA", "fgB", "fgC"):
    im = grade(load(n), (1.10, 1.06, 1.04)); y0, y1 = rows(im); y1 = im.shape[0]
    if n in ("fgA", "fgB"):
        k = np.clip((np.arange(y1) - (y0 + (0.30 if n == "fgA" else 0.52) * (y1 - y0))) / (0.14 * (y1 - y0)), 0, 1)[:, None]
        im = bleed(im); lo = 0.36 if n == "fgA" else 0.10; im[..., 3] = np.maximum(np.clip((im[..., 3] - lo) / (0.92 - lo), 0, 1), k * k * (3 - 2 * k))
        if n == "fgA":
            soft = np.clip((np.arange(y1) - (y0 + 0.44 * (y1 - y0))) / (0.10 * (y1 - y0)), 0, 1)[:, None, None]
            im[..., :3] = im[..., :3] * (1 - soft) + blur(im[..., :3], 60) * soft
    save(n, bleed(im)[y0:y1], (1024, 512)); meta[n] = [0, y0 * 2, FW, FH]
t = [load(f"tuft{k}") for k in range(3)]
for x in t:
    h = x.shape[0]; x[..., 3] *= np.clip((h * 0.94 - np.arange(h)) / (h * 0.42), 0, 1)[:, None] ** 1.3; x[..., :3] = np.clip(x[..., :3] * 1.18, 0, 1)
save("tufts", np.concatenate([bleed(x) for x in t]), (1024, 1024)); meta["tuft"] = [3.0, 3.0 * t[0].shape[0] / t[0].shape[1]]
g = np.linspace(-1, 1, 128); d = np.hypot(*np.meshgrid(g, g)); a = np.clip(1 - d, 0, 1); a = a * a * (3 - 2 * a) * 0.62
save("shadow", np.dstack([np.full_like(a, 0.05), np.full_like(a, 0.10), np.full_like(a, 0.05), a]))
json.dump(meta, open(f"{OUT}/layers.json", "w"), indent=1); print(meta)
