#!/usr/bin/env python3
"""Compare the two kitchens' 1280×880 initial viewports at 2x on macOS.

Run after capturing Vue with DOKEDU_VIEWPORT=1. Requires Pillow and NumPy.
Each capture targets only the new kitchen's window. Pass slugs to check a subset.
"""
import csv
import os
from pathlib import Path
import subprocess
import sys
import time

import numpy as np
from PIL import Image, ImageCms

os.chdir(Path(__file__).resolve().parents[2])
root = Path("target")
refs = root / "vue"
out = root / "native"
out.mkdir(exist_ok=True)
helper = out / "window-id"
subprocess.run(["swiftc", "scripts/window-id.swift", "-o", helper], check=True)

def capture(slug, theme, path):
    env = dict(os.environ, KITCHEN_SCREENSHOT="1", KITCHEN_PAGE=slug, KITCHEN_SCHEME=theme)
    with subprocess.Popen([root / "debug/kitchen"], env=env) as app:
        try:
            # Give image decoders, layout and initial transitions time to settle.
            time.sleep(1.0)
            wid = subprocess.check_output([helper, str(app.pid)], text=True).strip()
            if not wid.isdecimal() or app.poll() is not None:
                raise RuntimeError(f"No kitchen window for {slug} {theme}")
            subprocess.run(["screencapture", "-x", "-o", "-l" + wid, path], check=True)
        finally:
            if app.poll() is None:
                app.terminate()

def pixels(path):
    import io
    with Image.open(path) as image:
        if image.size != (2560, 1760):
            raise RuntimeError(f"{path}: expected a 2x viewport, got {image.size}")
        rgb = image.convert("RGB")
        profile = image.info.get("icc_profile")
        if profile:
            rgb = ImageCms.profileToProfile(rgb, ImageCms.ImageCmsProfile(io.BytesIO(profile)), ImageCms.createProfile("sRGB"))
        return np.asarray(rgb, dtype=np.int16)

slugs = sys.argv[1:] or sorted(f.name.removesuffix("-light.png") for f in refs.glob("*-light.png"))
if not slugs:
    raise SystemExit("No Vue captures under target/vue")
with (out / "metrics.csv").open("w") as report:
    writer = csv.writer(report)
    writer.writerow(["page", "theme", "mean_absolute_rgb_error_0_to_255", "pixels_over_16_pct", "main_over_16_pct"])
    for slug in slugs:
        for theme in ("light", "dark"):
            path = out / f"{slug}-{theme}.png"
            if not os.getenv("COMPARE_ONLY"):
                capture(slug, theme, path)
            delta = np.abs(pixels(path) - pixels(refs / path.name))
            different = delta.max(axis=2) > 16
            writer.writerow([slug, theme, round(delta.mean(), 4), round(different.mean()*100, 4),
                             round(different[128:, 480:].mean()*100, 4)])
            report.flush()