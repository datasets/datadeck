"""The looping elephant animations, scripted one tick at a time."""
from anim import Scene, Obj

W, H, OY = 48, 17, 3  # scene grid; the elephant's feet stand on row 15
GROUND = 15


def shuffle():
    """Cut the deck: move three slabs one at a time from the right stack to the left, turning between, then back."""
    s = Scene(W, H, 14, OY)
    xr = 14
    right, left = xr + 16, xr - 4
    rows = [15, 13, 11]
    deck = [Obj(right, 15, 4, 1), Obj(right, 13, 4, 1), Obj(right, 11, 4, 1, "o")]
    s.objs = list(deck)
    stacks = {"R": list(deck), "L": []}
    s.snap(6)
    s.set(1, blink=True); s.set(4, blink=False)

    def move(src, dst, turn_back):
        o = stacks[src].pop()
        top = o.y - OY
        s.trunk_to(top - 1)
        o.held = True
        s.snap(2)
        s.trunk_to(7)
        s.set(trunk="raise"); s.set(2, trunk="up")
        s.turn(hold=2)
        s.set(1)
        s.set(trunk="raise"); s.set(trunk="hang", t=7)
        target = rows[len(stacks[dst])] - OY
        s.trunk_to(target - 1)
        o.held = False
        stacks[dst].append(o)
        s.snap(2)
        s.trunk_rest()
        s.snap(1)
        if turn_back:
            s.turn()
            s.snap(1)

    for i in range(3):
        move("R", "L", i < 2)
    s.snap(4); s.set(1, blink=True); s.set(3, blink=False)
    s.set(2, ear=1); s.set(3, ear=0)
    for i in range(3):
        move("L", "R", i < 2)
    s.snap(3)
    return s, 120, "Cut the deck", "Lifts the top slab, turns (one 3/4 frame), sets it on the other stack; three times, then back. The orange slab shows the order reversing."


def walk():
    s = Scene(W, H, 2, OY)
    s.snap(4)
    s.walk(24)
    s.snap(3); s.set(1, blink=True); s.set(2, blink=False)
    s.turn(hold=2)
    s.snap(3)
    s.walk(24)
    s.snap(3)
    s.turn(hold=2)
    s.snap(2)
    return s, 170, "Walk", "One cell per step, feet lifting in turn; turns through a single 3/4 frame at each end."


def idle():
    s = Scene(W, H, 15, OY)
    s.snap(10)
    s.set(1, blink=True); s.set(8, blink=False)
    s.set(3, ear=1); s.set(1, ear=0); s.set(2, ear=1); s.set(8, ear=0)
    s.set(2, tail=1); s.set(2, tail=2); s.set(2, tail=1); s.set(6, tail=0)
    s.set(3, trunk="tuck"); s.set(8, trunk="down")
    s.set(1, blink=True); s.set(2, blink=False); s.set(1, blink=True); s.set(10, blink=False)
    return s, 150, "Idle", "Stands still; blinks, lifts an ear, flicks its tail, curls the tip of its trunk. Long pauses."


def carry():
    s = Scene(W, H, 4, OY)
    card = Obj(0, 0, 4, 2, "o")
    card.held = True
    s.objs = [card]
    s.e.update(trunk="up")
    s.snap(5)
    s.walk(24)
    s.snap(3)
    s.turn(hold=2)
    s.snap(2)
    s.walk(24)
    s.snap(3)
    s.turn(hold=2)
    s.snap(2)
    return s, 170, "Carry the card", "Holds the orange card aloft and walks it across; the card rides on its head through the turn."


def sort():
    s = Scene(W, H, 4, OY)
    slots = [22, 26, 30, 34, 38]
    heights = [2, 4, 3, 5]
    bars = [Obj(slots[i], GROUND - h + 1, 2, h) for i, h in enumerate(heights)]
    s.objs = list(bars)
    at = {i: b for i, b in enumerate(bars)}

    def goto(slot):
        x = slots[slot] - 16
        d = x - s.e["x"]
        if d:
            s.walk(abs(d), back=d < 0)

    def carry(a, b):
        goto(a)
        o = at.pop(a)
        s.trunk_to(12 - o.h)
        o.held = True
        s.snap(2)
        s.trunk_to(12 - o.h - 1)
        goto(b)
        s.trunk_to(12 - o.h)
        o.held = False
        at[b] = o
        s.snap(2)
        s.trunk_rest()
        s.snap(2)

    s.snap(6)
    carry(3, 4)
    carry(1, 3)
    carry(0, 1)
    s.walk(6, back=True)
    s.snap(4); s.set(1, blink=True); s.set(8, blink=False)
    # the data refreshes: bars sink away a cell at a time, new unsorted bars grow
    while any(o.h for o in s.objs):
        for o in s.objs:
            if o.h:
                o.h -= 1
                o.y += 1
        s.snap()
    s.snap(3)
    new = [Obj(slots[i], GROUND + 1, 2, 0) for i in range(4)]
    s.objs = new
    for step in range(max(heights)):
        for o, h in zip(new, heights):
            if o.h < h:
                o.h += 1
                o.y -= 1
        s.snap()
    s.snap(2)
    return s, 140, "Sort into a bar chart", "Moves three bars, shortest to tallest; then the data refreshes, bars sink and regrow unsorted. Bars pass in front, cut out by a one-cell gap."


ALL = [shuffle, walk, carry, sort, idle]
