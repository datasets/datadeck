"""Build the elephant board: python3 build.py  ->  index.html and img/*.svg"""
import os
import arts as A
import scenes

HERE = os.path.dirname(os.path.abspath(__file__))
IMG = os.path.join(HERE, "img")
os.makedirs(IMG, exist_ok=True)

INLINE = {"#": "currentColor", "o": "var(--acc)", "_": "var(--bg)"}
FILE = {"#": "#111111", "o": "#ea580c"}


def runs(cells):
    """cells: {(x,y): ch}. Merge horizontal runs of the same colour into rects."""
    out, rows = [], {}
    for (x, y), ch in cells.items():
        rows.setdefault(y, {})[x] = ch
    for y in sorted(rows):
        r = rows[y]
        xs = sorted(r)
        i = 0
        while i < len(xs):
            x0, ch = xs[i], r[xs[i]]
            j = i
            while j + 1 < len(xs) and xs[j + 1] == xs[j] + 1 and r[xs[j + 1]] == ch:
                j += 1
            out.append((x0, y, xs[j] - x0 + 1, ch))
            i = j + 1
    return out


def grid_cells(art, ox=0, oy=0):
    return {(x + ox, y + oy): ch for y, row in enumerate(art) for x, ch in enumerate(row) if ch in "#o"}


def rects(cells, pal=INLINE):
    return "".join(f'<rect x="{x}" y="{y}" width="{w}" height="1" fill="{pal[ch]}"/>' for x, y, w, ch in runs(cells))


def svg(cells, vw, vh, pw, ph, cls="", pal=INLINE, extra=""):
    return (f'<svg class="px {cls}" width="{pw}" height="{ph}" viewBox="0 0 {vw} {vh}" xmlns="http://www.w3.org/2000/svg" '
            f'shape-rendering="crispEdges" aria-hidden="true">{rects(cells, pal)}{extra}</svg>')


def favicon(art):
    """Square canvas: 16 cells if the art fits (1 px at 16, 2 px at 32), else 32 (1 px at 32)."""
    w, h = len(art[0]), len(art)
    n = 16 if max(w, h) <= 16 else 32
    return grid_cells(art, (n - w) // 2, (n - h) // 2 + (1 if n - h > 2 else 0)), n


STATICS = [
    ("eight", "1 · Mark 8, as drawn", A.EIGHT, "14 × 11 · faces left", "The starting point from marks round 2: the head sits higher than the back and the steps round its shoulders.", None),
    ("level", "2 · Mark 8, levelled", A.LEVEL, "14 × 11 · faces left", "Same pieces, but head and back share one top line; the orange card now lies flat on it.", None),
    ("block", "3 · Block", A.BLOCK, "16 × 11 · faces right", "Squared from scratch: a dead-flat back, forehead one cell up, the ear a single slot, the trunk a two-cell column with a square toe.", "The one to develop: flat and blocky but still unmistakably an elephant, and exact at 16 px (one cell, one pixel)."),
    ("flat", "4 · Flat", A.FLAT, "16 × 11 · faces right", "Head and back on one line, the ear a slot that turns under: the squarest possible.", None),
    ("block-left", "5 · Block, facing left, with card", A.BLOCK_L, "16 × 13 · faces left", "Block turned round, with mark 8's orange card riding on its back.", None),
    ("slab", "6 · Slab", A.SLAB, "12 × 8 · faces right", "The fewest cells that still read as an elephant; a candidate for 16 px and below.", None),
    ("brick", "7 · Brick", A.BRICK, "20 × 13 · faces right", "Longer body and trunk on a finer grid; 1 px per cell at 32 px.", None),
    ("big", "8 · Big, with card", A.BIG, "24 × 16 · faces right", "Hero or mascot size: four-cell legs and an eight-cell orange card on its back.", None),
    ("threeq", "9 · Three-quarter turn", A.THREEQ, "20 × 12 · head toward you", "The head turned to face us: both ears, two eyes, the trunk down the middle. It is also the turn frame in the animations.", None),
    ("trunkup", "10 · Trunk up, with card", A.TRUNKUP, "20 × 13 · faces right", "Trunk raised, holding the orange card aloft: the elephant doing the job, picking up a piece of data.", "The mascot pose; it says what the elephant is for, and it is the pose the animations are built from."),
]


def static_row(key, title, art, meta, note, fav):
    w, h = len(art[0]), len(art)
    cells = grid_cells(art)
    s = max(1, 120 // max(w, h))
    hero = svg(cells, w, h, w * s, h * s)
    ns = max(2, 24 // h)
    nav = svg(cells, w, h, w * ns, h * ns)
    fc, n = favicon(art)
    block16, _ = favicon(A.BLOCK)
    f32 = svg(fc, n, n, 32, 32)
    f16 = svg(fc, n, n, 16, 16) if n == 16 else svg(block16, 16, 16, 16, 16)
    favnote = "32 · 16 px" if n == 16 else "32 px · 16 px uses Block"
    # standalone files
    open(os.path.join(IMG, f"{key}.svg"), "w").write(svg(cells, w, h, w * 8, h * 8, pal=FILE).replace(' aria-hidden="true"', ""))
    open(os.path.join(IMG, f"{key}-favicon.svg"), "w").write(svg(fc, n, n, 32, 32, pal=FILE).replace(' aria-hidden="true"', ""))
    navbar = lambda cls: f'<div class="nav {cls}">{nav}<span class="wm">DATADECK</span><em>Index&nbsp;&nbsp;Share&nbsp;&nbsp;GitHub</em></div>'
    star = f'<p class="fav-why"><b>Favourite</b> {fav}</p>' if fav else ""
    return f'''<section class="row{' star' if fav else ''}" id="{key}">
  <div class="lbl"><b>{title}</b><span>{meta}</span></div>
  <div class="tile lt">{hero}</div>
  <div class="tile dk">{hero}</div>
  <div class="navs">{navbar("lt")}{navbar("dk")}</div>
  <div class="favs"><div class="fv lt">{f32}{f16}</div><div class="fv dk">{f32}{f16}</div><small>{favnote}</small></div>
  <div class="says"><p>{note}</p>{star}</div>
</section>'''


def anim_block(i, fn):
    sc, tick, title, note = fn()
    frames = sc.frames
    T = len(frames)
    uniq, order = {}, []
    for k, fr in enumerate(frames):
        if fr not in uniq:
            uniq[fr] = len(uniq)
            order.append(fr)
    css, groups = [], []
    for j, fr in enumerate(order):
        wins, k = [], 0
        while k < T:
            if frames[k] == fr:
                s0 = k
                while k < T and frames[k] == fr:
                    k += 1
                wins.append((s0, k))
            else:
                k += 1
        kf = []
        on0 = wins[0][0] == 0
        kf.append(("0%", 1 if on0 else 0))
        for a, b in wins:
            if a:
                kf.append((f"{a / T * 100:.3f}%", 1))
            if b < T:
                kf.append((f"{b / T * 100:.3f}%", 0))
        kf.append(("100%", kf[-1][1]))
        name = f"e{i}f{j}"
        css.append(f"@keyframes {name}{{{''.join(f'{p}{{opacity:{v}}}' for p, v in kf)}}}.e{i} .f{j}{{animation:{name} {T * tick}ms step-end infinite}}")
        cells = dict(fr)
        groups.append(f'<g class="f f{j}{" rest" if j == 0 else ""}">{rects(cells)}</g>')
    W, H = sc.W, sc.H
    cell = 10
    ground = f'<rect x="0" y="16" width="{W}" height="0.1" fill="var(--line)"/>'
    body = ground + "".join(groups)
    mk = lambda: f'<svg class="px" width="{W * cell}" height="{H * cell}" viewBox="0 0 {W} {H}" xmlns="http://www.w3.org/2000/svg" shape-rendering="crispEdges" role="img" aria-label="{title}">{body}</svg>'
    # standalone animated file (light)
    standalone = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W * cell}" height="{H * cell}" viewBox="0 0 {W} {H}" shape-rendering="crispEdges" '
                  f'style="color:#111;--acc:#ea580c;--bg:#fff;--line:#e6e6e4;background:#fff"><style>.f{{opacity:0}}{"".join(css)}'
                  f'@media (prefers-reduced-motion:reduce){{.f{{animation:none!important;opacity:0}}.f.rest{{opacity:1}}}}</style>'
                  f'<g class="e{i}">{body}</g></svg>')
    open(os.path.join(IMG, f"anim-{fn.__name__}.svg"), "w").write(standalone)
    secs = T * tick / 1000
    fig = f'''<figure class="anim e{i}{' star' if fn.__name__ == 'shuffle' else ''}">
  <div class="stage lt">{mk()}</div>
  <div class="stage dk">{mk()}</div>
  <figcaption><b>A{i} · {title}</b> <span>{secs:.1f} s loop · {T} ticks of {tick} ms · {len(order)} distinct frames</span><br>{note}{'<br><span class="fav-why"><b>Favourite</b> It tells the DataDeck story in one loop: an elephant that remembers, handling cards, keeping the deck in order.</span>' if fn.__name__ == 'shuffle' else ''}</figcaption>
</figure>''', "".join(css)
    return fig


rows = "\n".join(static_row(*s) for s in STATICS)
figs, css = zip(*(anim_block(i + 1, fn) for i, fn in enumerate(scenes.ALL)))

HTML = f'''<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>DataDeck square elephant</title>
<link rel="icon" href="img/block-favicon.svg">
<style>
@font-face{{font-family:Iosevka;src:url(fonts/iosevka-400.woff2) format("woff2");font-weight:400}}
@font-face{{font-family:Iosevka;src:url(fonts/iosevka-500.woff2) format("woff2");font-weight:500}}
@font-face{{font-family:Iosevka;src:url(fonts/iosevka-600.woff2) format("woff2");font-weight:600}}
:root{{--ink:#111;--mute:#6a6a6a;--line:#e6e6e4;--acc:#ea580c;--bg:#fff;--mono:Iosevka,ui-monospace,monospace;--sans:system-ui,-apple-system,"Segoe UI",sans-serif}}
*{{box-sizing:border-box}}
body{{margin:0;background:#fff;color:var(--ink);font:14px/1.55 var(--sans)}}
main{{max-width:1240px;margin:0 auto;padding:40px 24px 64px}}
header.top{{display:flex;justify-content:space-between;gap:16px;border-bottom:1px solid var(--ink);padding-bottom:10px;font:500 13px var(--mono)}}
header.top span{{color:var(--mute);font-weight:400}}
.intro{{max-width:780px;margin:20px 0 8px}}
h2{{font:500 13px var(--mono);margin:48px 0 6px;padding-bottom:8px;border-bottom:1px solid var(--line);display:flex;justify-content:space-between;gap:16px}}
h2 span{{color:var(--mute);font-weight:400;text-align:right}}
.lt{{--bg:#fff;--acc:#ea580c;--line:#e6e6e4;color:#111;background:#fff}}
.dk{{--bg:#0e0e0e;--acc:#fb923c;--line:#2a2a2a;color:#ededed;background:#0e0e0e;border-color:#0e0e0e!important}}
.row{{display:grid;grid-template-columns:190px 150px 150px 1fr 130px;grid-template-areas:"l a b n f" "l s s s s";gap:14px 18px;padding:22px 0;border-bottom:1px solid var(--line);align-items:start}}
.lbl{{grid-area:l;font:12px/1.5 var(--mono)}}.lbl b{{display:block;font-weight:500;font-size:13px}}.lbl span{{color:var(--mute)}}
.row>.tile.lt{{grid-area:a}}.row>.tile.dk{{grid-area:b}}.navs{{grid-area:n}}.favs{{grid-area:f}}.says{{grid-area:s}}
.tile{{width:150px;height:150px;display:grid;place-items:center;border:1px solid var(--line)}}
.navs{{display:flex;flex-direction:column;gap:8px}}
.nav{{display:flex;align-items:center;gap:12px;height:48px;padding:0 14px;border:1px solid var(--line)}}
.nav .wm{{font:500 14px var(--mono);letter-spacing:.22em}}
.nav em{{margin-left:auto;font:normal 12px var(--sans);color:var(--mute)}}.nav.dk em{{color:#8a8a8a}}
.favs{{display:flex;flex-direction:column;gap:8px}}
.fv{{display:flex;align-items:center;gap:14px;padding:8px 10px;border:1px solid var(--line)}}
.favs small{{font:11px var(--mono);color:var(--mute)}}
svg.px{{shape-rendering:crispEdges;display:block}}
.says{{margin:0;font-size:13px;color:#333;max-width:820px}}.says p{{margin:0}}
.fav-why{{color:var(--acc)!important}}.fav-why b,.star .lbl b::after{{font:500 11px var(--mono);letter-spacing:.08em;text-transform:uppercase}}
.says .fav-why{{margin-top:4px;color:#9a3a07!important}}
.star .lbl b::after{{content:"Favourite";display:block;color:#c2410c;margin-top:2px}}
.anims{{display:grid;grid-template-columns:1fr 1fr;gap:32px 28px;margin-top:20px}}
.anim{{margin:0}}
.stage{{display:grid;place-items:center;padding:14px 0;border:1px solid var(--line)}}.stage+.stage{{border-top:0}}
.anim .f{{opacity:0}}
.anim figcaption{{font-size:13px;margin-top:8px;color:#333}}.anim figcaption b{{font:500 13px var(--mono);color:var(--ink)}}.anim figcaption span{{color:var(--mute);font:12px var(--mono)}}
.anim figcaption .fav-why{{color:#9a3a07!important;font:13px var(--sans)}}
.anim.star figcaption>b::after{{content:"  · favourite";color:#c2410c}}
.picks{{max-width:820px;padding-left:18px}}.picks li{{margin:4px 0}}
{"".join(css)}
@media (prefers-reduced-motion:reduce){{.anim .f{{animation:none!important;opacity:0}}.anim .f.rest{{opacity:1}}}}
@media (max-width:900px){{.row{{grid-template-columns:1fr 1fr;grid-template-areas:"l l" "a b" "n n" "f f" "s s"}}.anims{{grid-template-columns:1fr}}.stage svg{{width:100%;height:auto}}}}
</style></head>
<body><main>
<header class="top">DataDeck · the square elephant <span>exploration, not the chosen mark · 30 Nov 2026</span></header>
<p class="intro">Mark 8 from round 2, developed as Rufus asked: squarer, flatter on top, turned right and left and three-quarter, and in motion, picking up slabs of data with its trunk. Every elephant here is whole square cells on an integer grid, so it stays exact at 16 and 32 px. The chosen DataDeck mark is still the fanned hand; this is a mascot or animated character. Ink only, with DataHub orange for the card it carries.</p>
<h2>1 · Ten static elephants <span>hero on white and near-black · nav beside DATADECK in Iosevka 500 · favicon at actual 32 and 16 px</span></h2>
{rows}
<h2>2 · In motion <span>SVG + CSS: whole frames switched with step-end keyframes, one cell per tick, nothing tweened · loops · prefers-reduced-motion shows a still</span></h2>
<div class="anims">
{"".join(figs)}
</div>
<h2>3 · Favourites <span>three picks</span></h2>
<ul class="picks">
<li><b>3 · Block</b>: the squarest elephant that still reads as one, and exact at 16 px; the base for everything else here.</li>
<li><b>10 · Trunk up, with card</b>: the mascot pose; the elephant is doing the job, holding a piece of data.</li>
<li><b>A1 · Cut the deck</b>: the whole DataDeck idea in one calm loop: pick up, turn, stack, keep the order.</li>
</ul>
<p class="intro" style="color:var(--mute);font-size:12px">Built by <code>build.py</code> from the ASCII grids in <code>arts.py</code> (statics) and <code>scenes.py</code> (animation scripts, engine in <code>anim.py</code>). Standalone SVGs in <code>img/</code>, including each animation as a self-contained file.</p>
</main></body></html>
'''
open(os.path.join(HERE, "index.html"), "w").write(HTML)
print("ok", len(HTML) // 1024, "KB")
