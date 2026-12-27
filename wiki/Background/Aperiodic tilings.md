# Aperiodic tilings

---

An **aperiodic tiling** covers the plane without gaps and never repeats by sliding. The tiles look ordered, and any small piece of the pattern occurs again and again, but no shift brings the whole pattern onto itself. In 2023 a single shape was found that can tile only in this way, a question that had been open for decades. The *hat* needs mirrored copies, and its relative, the *spectre*, does not.

For generated worlds the pattern has a rare mix of properties. It is strict enough for a floor that was laid by someone, it has no visible period, and it uses one stone or a few. The tile at any place can be computed from a short address, without the tiles around it, so an endless floor costs almost no memory.

**Contents**

- 1 Tiles from tiles
- 2 One tile for all
  - 2.1 The hat
  - 2.2 The spectre
  - 2.3 Building a patch
- 3 Addresses
  - 3.1 Finding a neighbor
  - 3.2 Starting from a seed
  - 3.3 Neighbors by machine
- 4 A slice through a higher grid
- 5 Uses and limits
- 6 See also
- 7 References

## Tiles from tiles

Most aperiodic tilings can be built by substitution. Each kind of tile is replaced by a fixed group of smaller tiles, the group is enlarged, and the step is repeated. The two rhombs or the kite and dart of Roger Penrose are the best known examples.[1] The same rule read backward groups the tiles of a finished tiling into larger ones, and those into larger ones still.

The growth is exponential, so ten or so steps fill any area that a game needs. The number of tiles in a group after many steps is multiplied by a fixed factor with each step. For the spectre this is `4 + sqrt(15)`, about 7.87.[2]

## One tile for all

### The hat

David Smith, Joseph Samuel Myers, Craig Kaplan and Chaim Goodman-Strauss showed in 2023 that a 13-sided shape, the hat, tiles the plane but never with a period. It is made of eight kites, the pieces that appear when a hexagon is cut from its center to the middle of each side.[1] A tiling with hats needs some of them turned over.[2]

### The spectre

The same authors then removed that need. Their Tile(1,1) has 14 sides of equal length. It tiles only without a period if mirrored copies are not allowed. With its straight sides replaced by curves, it becomes a spectre, which cannot be combined with its mirror image at all.[2] The paper appeared in *Combinatorial Theory* in 2024.[2]

The proof uses two kinds of building block: a single spectre, and a pair of them that the authors call a mystic. In each step a spectre becomes one mystic and seven spectres, and a mystic becomes one mystic and six spectres, and all are mirrored in the process.[2] The number of tiles therefore grows from 1 to 9 and then to 71. With `s` spectres and `m` mystics, one step gives `7s + 6m` spectres and `s + m` mystics, and the growth factor above is the larger solution of `x^2 - 8x + 1 = 0`. The tiles appear in twelve directions.[2]

The corners of Tile(1,1) follow from its sides, each one unit long. With `q = sqrt(3)/2`, one way to write them is:

```text
(0, 0)        (1, 0)        (1.5, -q)       (1.5+q, 0.5-q)
(1.5+q, 1.5-q)  (2.5+q, 1.5-q)  (3+q, 1.5)    (3, 2)
(3-q, 1.5)    (2.5-q, 1.5+q)  (1.5-q, 1.5+q)  (0.5-q, 1.5+q)
(-q, 1.5)     (0, 1)
```

### Building a patch

The authors publish a program that draws patches of spectres, with its source under the BSD license.[3] It keeps nine kinds of cluster. Each kind is a list of eight or fewer smaller clusters with a rotation and a shift. To make the next level, the clusters are joined at four marked corners, and the whole is mirrored. A list of all tiles comes from walking down the levels, and since the upper steps are shared, this costs little more than one multiplication of small matrices for each tile.

## Addresses

### Finding a neighbor

Simon Tatham described in 2023 how to make a random piece of such a tiling with no picture of the whole.[1] Every tile gets an address, a list of labels: which child it is of its parent, which child the parent is of the next larger tile, and so on. To step across a side of a tile:

```text
neighbor(address, side):
    if the tile beyond is a child of the same parent:
        change the first label and stop
    find which side of the parent was crossed
    neighbor(rest of the address, that side)
    choose the child of the new parent that touches this side
```

Most steps change only the first label or two. The length of the address grows with the logarithm of the size of the area.[1] All positions can be held as whole numbers in a fitting system of coordinates, so no rounding error builds up and two computers agree exactly.[1]

### Starting from a seed

An address needs no end that is fixed in advance. When a step asks for a label that does not exist yet, the program draws one at random and keeps it. If the larger tile is drawn with the chance with which it occurs in the endless tiling, given the smaller one, every part of the plane is equally likely to be the piece on the screen.[1] In a generator the draws come from the seed. All places in the world then share the same upper labels, so the list of these labels is the whole description of the floor.

### Neighbors by machine

In a preprint of December 2025, Tatham shows that the rule for neighbors can be put into a finite-state transducer, a small machine that reads one address and writes the other. He gives such machines for the Penrose tilings, the Ammann-Beenker tiling with its squares and rhombs, the hat and the spectre.[4] An algorithm finds the machine for a tiling, and his compiled program handles a typical one in well under a second.[4]

## A slice through a higher grid

There is a second way to compute such tilings with no hierarchy. Many of them are slices through a periodic grid in more dimensions. Joshua Socolar showed in 2023 that tilings by hats are quasicrystals of this kind. Their repeating lengths are related by the golden mean, and the key points of the tiling can be found by projection from a grid in six dimensions.[5]

A slice gives a direct test for a single point: take the grid points near the plane and keep those that fall inside a fixed window. This makes it easy to place columns or lamps on the corners of a quasicrystal, each found from its own position.

## Uses and limits

Aperiodic tilings are hyperuniform when they are quasicrystals, like crystals, so a floor or a grove laid on one has no thin spots.[6] The method fits paving, stained glass, tiled roofs, the cracks of a cooled surface and the plan of a strange city. The pattern has a strong character of its own and does not look like something that grew.

A wall that has to follow the sides of a street or a room cuts the tiles at its border, because no straight line runs through a hat or spectre tiling along the sides. In [[wave function collapse|Background/Wave function collapse]] and similar methods, small sets of [[square tiles with colored edges|Background/Tilemaps and autotiling]] stay the easier choice where the tiles must carry different content.

## See also

- [[Tilemaps and autotiling|Background/Tilemaps and autotiling]]
- [[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]
- [[Voronoi diagrams|Background/Voronoi diagrams]]
- [[Grammars and rewriting|Background/Grammars and rewriting]]
- [[Constraint-based generation|Background/Constraint-based generation]]
- [[Cracks, fragments and soft cells|Background/Cracks, fragments and soft cells]]

## References

1. Tatham, Simon (April 10, 2023). ["Two algorithms for randomly generating aperiodic tilings"](https://www.chiark.greenend.org.uk/~sgtatham/quasiblog/aperiodic-tilings/). Retrieved December 27, 2026.
2. Smith, David; Myers, Joseph Samuel; Kaplan, Craig S.; Goodman-Strauss, Chaim (2024). ["A chiral aperiodic monotile"](https://escholarship.org/uc/item/4xn41982). *Combinatorial Theory*. 4 (2).
3. ["A chiral aperiodic monotile"](https://cs.uwaterloo.ca/~csk/spectre/). *University of Waterloo*. Retrieved December 27, 2026.
4. Tatham, Simon (2025). ["Finite-state transducers for substitution tilings"](https://arxiv.org/abs/2512.16595). Preprint, not yet reviewed. arXiv:2512.16595.
5. Socolar, Joshua E. S. (2023). ["Quasicrystalline structure of the hat monotile tilings"](https://arxiv.org/abs/2305.01174). *Physical Review B*. 108: 224109. Read as the author's version, arXiv:2305.01174.
6. Torquato, Salvatore (2018). ["Hyperuniform states of matter"](https://ar5iv.labs.arxiv.org/html/1801.06924). *Physics Reports*. Author's version.

*Categories: Geometry | Procedural generation | Tilings*
