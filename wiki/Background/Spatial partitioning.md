# Spatial partitioning

---

In game programming and collision detection, **spatial partitioning** is the practice of storing objects in a structure arranged by their position, so that a program can find the objects near a point or near each other without testing every object against every other. Without it, the number of pair tests grows with the square of the number of objects. With it, the program tests only objects that share a region of space.

The common structures differ in how they divide space. A uniform grid cuts space into cells of one size, and a spatial hash stores such cells in a hash table so that the grid needs no fixed bounds. Quadtrees split crowded cells into four smaller ones. Trees of bounding volumes, such as the dynamic tree of the Box2D physics engine, group objects by their own extents rather than by fixed lines. Sweep and prune sorts the extents of objects along each axis. The best choice depends on how many objects there are, how their sizes vary, how evenly they spread and how much they move.

**Contents**

- 1 The problem
- 2 Kinds of partition
- 3 Uniform grids
- 4 Spatial hashing
- 5 Quadtrees and other trees
- 6 Bounding volume hierarchies
- 7 Sweep and prune
- 8 Choosing a structure
- 9 See also
- 10 References

## The problem

Robert Nystrom explains the problem in the "Spatial Partition" chapter of his book *Game Programming Patterns*, using a battle in which each unit attacks nearby enemies. Testing every pair of units takes work that grows with the square of the number of units. In his simplest example, a line of units sorted by position, a binary search finds the nearby units, which cuts the cost a great deal.[1] A structure that answers "what is near here" in this way is called a spatial partition.

In physics engines the same step is called the broad phase. Jonathan Cohen and his coauthors at the University of North Carolina described a broad phase that passes only pairs with overlapping bounding boxes to an exact and slower test. They report that this brings the number of pairs from the square of the number of objects down to roughly the number of objects plus the number of pairs that are actually close.[2]

## Kinds of partition

Nystrom sorts spatial partitions along two lines. A flat partition, such as a grid, divides space into one level of regions, while a hierarchical partition divides space into a few regions and then divides again any region that holds too many objects. Flat partitions are simpler and use a fixed amount of memory. Hierarchical ones cope better with empty and crowded areas, but cost more to update.[1]

The second line is whether the boundaries depend on the objects. Some partitions use fixed boundaries, which makes adding objects one at a time simple. Others pick their boundaries from the current set of objects, which balances the load between regions but makes a moving object more expensive to handle.[1]

## Uniform grids

A uniform grid lays cells of one fixed size over the world. In Nystrom's example, each cell keeps a list of the units whose positions fall inside it, and the game then compares units only within a cell. When an attack can reach past the edge of a cell, each cell must also check its neighbors, and checking half of the neighboring cells covers each pair once. A unit that moves to another cell is removed from the old cell's list and added to the new one.[1]

A grid wastes effort when objects are spread unevenly. Crowded cells hold long lists and slow the game, while empty cells still take memory. Nystrom also notes that cells that are too small make the loop over cells itself expensive.[1]

## Spatial hashing

A spatial hash keeps the cells of a grid in a hash table instead of a full array. Matthias Teschner and his coauthors at ETH Zurich described the method for deformable objects at the Vision, Modeling, and Visualization conference in November 2003. The integer coordinates of a cell are combined with three large prime numbers by multiplication and exclusive or, and the result, taken modulo the table size, gives an index into a table. Because space is divided only implicitly, the method needs no bounding box for the whole scene and no step to compute one in advance.[3]

The same paper found that cell size had more effect on speed than table size or the choice of hash function. Large cells put many objects at each index, while cells much smaller than an object make that object touch many cells, and the authors concluded that a cell should match the average edge length of the shapes being tested. Different cells can share an index, which slows the search, and a larger table makes this rarer. Rather than clearing the table each step, their implementation stamps entries with a time and ignores old ones. They report collision tests for up to 20,000 tetrahedrons at about 15 times a second on a 1.8 GHz Pentium 4.[3]

## Quadtrees and other trees

A quadtree is a hierarchical partition for two dimensions. Nystrom describes it as a square of space that splits into four smaller squares once it holds more than a set number of objects, and each of those squares can split again in the same way. Because the split lines always fall in fixed places, adding one object can cause at most one split.[1]

Binary space partitions and k-d trees also divide space recursively, but they choose each split so that each half holds about the same number of objects. Nystrom writes that this gives balanced trees, at the cost of counting objects to place each split, and that these structures suit static geometry.[1]

## Bounding volume hierarchies

A bounding volume hierarchy groups objects rather than space. Each object gets a simple bounding shape, and the shapes are gathered into a tree in which each node bounds all the objects below it. Nystrom describes it as a structure fitted to the particular set of objects in a world.[1]

The Box2D physics engine, version 3.2, uses such a tree for its collision shapes. Its documentation describes the dynamic tree as a binary tree of axis-aligned bounding boxes, whose leaves are proxies that each hold one box and one collision object. The nodes live in a pool and refer to each other by index rather than by pointer. To move a proxy, the tree removes it and inserts it again with its new box. The tree answers queries for boxes that overlap a given box, ray casts and swept boxes, and it can be used apart from the rest of the physics engine.[4]

## Sweep and prune

Sweep and prune, also called sort and sweep, was part of the I-COLLIDE system presented by Cohen, Ming Lin, Dinesh Manocha and Madhav Ponamgi at the 1995 Symposium on Interactive 3D Graphics. Each object is enclosed in an axis-aligned box, and each box is projected onto each axis as an interval. Two boxes overlap only if their intervals overlap on every axis, so the method keeps one sorted list of interval ends for each axis.[2]

The method relies on objects moving little between frames, which the authors call temporal coherence. Each frame keeps the sorted lists from the previous frame and updates the values in them, so the lists are already nearly sorted, and insertion sort then runs in expected linear time. Pairs whose overlap changes are found from the swaps that the sort makes. In the worst case the number of swaps can grow with the square of the number of objects, though the paper notes a very small constant factor.[2]

## Choosing a structure

Nystrom names several costs to weigh. Every partition takes extra memory for its own records, trading memory for speed. Moving objects are cheap in a fixed partition, but in a partition whose boundaries follow the objects, a move can force many other objects to change place. An uneven spread of objects suits a hierarchical partition better than a flat grid.[1]

Object size matters as well. The spatial hashing study ties the best cell size to the size of the shapes, so a world with objects of very different sizes fits one cell size poorly.[3] Sweep and prune depends on objects moving little from one frame to the next, so its cost rises with how much the order of objects changes.[2]

## See also

- [[Data-oriented design|Background/Data-oriented design]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Surface nets|Background/Surface nets]]
- [[Cheap physics in a large 3D world|Background/Cheap physics in a large 3D world]]

## References

1. Nystrom, Robert. ["Spatial Partition"](https://gameprogrammingpatterns.com/spatial-partition.html). *Game Programming Patterns*. Retrieved December 13, 2026.
2. Cohen, Jonathan D.; Lin, Ming C.; Manocha, Dinesh; et al. (1995). ["I-COLLIDE: An Interactive and Exact Collision Detection System for Large-Scale Environments"](https://www.cs.princeton.edu/courses/archive/spr01/cs598b/papers/cohen95.pdf). *Proceedings of the 1995 Symposium on Interactive 3D Graphics*. Retrieved December 13, 2026.
3. Teschner, Matthias; Heidelberger, Bruno; Müller, Matthias; et al. (November 2003). ["Optimized Spatial Hashing for Collision Detection of Deformable Objects"](https://cgweb.informatik.uni-freiburg.de/publications/2003_VMV_collisionDetectionHashing.pdf). *Vision, Modeling, and Visualization 2003*. Retrieved December 13, 2026.
4. ["Dynamic Tree"](https://box2d.org/documentation/group__tree.html). *Box2D 3.2.0 Documentation*. Retrieved December 13, 2026.
