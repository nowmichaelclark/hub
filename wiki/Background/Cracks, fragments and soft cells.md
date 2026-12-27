# Cracks, fragments and soft cells

---

**Cracks, fragments and soft cells** are three ways in which nature divides space into pieces that fit. Cracks cut land and rock into plates. Fragments are the stones that fall out, and on average they have the faces and corners of a cube. **Soft cells** fill space with no sharp corners at all, as in shells and living tissue, and got their name and theory in 2024.

A few averages tell the kinds apart: how many corners a piece has and how many pieces meet at a point. A generator can aim at them. Halving a block again and again gives stones that match measured ones, and a rule for bending edges turns any wall of polyhedra into a soft one.

**Contents**

- 1 Two numbers for any division
- 2 Cracks in a surface
  - 2.1 From T to Y
  - 2.2 Sizes
  - 2.3 Making them
- 3 Stones
  - 3.1 The average stone is a cube
  - 3.2 Breaking by program
- 4 Soft cells
  - 4.1 In the plane
  - 4.2 In space
  - 4.3 Curved walls and sponges
- 5 See also
- 6 References

## Two numbers for any division

Gábor Domokos, Douglas Jerolmack, Ferenc Kun and János Török describe a division by two averages: `v`, the corners of a piece, and `n`, the corners that meet at a point.[1] A third number, `p`, is the share of points where only corners meet. At the other points a corner touches the middle of an edge or a face of its neighbor, as in a brick wall. In the plane the three are tied together:[1]

`v = 2n / (n - p - 1)`

Two kinds are common in the plane. Long cuts that cross or end on each other give pieces with four corners on average, whatever the angles, with `n` from 2 to 4. Cells that grow from centers, as in a [[Voronoi diagram|Background/Voronoi diagrams]], have six corners, and three meet at each point.[1] The plates of the Earth's crust come close to the second kind, with 5.8 corners and 3.0 plates at a point.[1]

## Cracks in a surface

### From T to Y

Drying mud cracks one line at a time. A new crack is drawn to an older one and meets it at a right angle, which gives T-shaped junctions and pieces with four sides.[2] If the mud gets wet and dries again, cracks return to nearly the same places, but at a quarter to a third of the junctions the order changes each time, and each junction moves a little. After a few cycles the angles approach 120 degrees and the T has become a Y.[2] The same change happens in cooling lava, where the pattern moves inward with the cooling front, and in frozen ground.[2] The mean number of neighbors is six in both patterns, so the junctions tell them apart: T with right angles, or Y with 120 degrees.[2]

The junctions move most in the first three or four cycles, and the angles go on evening out after that.[2] For a generator the share of T junctions is therefore an age: fresh mud has right angles, and old, often wetted ground has hexagons.

### Sizes

The spacing of cracks follows from the thickness `h` of the layer that shrinks, because a crack relieves the stress only within a distance of about `h`. A soft layer on a hard base ends with a spacing of about three times its thickness.[2] Columns of lava measure 10 to 100 cm across, and [[ice wedges|Background/Self-organized ground patterns]] in frozen ground are a few tens of meters apart.[2]

### Making them

```text
T pattern (fresh):
    start with one piece; repeat until all pieces are small enough:
        choose a piece, larger ones first
        cut it straight across its longest direction, near the middle,
        with some scatter; the cut ends at the borders of the piece
Y pattern (old):
    place points evenly, take their Voronoi diagram,
    and move each point to the center of its cell one to three times
in between: start with the T pattern and move each junction in small
    steps toward the place where its three cracks meet at 120 degrees
```

The first method needs no knowledge of other pieces, so it works inside each block of an endless world as long as the blocks agree on their outer cracks.

## Stones

### The average stone is a cube

If a block is cut by many random planes, the averages for its pieces approach six faces and eight corners, though few of the pieces look like cubes.[1] The authors measured 556 pieces of broken dolomite and found 6.63 faces and 8.93 corners.[1] They also simulated all kinds of load on a material. Pieces like boxes were by far the most common result, prisms like columns appeared in a narrow range, and Voronoi cells with their 15.5 faces and 27 corners only when a block is pulled apart evenly in all directions.[1]

For generated stones the lesson is plain. A Voronoi cell, the usual choice of programs, has far too many faces for a broken stone. It suits bubbles, and columns of cooled lava when it is drawn in the plane.

### Breaking by program

In the break model of the paper each piece, at each step, either breaks in two or stays whole, by chance. The cut tends to pass near the middle, across the longest direction. The best fit to the measured stones gives 6.58 faces and 8.74 corners.[1] Cutting a convex piece by a plane is short to program:

```text
cut(piece, plane):
    for each face: walk around its corners;
        keep those on the chosen side,
        add a new corner where an edge crosses the plane
    the new corners, sorted by angle around their center, form the cut face
```

Cuts across the longest direction give stockier stones, and cuts in random directions give more splinters. Layers and joints are added by letting some planes keep a fixed direction. Wear in water or wind then rounds the corners, see [[Procedural rock formations|Background/Procedural rock formations]].

## Soft cells

### In the plane

How few sharp corners can the pieces of a division have? In the plane it is at least two for each cell on average. Gábor Domokos, Ákos Horváth and Krisztina Regős proved this in 2023, and Gergely Ambrus and Dorottya Dancsó gave a shorter proof in 2026.[4] In 2024 the first group, with Alain Goriely, turned to space and described how to bend edges.[3] Two is reached by bending edges. At each point where edges meet, choose one line. Turn all edges at this point until they leave along this line, some one way and some the other. Every cell there then has either a smooth border or a thin tip.[3]

For a grid of squares the upright edges stay straight. Each level edge leaves its left end upward and arrives at its right end from below, so it becomes a soft S. As a curve with the ends `P` and `Q` and a strength `s`:

`x(t) = (1-t)^3 P + 3 (1-t)^2 t (P + s up) + 3 (1-t) t^2 (Q - s up) + t^3 Q`

The tiles look like scales or quilted cloth, still all have the same shape and still fit without gaps. A grid of hexagons or bricks works in the same way.

### In space

In space cells need no corner at all.[3] The same bending works for a stack of cubes and for the other shapes that fill space as the cells of a regular grid.[3] Ambrus and Dancsó proved in 2026 that every ordinary division of space into polyhedra can be softened completely.[4] The chambers of the nautilus shell are close to such a cell. The chambers of an ammonite are soft too, but do not fill space.[3]

The authors also give a number for softness, `r * sqrt(2 pi / A)`, where `A` is the surface area and `r` a rolling radius: the size of the disks that can roll along both sides of the surface's sections everywhere. A sphere has 0.71.[3]

### Curved walls and sponges

Cells made by the first method have protruding edges. A paper of May 2026 finds all soft divisions that belong to a given grid, and some have no such edges.[5] Some of these are building blocks of the endless curved surfaces of Hermann Schwarz and of the [[gyroid|Background/Gyroids]]. A continuous family of space-filling cells links the Schwarz cells to the one that Lord Kelvin proposed for foam.[5]

## See also

- [[Voronoi diagrams|Background/Voronoi diagrams]]
- [[Procedural rock formations|Background/Procedural rock formations]]
- [[Rock landforms in nature|Background/Rock landforms in nature]]
- [[Aperiodic tilings|Background/Aperiodic tilings]]
- [[Self-organized ground patterns|Background/Self-organized ground patterns]]
- [[Gyroids|Background/Gyroids]]

## References

1. Domokos, Gábor; Jerolmack, Douglas J.; Kun, Ferenc; Török, János (2020). ["Plato's cube and the natural geometry of fragmentation"](https://pmc.ncbi.nlm.nih.gov/articles/PMC7414180/). *Proceedings of the National Academy of Sciences*. 117 (31): 18178–18185. doi:10.1073/pnas.2001037117.
2. Goehring, Lucas (2013). ["Evolving fracture patterns: columnar joints, mud cracks, and polygonal terrain"](https://ar5iv.labs.arxiv.org/html/1211.6762). *Philosophical Transactions of the Royal Society A*. Read as the author's version, arXiv:1211.6762.
3. Domokos, Gábor; Goriely, Alain; Horváth, Ákos G.; Regős, Krisztina (2024). ["Soft cells and the geometry of seashells"](https://ar5iv.labs.arxiv.org/html/2402.04190). *PNAS Nexus*. 3 (9): pgae311. Read as the authors' version, arXiv:2402.04190.
4. Ambrus, Gergely; Dancsó, Dorottya (2026). ["Softening Locally Polyhedral Tilings"](https://link.springer.com/article/10.1007/s00332-026-10320-5). *Journal of Nonlinear Science*. 36: 105. doi:10.1007/s00332-026-10320-5.
5. Domokos, Gábor; Goriely, Alain; Horváth, Ákos G.; Regős, Krisztina (2026). ["Soft cells, Kelvin's foam and the minimal surfaces of Schwarz"](https://ora.ox.ac.uk/objects/uuid:ce65b0c0-ab17-4ad7-ae64-b99fed414578). *Proceedings of the Royal Society A*. 482: 20250322. doi:10.1098/rspa.2025.0322. Read as the authors' version, arXiv:2412.04491.

*Categories: Geometry | Landforms | Procedural generation*
