"""The link map: the wiki as a graph of its [[links]], and "What links here".

Standard library only. build.py calls it once per build:

- links(pages, find)  the pages that each page links to, read from the Markdown
                      the same way check.py reads them.
- backlinks(...)      the reverse: for each page, the pages that link to it.
- svg(pages, edges)   a static SVG drawing. A small force layout runs here, at
                      build time, with a fixed start, so the same wiki always gives
                      the same picture. The page needs no script, so it stays fast
                      on cheap, old phones.

Each dot is a page and a link to it. Its color is its group: the top folder
(Background, Ballad Falls, Broken Friends), or "The wiki" for the rest.
"""
import html
import math

from wikilib import MDLINK_RE, WIKILINK_RE, link_target, page_url, strip_code, wikilink_parts

ESC = html.escape

# group name, CSS class; the colors are in style.css (light and dark)
GROUPS = [("Background", "g1"), ("Ballad Falls", "g2"), ("Broken Friends", "g3"), ("The wiki", "g0")]

W, H = 1000, 900          # the drawing's own units; CSS scales it
FONT = 12                 # label size in those units


def group_of(page):
    top = page.path.split("/", 1)[0]
    return top if top in ("Background", "Ballad Falls", "Broken Friends") else "The wiki"


def links(pages, find):
    """{page path: set of linked page paths}, self-links and missing pages left out."""
    out = {}
    for page in pages:
        found = set()
        for m in WIKILINK_RE.finditer(strip_code(page.text)):
            found.add(wikilink_parts(m.group(1))[1])
        for m in MDLINK_RE.finditer(strip_code(page.text)):
            raw = m.group(3)
            if raw.startswith("/") and not raw.startswith(("//", "/-/")):
                found.add(raw)
        targets = set()
        for raw in found:
            path, _ = link_target(raw if raw.startswith("/") else "/" + raw)
            if "/a/" in path:          # an attachment: path/a/file
                path = path.rsplit("/a/", 1)[0]
            t = find(path)
            if t is not None and t.path != page.path:
                targets.add(t.path)
        out[page.path] = targets
    return out


def backlinks(out_links):
    back = {p: set() for p in out_links}
    for src, targets in out_links.items():
        for t in targets:
            back.setdefault(t, set()).add(src)
    return back


def layout(nodes, edges, rounds=400):
    """nodes: [(path, group)]. A force layout in the manner of d3-force: links pull, every pair pushes,
    a weak pull to the middle. Starts each group in its own sector of a circle.
    Returns {node: (x, y)} in arbitrary units."""
    n = len(nodes)
    idx = {k: i for i, (k, _) in enumerate(nodes)}
    deg = [0] * n
    pairs = []
    for a, b in edges:
        i, j = idx[a], idx[b]
        pairs.append((i, j))
        deg[i] += 1
        deg[j] += 1
    order = {g: k for k, (g, _) in enumerate(GROUPS)}
    groups = [order[g] for _, g in nodes]
    # start: groups in sectors, pages spread inside each sector
    x, y = [0.0] * n, [0.0] * n
    for g in range(len(GROUPS)):
        members = [k for k in range(n) if groups[k] == g]
        for m, k in enumerate(members):
            ang = 2 * math.pi * (g + (m + 0.5) / max(1, len(members))) / len(GROUPS)
            r = 60 + 140 * ((m * 0.618) % 1)
            x[k], y[k] = r * math.cos(ang), r * math.sin(ang)
    vx, vy = [0.0] * n, [0.0] * n
    alpha, decay = 1.0, 1 - 0.001 ** (1 / rounds)
    dist, charge = 70.0, -260.0
    for _ in range(rounds):
        # links: strength 1/min(degree), as d3 does, so hub pages do not crush the rest
        for i, j in pairs:
            dx = x[j] + vx[j] - x[i] - vx[i]
            dy = y[j] + vy[j] - y[i] - vy[i]
            d = math.hypot(dx, dy) or 1e-6
            s = 1 / min(deg[i], deg[j])
            f = (d - dist) / d * alpha * s
            bias = deg[i] / (deg[i] + deg[j])
            vx[j] -= dx * f * bias
            vy[j] -= dy * f * bias
            vx[i] += dx * f * (1 - bias)
            vy[i] += dy * f * (1 - bias)
        # every pair pushes apart
        for i in range(n):
            for j in range(i + 1, n):
                dx, dy = x[j] - x[i], y[j] - y[i]
                d2 = dx * dx + dy * dy
                if d2 < 1:
                    dx, dy, d2 = 1.0, 0.0, 1.0
                f = charge * alpha / d2
                vx[i] += dx * f
                vy[i] += dy * f
                vx[j] -= dx * f
                vy[j] -= dy * f
        # a weak pull to the middle keeps pages with no links in the picture
        for i in range(n):
            vx[i] -= x[i] * 0.02 * alpha
            vy[i] -= y[i] * 0.02 * alpha
        for i in range(n):
            vx[i] *= 0.6
            vy[i] *= 0.6
            x[i] += vx[i]
            y[i] += vy[i]
        alpha -= alpha * decay
    return {nodes[k][0]: (x[k], y[k]) for k in range(n)}


def _label_box(x, y, r, text, side, shift=0.0):
    """The box of a label on side "right", "left", "below" or "above" of a dot. A shift
    moves a right or left label down (or up, if negative), and a below or above label
    to the right (or left)."""
    w = len(text) * FONT * 0.56
    if side == "right":
        return (x + r + 3, y + shift - FONT * 0.7, x + r + 3 + w, y + shift + FONT * 0.4)
    if side == "left":
        return (x - r - 3 - w, y + shift - FONT * 0.7, x - r - 3, y + shift + FONT * 0.4)
    if side == "below":
        return (x + shift - w / 2, y + r + 2, x + shift + w / 2, y + r + 2 + FONT)
    return (x + shift - w / 2, y - r - 2 - FONT, x + shift + w / 2, y - r - 2)


def _hits(a, b):
    return a[0] < b[2] and b[0] < a[2] and a[1] < b[3] and b[1] < a[3]


def svg(pages, out_links, back):
    """The SVG for the link map page. Returns (svg markup, number of links)."""
    pages = sorted(pages, key=lambda p: p.path)
    by_path = {p.path: p for p in pages}
    edges = sorted({tuple(sorted((a, b))) for a, ts in out_links.items() for b in ts})
    deg = {p.path: 0 for p in pages}
    for a, b in edges:
        deg[a] += 1
        deg[b] += 1
    # a hub links to more than half of the other pages (today: Map). It stays out of the
    # force layout, which it would pull into one knot; it sits above the drawing, and
    # its lines are faint
    hubs = sorted((k for k, d in deg.items() if d > (len(pages) - 1) / 2), key=lambda k: -deg[k])
    # a page whose only links are to a hub would float away; it sits in the band too
    inner = [e for e in edges if e[0] not in hubs and e[1] not in hubs]
    linked = {k for e in inner for k in e}
    band = hubs + sorted((p.path for p in pages if p.path not in hubs and p.path not in linked),
                         key=lambda k: by_path[k].title.lower())
    rest = [p for p in pages if p.path not in band]
    pos = layout([(p.path, group_of(p)) for p in rest], inner)

    # fit into the box, with room for labels at the sides and a band at the top for hubs
    pad_x, pad_y = 120, 30
    top = pad_y + (40 if band else 0)
    xs = [v[0] for v in pos.values()] or [0]
    ys = [v[1] for v in pos.values()] or [0]
    sx = (W - 2 * pad_x) / ((max(xs) - min(xs)) or 1)
    sy = (H - top - pad_y) / ((max(ys) - min(ys)) or 1)
    # each axis fills its own side of the box: a little stretch, and room for labels
    pt = {k: (pad_x + (v[0] - min(xs)) * sx, top + (v[1] - min(ys)) * sy) for k, v in pos.items()}
    # then push apart dots that sit closer than two lines of text, as d3's collide force
    # does, so that more labels find a free place
    keys = sorted(pt)
    for _ in range(80):
        moved = False
        for i, a in enumerate(keys):
            for b in keys[i + 1:]:
                (x1, y1), (x2, y2) = pt[a], pt[b]
                dx, dy = x2 - x1, (y2 - y1) * 1.8      # labels are wide, so rows need more room
                d = math.hypot(dx, dy)
                gap = FONT * 2.6
                if d >= gap:
                    continue
                if d < 1e-6:
                    dx, dy, d = 1.0, 0.0, 1.0
                push = (gap - d) / 2 / d
                pt[a] = (x1 - dx * push, y1 - dy * push / 1.8)
                pt[b] = (x2 + dx * push, y2 + dy * push / 1.8)
                moved = True
        for k in keys:
            x, y = pt[k]
            pt[k] = (min(max(x, pad_x), W - pad_x), min(max(y, top), H - pad_y))
        if not moved:
            break
    for i, k in enumerate(band):
        pt[k] = (W / 2 + (i - (len(band) - 1) / 2) * 160, pad_y)
    rad = {k: 4 + 1.6 * math.sqrt(d) for k, d in deg.items()}

    cls = dict(GROUPS)
    parts = [f'<svg class="linkmap" viewBox="0 0 {W} {H}" role="img" aria-labelledby="linkmap-t">'
             f'<title id="linkmap-t">The pages of the wiki as dots, and their links as lines</title>'
             '<g class="edges">']
    for a, b in edges:
        (x1, y1), (x2, y2) = pt[a], pt[b]
        hub = ' class="hub"' if a in hubs or b in hubs else ""
        parts.append(f'<line{hub} x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}"/>')
    parts.append("</g>")

    # labels: the best-linked pages choose first; a label that would cover another goes
    # to the other side, then below, then above; a page with no free place has no label
    # (its name is still in the dot's tooltip and in the list under the map)
    boxes = [(x - rad[k], y - rad[k], x + rad[k], y + rad[k]) for k, (x, y) in pt.items()]
    labels = {}
    for k in sorted(pt, key=lambda k: (-deg[k], k)):
        x, y = pt[k]
        prefer = ["right", "left"] if x < W * 0.6 else ["left", "right"]
        w = len(by_path[k].title) * FONT * 0.56
        tries = [(sd, 0.0) for sd in prefer + ["below", "above"]]
        tries += [(sd, m * FONT) for m in (-1, 1, -2, 2) for sd in prefer]
        tries += [(sd, m * w / 3) for m in (-1, 1) for sd in ("below", "above")]
        own = (x - rad[k], y - rad[k], x + rad[k], y + rad[k])
        for side, shift in tries:
            box = _label_box(x, y, rad[k], by_path[k].title, side, shift)
            if box[0] < 2 or box[2] > W - 2 or box[1] < 2 or box[3] > H - 2:
                continue
            if not any(_hits(box, b) for b in boxes if b != own):
                labels[k] = (side, box)
                boxes.append(box)
                break

    parts.append('<g class="nodes">')
    for p in pages:
        x, y = pt[p.path]
        r = rad[p.path]
        n_in = len(back.get(p.path, ()))
        tip = f"{p.title} ({group_of(p)}): links to {len(out_links.get(p.path, ()))}, linked from {n_in}"
        lab = ""
        if p.path in labels:
            side, box = labels[p.path]
            anchor = {"right": "start", "left": "end"}.get(side, "middle")
            tx = {"right": box[0], "left": box[2]}.get(side, (box[0] + box[2]) / 2)
            ty = box[3] - FONT * 0.12 if side in ("below", "above") else box[3] - FONT * 0.05
            lab = f'<text x="{tx:.1f}" y="{ty:.1f}" text-anchor="{anchor}">{ESC(p.title)}</text>'
        parts.append(f'<a href="{page_url(p.slug)}" class="{cls[group_of(p)]}"><title>{ESC(tip)}</title>'
                     f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r:.1f}"/>{lab}</a>')
    parts.append("</g></svg>")
    return "".join(parts), len(edges), [by_path[k].title for k in hubs]


def page_body(pages, out_links, back):
    """The <article> of the link map page: the drawing, a legend, and the same
    facts as a list, for screen readers and for small screens."""
    drawing, n_edges, hubs = svg(pages, out_links, back)
    hub_note = (f' {" and ".join(ESC(h) for h in hubs)} {"links" if len(hubs) == 1 else "link"} to most pages, '
                f'so {"it sits" if len(hubs) == 1 else "they sit"} at the top, with faint lines.') if hubs else ""
    legend = "".join(f'<li><span class="dot {c}"></span>{ESC(g)}</li>' for g, c in GROUPS)
    lists = []
    for g, c in GROUPS:
        members = sorted((p for p in pages if group_of(p) == g), key=lambda p: p.title.lower())
        if not members:
            continue
        items = "".join(
            f'<li><a href="{page_url(p.slug)}">{ESC(p.title)}</a> '
            f'<span class="dim">links to {len(out_links.get(p.path, ()))}, linked from {len(back.get(p.path, ()))}</span></li>'
            for p in members)
        lists.append(f'<h3><span class="dot {c}"></span>{ESC(g)}</h3><ul>{items}</ul>')
    return (f'<article class="page"><h1>Link map</h1>'
            f'<p>Each dot is a page of this wiki, and each line is a link between two pages. '
            f'A bigger dot has more links. Click a dot to open its page. '
            f'There are {len(pages)} pages and {n_edges} links.{hub_note} '
            f'On a phone, zoom in to read the names, or use the list under the map.</p>'
            f'<ul class="legend">{legend}</ul>'
            f'<div class="linkmap-wrap">{drawing}</div>'
            f'<h2>The pages and their links</h2>{"".join(lists)}</article>')
