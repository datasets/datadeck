"""A tiny pixel-stepped animation engine for the square elephant.

Every frame is a set of whole cells on one integer grid; motion is one cell
per tick and nothing is ever tweened. Frames are rendered to SVG <g> groups
and switched with step-end keyframes (see build.py).
"""
from arts import g, THREEQ

SW = 20  # sprite width

# Body of the Block elephant facing right, with two rows of headroom for the raised trunk.
BODY = g("""
....................
....................
..........#####.....
.#########.#####....
.#########.##.##....
.#########.#####....
.#########.#####....
.#########.#####....
.###########........
""")


def elephant(trunk="down", t=11, legs="s", ear=0, tail=0, blink=False):
    """Cells of the elephant facing right, in sprite coordinates."""
    c = {}
    for y, row in enumerate(BODY):
        for x, ch in enumerate(row):
            if ch == "#":
                c[(x, y)] = "#"
    c[(0, {0: 4, 1: 3, 2: 5}[tail])] = "#"
    if blink:
        c[(13, 4)] = "#"
    if ear == 1:  # ear lifts: slot shortens, flap shows a notch below
        for y in (6, 7):
            c[(10, y)] = "#"
        c[(11, 7)] = None
        c[(12, 7)] = None
    for lx, lift in ((2, legs == "a"), (8, legs == "b")):
        for y in range(9, 12 if lift else 13):
            for x in range(lx, lx + 3):
                c[(x, y)] = "#"
    if trunk == "down":
        for y in range(8, 12):
            c[(13, y)] = c[(14, y)] = "#"
        c[(15, 11)] = "#"
    elif trunk == "tuck":
        for y in range(8, 12):
            c[(13, y)] = c[(14, y)] = "#"
        c[(12, 11)] = "#"
    elif trunk == "hang":
        for y in range(8, t + 1):
            c[(13, y)] = c[(14, y)] = "#"
        if t < 8:
            for y in range(t, 8):
                c[(14, y)] = "#"
        c[(15, t)] = c[(16, t)] = c[(17, t)] = "#"
    elif trunk == "raise":
        c[(16, 6)] = "#"
        for y in range(4, 7):
            c[(17, y)] = c[(18, y)] = "#"
    elif trunk == "up":
        c[(16, 6)] = c[(17, 6)] = "#"
        for y in range(1, 6):
            c[(17, y)] = c[(18, y)] = "#"
    return {k: v for k, v in c.items() if v}


QROWS = ["." * SW] + THREEQ  # 3/4 view on the same 13-row sprite


def quarter(up=False):
    c = {}
    for y, row in enumerate(QROWS):
        for x, ch in enumerate(row):
            if ch == "#":
                c[(x, y)] = "#"
    if up:  # trunk raised: clear the hanging trunk; the object rides on the head
        for y in range(7, 13):
            c.pop((14, y), None)
    return c


def anchor(trunk, t, w, h):
    """Top-left of a held object of size w x h, facing right, sprite coords."""
    if trunk == "hang":
        return 16, t + 1
    if trunk == "raise":
        return 16, 3 - h + 1
    if trunk == "up":
        return 15, 0 - h + 1
    if trunk == "q":
        return 12, 0 - h + 1
    raise ValueError(trunk)


class Obj:
    def __init__(s, x, y, w, h, ch="#"):
        s.x, s.y, s.w, s.h, s.ch, s.held = x, y, w, h, ch, False

    def cells(s):
        return {(s.x + i, s.y + j): s.ch for i in range(s.w) for j in range(s.h)}


class Scene:
    def __init__(s, W, H, ex, oy, face="R"):
        s.W, s.H, s.oy = W, H, oy
        s.e = dict(x=ex, face=face, trunk="down", t=11, legs="s", ear=0, tail=0, blink=False, q=False)
        s.objs, s.frames = [], []

    # ----- rendering
    def _place_held(s):
        e = s.e
        for o in s.objs:
            if not o.held:
                continue
            if e["q"]:
                ax, ay = anchor("q", 0, o.w, o.h)
                if e["face"] == "L":
                    ax = SW - 1 - (ax + o.w - 1)
                o.x, o.y = e["x"] + ax, s.oy + ay
                continue
            ax, ay = anchor(e["trunk"], e["t"], o.w, o.h)
            if e["face"] == "L":
                ax = SW - 1 - (ax + o.w - 1)
            o.x, o.y = e["x"] + ax, s.oy + ay

    def render(s):
        e = s.e
        s._place_held()
        if e["q"]:
            cells = quarter(up=e["trunk"] == "up")
            if e["face"] == "L":
                cells = {(SW - 1 - x, y): v for (x, y), v in cells.items()}
        else:
            cells = elephant(e["trunk"], e["t"], e["legs"], e["ear"], e["tail"], e["blink"])
            if e["face"] == "L":
                cells = {(SW - 1 - x, y): v for (x, y), v in cells.items()}
        f = {(x + e["x"], y + s.oy): v for (x, y), v in cells.items()}
        for o in s.objs:
            if o.held:
                f.update(o.cells())
        for o in s.objs:
            if o.held:
                continue
            oc = o.cells()
            for (x, y) in oc:
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    n = (x + dx, y + dy)
                    if n not in oc and n in f:
                        f[n] = "_"
            f.update(oc)
        return tuple(sorted((k, v) for k, v in f.items() if 0 <= k[0] < s.W and 0 <= k[1] < s.H))

    def snap(s, n=1):
        fr = s.render()
        for _ in range(n):
            s.frames.append(fr)

    # ----- actions
    def set(s, n=1, **kw):
        s.e.update(kw)
        s.snap(n)

    def walk(s, steps, back=False):
        d = 1 if s.e["face"] == "R" else -1
        if back:
            d = -d
        for i in range(abs(steps)):
            s.e["x"] += d
            s.e["legs"] = "a" if i % 2 == 0 else "b"
            s.e["tail"] = 0
            s.snap()
        s.e["legs"] = "s"
        s.snap()

    def turn(s, hold=1):
        e = s.e
        up = e["trunk"] == "up"
        if e["face"] == "R":
            e.update(q=True, x=e["x"] - 2)
            s.snap(hold)
            e.update(q=False, face="L", x=e["x"] - 2)
        else:
            e.update(q=True, face="L", x=e["x"] + 2)
            # 3/4 view coming from the left is the mirror
            s.snap(hold)
            e.update(q=False, face="R", x=e["x"] + 2)
        s.snap()

    def trunk_to(s, t):
        e = s.e
        if e["trunk"] == "down":
            e.update(trunk="hang", t=11)
            s.snap()
        while e["t"] != t:
            e["t"] += 1 if t > e["t"] else -1
            s.snap()

    def trunk_rest(s):
        e = s.e
        while e["trunk"] == "hang" and e["t"] < 11:
            e["t"] += 1
            s.snap()
        e.update(trunk="down")
        s.snap()
