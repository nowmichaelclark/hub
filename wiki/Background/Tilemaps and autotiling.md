# Tilemaps and autotiling

---

In 2D game development, a **tilemap** builds a level from a grid of small images, called tiles, taken from a shared tile set, and **autotiling** chooses the right tile for each cell from its neighbors, so that edges and corners between areas such as grass and water join up without the designer picking each piece by hand. Engines draw many tiles together, which keeps large levels fast to draw.

Autotiling rules compare each cell with its neighbors on the sides, at the corners or both. Sets that match only sides or only corners need 16 tiles for a transition between two terrains, while sets that match both need many more, though a common reduced set, the blob set, uses 47. A related idea, Wang tiles, uses tiles with labeled edges to fill large areas without visible repetition. The Godot engine draws tilemaps with its TileMapLayer node, which replaced the older TileMap node in Godot 4.3.

**Contents**

- 1 Tiles and tile sets
- 2 Autotiling
  - 2.1 Sides, corners or both
  - 2.2 The blob set
  - 2.3 Painting terrains
- 3 Wang tiles
- 4 Large maps
- 5 In Godot
- 6 See also
- 7 References

## Tiles and tile sets

The Godot engine's documentation describes a tile set as a collection of tiles that can be placed in a tilemap. Tiles usually come from a tile sheet, an image cut into a grid, and an atlas records which parts of that sheet are tiles. Besides squares, tiles can be isometric, square with every other row offset by half a tile, or hexagonal. A tile can carry more than its picture: collision shapes for physics, shapes for navigation, polygons that block light for shadows, and custom data such as the damage it deals per second or whether it can be destroyed.[1]

## Autotiling

### Sides, corners or both

Autotiling tags each tile with the terrain it expects at its edges and corners, and picks the tile whose tags fit the neighboring cells. The Tiled map editor's manual names three kinds of set. A corner set matches neighbors at the corners, and a complete set for two terrains has 16 tiles. An edge set matches at the sides, which suits roads, fences and platforms, and also needs 16 tiles for two terrains. A mixed set matches at both, and a complete mixed set for two terrains has 256 tiles.[2] Godot offers the same three matching modes, called match corners and sides, match corners and match sides, and its documentation calls the tags peering bits.[1]

### The blob set

Mixed sets can be smaller. Tiled's manual notes that reduced sets also work with mixed matching, such as the 47-tile blob set, and that with rotation allowed the blob set can shrink to 15 tiles.[2] The number 47 comes from counting. A cell has eight neighbors, which gives 256 combinations, but a corner neighbor changes the picture only when both sides next to it also match. Counting only the combinations that differ under that rule leaves 47.

### Painting terrains

With a terrain set defined, the editor picks tiles as the designer paints. Tiled's terrain brush chooses the right tiles and also updates the neighboring cells so that the changed area joins its surroundings. A terrain set can hold up to 254 terrains, and when the designer paints one terrain next to another that has no direct transition, Tiled inserts a terrain that connects them. Its manual's example paints dirt onto cobblestone and gets a band of sand between them.[2] Godot has two painting modes. The connect mode joins tiles to all their neighbors on the same layer, while the path mode joins only the tiles of one brush stroke, which gives the artist more control.[3]

## Wang tiles

Wang tiles are square tiles whose edges each carry a color, placed so that every shared edge has matching colors on both sides. They are named after the logician Hao Wang, who conjectured in 1961 that any set of such tiles that can cover the plane can do so in a repeating pattern, a conjecture later disproved. In a 2003 paper, Michael F. Cohen of Microsoft Research, with Jonathan Shade, Stefan Hiller and Oliver Deussen, used Wang tiles to generate textures and point patterns. They showed that as few as eight tiles, with two colors in each direction, can cover the plane without repeating. Their method fills rows from left to right, choosing at random among the tiles whose north and west edges match the tiles already placed. If each combination of those two edges has at least two tiles and the choices are random, the result never repeats.[4]

The authors filled each tile with patches of a source image, so that large areas of texture could be generated as needed without visible repetition. They also filled tiles with evenly spread random points, for uses such as placing objects, and adjusted the points near tile borders so that the pattern stayed even across edges.[4]

## Large maps

Tilemaps keep large levels cheap. Godot's documentation says that its tilemap nodes are optimized for drawing large numbers of tiles, which allows much larger levels than placing each tile as a separate sprite. It groups tiles into rendering quadrants, squares of tiles that are drawn together as one item, and a setting controls the size of each quadrant. When a layer sorts its tiles by height on the screen the tiles are grouped by their vertical position instead.[3]

## In Godot

Godot 4.3, released on August 15, 2024, replaced the layers of the old TileMap node with a separate TileMapLayer node for each layer, and the editor converts an old TileMap to TileMapLayer nodes in one click. The old node remains supported but deprecated.[5] Each layer holds one tile per cell, and layers can be stacked to separate background from foreground.[3] Godot's three terrain modes correspond to the 2 × 2, 3 × 3 and 3 × 3 minimal bitmask modes of its older 3.x versions.[1]

## See also

- [[Spatial partitioning|Background/Spatial partitioning]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Drawing only what changed|Background/Drawing only what changed]]
- [[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]
- [[Aperiodic tilings|Background/Aperiodic tilings]]

## References

1. ["Using TileSets"](https://docs.godotengine.org/en/stable/_sources/tutorials/2d/using_tilesets.rst.txt). *Godot Engine documentation*. Retrieved December 15, 2026.
2. ["Using Terrains"](https://doc.mapeditor.org/en/stable/manual/terrain/). *Tiled documentation*. Retrieved December 15, 2026.
3. ["Using TileMaps"](https://docs.godotengine.org/en/stable/_sources/tutorials/2d/using_tilemaps.rst.txt). *Godot Engine documentation*. Retrieved December 15, 2026.
4. Cohen, Michael F.; Shade, Jonathan; Hiller, Stefan; Deussen, Oliver (2003). ["Wang Tiles for Image and Texture Generation"](https://graphics.uni-konstanz.de/publikationen/Cohen2003WangTilesImage/Cohen2003WangTilesImage.pdf). Association for Computing Machinery. Retrieved December 15, 2026.
5. ["Godot 4.3"](https://godotengine.org/releases/4.3/). *Godot Engine*. Retrieved December 15, 2026.
