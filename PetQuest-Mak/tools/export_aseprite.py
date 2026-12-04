#!/usr/bin/env python3



import json, os, subprocess, sys, tempfile
import numpy as np
from PIL import Image
from scipy import ndimage

ASEPRITE = "/Applications/Aseprite.app/Contents/MacOS/aseprite"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT_DIR = os.path.join(ROOT, "Resources")
NAMES = ["main"]
PAD = 4
MARGIN = 6

def build(NAME):
    SRC = os.path.join(ROOT, "art", f"{NAME}.aseprite")
    tmp = tempfile.mkdtemp()
    png, js = os.path.join(tmp, "s.png"), os.path.join(tmp, "s.json")
    subprocess.run([ASEPRITE, "-b", SRC, "--list-tags", "--sheet", png, "--data", js,
                    "--format", "json-array", "--sheet-type", "rows"], check=True, capture_output=True)
    data = json.load(open(js))
    sheet = Image.open(png).convert("RGBA")
    frames = [sheet.crop((f["frame"]["x"], f["frame"]["y"], f["frame"]["x"] + f["frame"]["w"],
                          f["frame"]["y"] + f["frame"]["h"])) for f in data["frames"]]
    durations = [f["duration"] for f in data["frames"]]
    src_tags = {t["name"]: t for t in data["meta"]["frameTags"]}

    if "Jump" in src_tags:
        for i in range(src_tags["Jump"]["from"], src_tags["Jump"]["to"] + 1):
            px = np.array(frames[i])
            a = px[:, :, 3]
            near = ndimage.binary_dilation(a >= 160, iterations=2)
            px[(a < 96) & ~near] = 0
            frames[i] = Image.fromarray(px)

    union = np.zeros(np.array(frames[0]).shape[:2], bool)
    for f in frames:
        union |= np.array(f)[:, :, 3] > 0
    ys, xs = np.nonzero(union)
    x0, x1 = xs.min() - MARGIN, xs.max() + 1 + MARGIN
    walk_bottom = max(np.nonzero((np.array(frames[i])[:, :, 3] > 0).any(axis=1))[0].max()
                      for t in data["meta"]["frameTags"] if t["name"].startswith("Walk")
                      for i in range(t["from"], t["to"] + 1))
    y0, y1 = ys.min() - MARGIN, max(ys.max() + 1, walk_bottom + 1 + PAD)
    foot_pad = int(y1 - walk_bottom - 1)
    cx = (xs.min() + xs.max() + 1) / 2
    half = max(cx - x0, x1 - cx)
    x0, x1 = int(round(cx - half)), int(round(cx + half))
    x0, x1, y0, y1 = int(x0), int(x1), int(y0), int(y1)
    cells = [f.crop((x0, y0, x1, y1)) for f in frames]
    cw, ch = x1 - x0, y1 - y0


    def feet(cell):
        a = np.array(cell)[:, :, 3] > 100
        lab, n = ndimage.label(a[ch - foot_pad - 6:ch - foot_pad])
        return [np.nonzero(lab == k)[1].mean() for k in range(1, n + 1) if (lab == k).sum() > 15]


    def ids_of(src):
        t = src_tags[src]
        return list(range(t["from"], t["to"] + 1))


    fall = ids_of("Fall_Down")
    landed = fall[8:]
    def dedupe(ids):
        return [i for n, i in enumerate(ids) if n == 0 or not np.array_equal(np.array(frames[i]), np.array(frames[ids[n - 1]]))]

    last_px = np.array(frames[fall[-1]])
    still = len(fall)
    while still > 11 and np.array_equal(np.array(frames[fall[still - 2]]), last_px):
        still -= 1
    TAGS = {
        "IdleFront": (ids_of("Front_Idle"), None),
        "MoveLeft":  (ids_of("Walk_Left"), None),
        "MoveRight": (ids_of("Walk_Right"), None),
        "Flail":     ([fall[0], fall[1], fall[2], fall[1]], 90),
        "Brace":     ([fall[4]], 100),
        "Crash":     (fall[6:], 24),
        "Dizzy":     ([fall[-1]], 1000),
        "Recover":   (landed[::-1], 30),
    } if len(fall) < 48 else {
        "IdleFront": (ids_of("Front_Idle"), None),
        "MoveLeft":  (ids_of("Walk_Left"), None),
        "MoveRight": (ids_of("Walk_Right"), None),
        "Flail":     ([fall[0], fall[3]], 90),
        "Brace":     ([fall[8]], 100),
        "Crash":     (dedupe(fall[10:still]), 45),
        "Dizzy":     ([fall[-1]], 1000),
        "Recover":   (fall[10:still][::-1], 30),
    }
    if "Head_Pat" in src_tags:
        TAGS.update({
            "Pat":            (ids_of("Head_Pat"), 25),
            "WallBumpLeft":   (ids_of("Wall_Bump_Left"), None),
            "WallBumpRight":  (ids_of("Wall_Bump_Right"), None),
            "WallHitLeft":    (ids_of("Thrown_Wall_Left")[:18], 22),
            "WallHitRight":   (ids_of("Thrown_Wall_Right")[:18], 22),
            "WallDropLeft":   ([ids_of("Thrown_Wall_Left")[-1]], 1000),
            "WallDropRight":  ([ids_of("Thrown_Wall_Right")[-1]], 1000),
            "ScruffLift":     (ids_of("Scruff_Lift"), None),
            "ScruffHold":     (ids_of("Scruff_Hold"), None),
        })
    if "Jump" in src_tags:
        j = ids_of("Jump")
        TAGS.update({"JumpPrep": (j[:7], None), "JumpUp": (j[7:12], None),
                     "JumpAir": (j[12:18], None), "JumpLand": (j[18:], None)})
    if "Window_Grab" in src_tags:
        TAGS.update({"HangGrab": (ids_of("Window_Grab"), None), "HangUnder": (ids_of("Window_Hang"), None)})
    if "Sit_Down" in src_tags:
        TAGS.update({"SitDown": (ids_of("Sit_Down"), None), "SitIdle": (ids_of("Sit_Idle"), None),
                     "SitUp": (ids_of("Sit_Up"), None)})
    order, tags = [], {}
    for tag, (ids, ms) in TAGS.items():
        tags[tag] = {"from": len(order), "to": len(order) + len(ids) - 1,
                     "duration": ms or int(round(np.mean([durations[i] for i in ids])))}
        order += [cells[i] for i in ids]

    walk_cells = [order[i] for tg in ("MoveLeft", "MoveRight") for i in range(tags[tg]["from"], tags[tg]["to"] + 1)]
    gaps = [max(x) - min(x) for c in walk_cells if len(x := feet(c)) >= 2]
    t = tags["MoveRight"]
    walk_speed = float(np.median(gaps)) / ((t["to"] - t["from"] + 1) / 2 * t["duration"] / 1000)

    a = np.array(order[tags["IdleFront"]["from"]])[:, :, 3] > 100
    rows = np.nonzero(a.any(axis=1))[0]
    stand_h = int(rows.max() - rows.min() + 1)

    strip = Image.new("RGBA", (cw * len(order), ch))
    for n, c in enumerate(order):
        strip.paste(c, (n * cw, 0))
    os.makedirs(OUT_DIR, exist_ok=True)
    strip.save(os.path.join(OUT_DIR, f"{NAME}.png"))
    json.dump({"cellWidth": cw, "cellHeight": ch, "frameCount": len(order), "standHeight": stand_h,
               "footPad": foot_pad,                "walkSpeed": walk_speed, "tags": tags},
              open(os.path.join(OUT_DIR, f"{NAME}.json"), "w"), indent=2)
    print(f"{NAME}: {len(order)} frames, cell {cw}x{ch}, stand {stand_h}px, walk {walk_speed:.0f}px/s")


if __name__ == "__main__":
    for name in sys.argv[1:] or NAMES:
        build(name)
