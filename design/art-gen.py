"""Procedural placeholder cover art for the SC Desktop redesign (abstract, no real artwork)."""
import os, sys
import numpy as np
from PIL import Image

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
os.makedirs(OUT, exist_ok=True)


def hexc(h):
    h = h.lstrip("#")
    return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], dtype=np.float32) / 255


def ramp(t, cols):
    cols = np.array([hexc(c) for c in cols])
    t = np.clip(t, 0, 1) * (len(cols) - 1)
    i = np.minimum(t.astype(int), len(cols) - 2)
    f = (t - i)[..., None]
    f = f * f * (3 - 2 * f)
    return cols[i] * (1 - f) + cols[i + 1] * f


def grid(w, h):
    ys, xs = np.mgrid[0:h, 0:w].astype(np.float32)
    s = max(w, h)
    return (xs - w / 2) / (s / 2), (ys - h / 2) / (s / 2)


def warp(x, y, seed, amt=0.6, oct=4):
    r = np.random.default_rng(seed)
    wx, wy = x.copy(), y.copy()
    for o in range(oct):
        f = 1.3 * 1.75 ** o
        a = amt / 1.6 ** o
        p = r.uniform(0, 6.28, 4)
        d = r.uniform(-1, 1, 4)
        nx = wx + a * np.sin(f * (d[0] * wy + d[1] * wx) + p[0]) + a * 0.6 * np.cos(f * 1.3 * wy + p[1])
        ny = wy + a * np.sin(f * (d[2] * wx + d[3] * wy) + p[2]) + a * 0.6 * np.cos(f * 1.3 * wx + p[3])
        wx, wy = nx, ny
    return wx, wy


def grain(img, seed, amt=0.035):
    r = np.random.default_rng(seed + 999)
    n = r.normal(0, amt, img.shape[:2])[..., None]
    return np.clip(img + n, 0, 1)


def vign(img, x, y, amt=0.25):
    d = np.clip(np.sqrt(x * x + y * y) / 1.4, 0, 1) ** 2
    return img * (1 - amt * d)[..., None]


def liquid(w, h, seed, cols):
    x, y = grid(w, h)
    wx, wy = warp(x, y, seed, 0.75, 5)
    t = 0.5 + 0.5 * np.sin(2.2 * wx + 1.4 * wy + seed)
    return vign(ramp(t, cols), x, y, 0.3)


def rings(w, h, seed, cols):
    r = np.random.default_rng(seed)
    x, y = grid(w, h)
    cx, cy = r.uniform(-0.5, 0.5, 2)
    wx, wy = warp(x, y, seed, 0.14, 3)
    d = np.sqrt((wx - cx) ** 2 + (wy - cy) ** 2)
    t = 0.5 + 0.5 * np.sin(d * 34)
    t = np.clip((t - 0.5) * 7 + 0.5, 0, 1)
    base = ramp(np.clip(d / 1.5, 0, 1), cols[1:])
    return base * t[..., None] + hexc(cols[0]) * (1 - t)[..., None]


def sun(w, h, seed, cols):
    r = np.random.default_rng(seed)
    x, y = grid(w, h)
    bg = ramp(y * 0.5 + 0.5, cols[:2])
    cx, cy = r.uniform(-0.2, 0.2), r.uniform(-0.25, 0.05)
    R = r.uniform(0.52, 0.68)
    d = np.sqrt((x - cx) ** 2 + (y - cy) ** 2)
    m = np.clip((R - d) * 300, 0, 1)
    disc = ramp((y - cy + R) / (2 * R), cols[2:])
    band = np.clip(0.5 + 0.5 * np.sign(np.sin((y - cy) ** 1.0 * (26 + 30 * np.clip(y - cy, 0, 1)))), 0, 1)
    band = np.where(y > cy + 0.05, band, 1)
    m = m * band
    return bg * (1 - m)[..., None] + disc * m[..., None]


def moire(w, h, seed, cols):
    x, y = grid(w, h)
    wx, wy = warp(x, y, seed, 0.3, 3)
    t = 0.5 + 0.5 * np.sin((wy * 30) + 5 * np.sin(wx * 3 + seed))
    t = np.clip((t - 0.45) * 8, 0, 1)
    f = 0.5 + 0.5 * np.sin(1.8 * wx - 1.2 * wy + seed)
    a = ramp(f, cols[1:])
    return a * t[..., None] + hexc(cols[0]) * (1 - t)[..., None]


def blobs(w, h, seed, cols):
    x, y = grid(w, h)
    wx, wy = warp(x, y, seed, 0.7, 4)
    f = 0.5 + 0.5 * np.sin(2.6 * wx) * np.cos(2.2 * wy + seed)
    n = len(cols)
    idx = np.clip((f * n).astype(int), 0, n - 1)
    out = np.array([hexc(c) for c in cols])[idx]
    return out


def topo(w, h, seed, cols):
    x, y = grid(w, h)
    wx, wy = warp(x, y, seed, 0.65, 5)
    f = 0.5 + 0.5 * np.sin(2.1 * wx + np.cos(1.7 * wy + seed))
    base = ramp(f, cols[1:])
    line = np.abs(((f * 11) % 1) - 0.5)
    m = np.clip((0.06 - line) * 40, 0, 1)
    return base * (1 - m)[..., None] + hexc(cols[0]) * m[..., None]


def dots(w, h, seed, cols):
    x, y = grid(w, h)
    wx, wy = warp(x, y, seed, 0.6, 3)
    f = 0.5 + 0.5 * np.sin(2.4 * wx + 1.6 * wy)
    N = 26
    gx = (x * N) % 1 - 0.5
    gy = (y * N + np.floor(x * N) * 0.5) % 1 - 0.5
    d = np.sqrt(gx * gx + gy * gy)
    m = np.clip((f * 0.62 - d) * 22, 0, 1)
    ink = ramp(f, cols[1:])
    return ink * m[..., None] + hexc(cols[0]) * (1 - m)[..., None]


def bauhaus(w, h, seed, cols):
    r = np.random.default_rng(seed)
    N = 4
    px = np.zeros((h, w, 3), np.float32)
    cell = w // N
    ys, xs = np.mgrid[0:cell, 0:cell].astype(np.float32) / cell
    pal = [hexc(c) for c in cols]
    for j in range((h // cell) + 1):
        for i in range(N + 1):
            a, b = r.choice(len(pal), 2, replace=False)
            kind = r.integers(0, 5)
            cx, cy = r.integers(0, 2, 2)
            d = np.sqrt((xs - cx) ** 2 + (ys - cy) ** 2)
            if kind == 0:
                m = d < 1
            elif kind == 1:
                m = np.abs(d - 0.65) < 0.3
            elif kind == 2:
                m = np.sqrt((xs - .5) ** 2 + (ys - .5) ** 2) < .42
            elif kind == 3:
                m = (xs + ys) < 1
            else:
                m = np.sin(ys * 25) > 0
            t = np.where(m[..., None], pal[a], pal[b])
            y0, x0 = j * cell, i * cell
            y1, x1 = min(h, y0 + cell), min(w, x0 + cell)
            if y0 < h and x0 < w:
                px[y0:y1, x0:x1] = t[: y1 - y0, : x1 - x0]
    return px


JOBS = [
    # name, style, seed, palette
    ("c01", liquid, 11, ["#1a0500", "#7a1d00", "#ff5500", "#ffb066", "#fff0d6"]),
    ("c02", rings, 2, ["#120a2e", "#c4b5ff", "#7c5cff", "#ff8fc7"]),
    ("c03", sun, 3, ["#0d3b3e", "#072427", "#d4f54a", "#ff7a2a"]),
    ("c04", blobs, 4, ["#ff2e63", "#ff8fc7", "#2a0a2e", "#ffd166", "#5b2eff"]),
    ("c05", moire, 5, ["#07110c", "#d4f54a", "#31e0a0", "#0fb5ba"]),
    ("c06", liquid, 66, ["#02061f", "#1b2a8f", "#5b6cff", "#ff8fc7", "#ffe3ef"]),
    ("c07", bauhaus, 7, ["#f5e9d6", "#ff5500", "#1b1a33", "#d4f54a", "#7c5cff"]),
    ("c08", topo, 8, ["#201006", "#ffcf70", "#ff7a2a", "#c21f4a"]),
    ("c09", dots, 9, ["#101018", "#ff5500", "#ffb066", "#fff0d6"]),
    ("c10", liquid, 21, ["#001a14", "#00695c", "#1de9b6", "#e6ff8a", "#fffde0"]),
    ("c11", sun, 12, ["#2a0a4a", "#150528", "#ff8fc7", "#ffd166"]),
    ("c12", rings, 33, ["#2b0a00", "#ff8a4c", "#ff5500", "#ffd166"]),
    ("c13", blobs, 44, ["#0c1445", "#3f51ff", "#7fe3e0", "#f4f4ff", "#1b1a33"]),
    ("c14", moire, 55, ["#1e0833", "#ff5fa8", "#ff8fc7", "#ffb066"]),
    ("c15", liquid, 77, ["#120012", "#6a0572", "#e0218a", "#ff9e7a", "#fff1c9"]),
    ("c16", topo, 88, ["#e8ffc2", "#35530a", "#5c8a12", "#1a2c04"]),
    ("c17", bauhaus, 99, ["#101018", "#ff8fc7", "#7fe3e0", "#fff0d6", "#3f51ff"]),
    ("c18", dots, 18, ["#f4ecdf", "#2a1a12", "#7a1d00", "#ff5500"]),
    ("c19", liquid, 91, ["#050505", "#2c2c34", "#8a8a9e", "#e6e6f0", "#ffffff"]),
    ("c20", sun, 20, ["#ff5500", "#c23a00", "#1a0500", "#3a0d00"]),
]
BANNERS = [
    ("b01", liquid, 123, ["#080200", "#4a1200", "#ff5500", "#ff9e6b", "#2a0a4a"]),
    ("b02", moire, 124, ["#0a0620", "#c4b5ff", "#7c5cff", "#ff8fc7"]),
]


def main():
    S = 2  # supersample
    for name, fn, seed, cols in JOBS:
        im = fn(640 * S, 640 * S, seed, cols)
        pil = Image.fromarray((np.clip(im, 0, 1) * 255).astype(np.uint8)).resize((640, 640), Image.LANCZOS)
        arr = grain(np.asarray(pil, np.float32) / 255, seed, 0.022)
        Image.fromarray((arr * 255).astype(np.uint8)).save(os.path.join(OUT, name + ".jpg"), quality=88)
    for name, fn, seed, cols in BANNERS:
        im = fn(1600, 480, seed, cols)
        arr = grain(im, seed, 0.02)
        Image.fromarray((arr * 255).astype(np.uint8)).save(os.path.join(OUT, name + ".jpg"), quality=88)
    # Contact sheet to eyeball the set.
    names = [j[0] for j in JOBS]
    sheet = Image.new("RGB", (5 * 200, 4 * 200))
    for i, n in enumerate(names):
        sheet.paste(Image.open(os.path.join(OUT, n + ".jpg")).resize((200, 200)), ((i % 5) * 200, (i // 5) * 200))
    sheet.save(os.path.join(os.path.dirname(OUT), "sheet.png"))
    print("done", len(names))


main()
