# Cracks and seams in generated meshes

---

In computer graphics, **cracks and seams** are faults along the line where two separately made pieces of a surface meet. A crack is a gap that shows what lies behind the surface. A seam is a visible line in a surface that may be closed, for example where the shading of two pieces differs. They are a common problem of generated worlds, because terrain and caves are built in blocks, at several levels of detail, and often by more than one system.

The causes fall into a few groups: two pieces that sample different data at their shared border, two pieces with a different number of vertices along it, and a mesh that closes the wrong corners inside one cell. The usual cures either make both sides compute the same border, add geometry that joins the two borders, or hide the gap behind extra geometry.

**Contents**

- 1 Blocks of equal resolution
- 2 Blocks of different resolution
  - 2.1 T-junctions
  - 2.2 Stitching and transition cells
  - 2.3 Skirts
  - 2.4 Morphing between levels
- 3 Faults inside one mesh
- 4 Seams in the shading
- 5 Holes cut in a terrain
- 6 See also
- 7 References

## Blocks of equal resolution

A block of terrain or cave can be meshed alone if it knows the values just outside its own border. The fast-surface-nets library for Rust shows the usual arrangement: a chunk of 16 cells on each side is passed in with one more cell of padding all around it, as a grid of 18 by 18 by 18 values.[1] The library makes no faces on the positive boundaries of a chunk, so that two neighbors do not both draw the shared faces and their meshes fit together.[1]

This works only if both blocks read exactly the same values for the samples that they share. A field that depends on the point alone satisfies this rule. A field that depends on which shapes a block happened to load does not, and neither does one whose sums run in another order, because rounding differs (see [[Floating-point determinism|Background/Floating-point determinism]]).

Blocks can also need a margin for effects that look past the border. Ryan Geiss generated extra density values around each block in 2007, because the rays that he used to darken hollow places left the block and returned bad information without them.[2]

## Blocks of different resolution

### T-junctions

Terrain near the viewer needs small triangles and distant terrain does not, so neighboring blocks often have different resolutions. The finer block then has vertices in the middle of the edges of the coarser block. Such a vertex is called a T-vertex, and the place a T-junction.[5] A gap opens wherever the vertex does not lie on the coarse edge.

Geometry clipmaps draw the terrain as nested square grids around the viewer, each half as fine as the one inside it. Frank Losasso and Hugues Hoppe avoided T-junctions between the grids by drawing triangles of zero area along the borders.[3] A later GPU version keeps the same strip of degenerate triangles on the outer edge of each ring, so that the mesh stays watertight.[4] Jens Schneider and Rüdiger Westermann used zero-area triangles as well to stitch terrain tiles together, with exact copies of the border vertices, which avoids cracks from limited numerical precision.[5]

### Stitching and transition cells

Voxel terrain is harder to repair than a height field, because the borders of two resolutions can differ in far more complex ways.[6] Eric Lengyel's Transvoxel algorithm, published in 2010, puts a row of transition cells between the full-resolution and the half-resolution data.[6] Each transition cell reads nine samples of the finer side. This gives 512 cases, which fall into 73 classes, instead of about 1.2 million cases if every sample of both sides counted.[6] A cell needs only local data, so changed terrain can be meshed again quickly.[6]

A Rust version of the algorithm describes its conditions: neighboring blocks must have the same resolution or differ by a factor of two, and the coarser block must draw the transition face.[7] Changing that face means meshing the block again, which can spread to other blocks.[7]

Another approach avoids a border altogether. Manuel Scholz, Jan Bender and Carsten Dachsbacher published an isosurface method whose levels of detail need no stitching between regions, and noted that cracks appear in cell-based methods where cells of different size meet.[8]

### Skirts

A skirt, also called a flange, does not close the gap. It is a strip of geometry that hangs down from the border of a block and fills the view behind a crack.[5] Schneider and Westermann credit Thatcher Ulrich's chunked terrain of 2000 with the method, and note that correct anisotropic texture filtering at such borders is not trivial.[5] A skirt needs no knowledge of the neighboring block, which suits systems that load blocks in any order.

### Morphing between levels

A sudden change of level is visible as a pop even where nothing is torn. Geometry clipmaps reserve a transition region near the outer edge of each grid, in which each vertex moves gradually from its own height to the height of the coarser grid.[3][4] Normals and textures are blended in the same region, so the shading also agrees at the border.[4]

Geiss faded a finer block in over the coarser one instead. A small negative bias in the density of the coarse blocks made them slightly thinner, so that the finer blocks usually enclose them during the change.[2]

## Faults inside one mesh

A mesh can also be torn or pinched within one block. In [[marching cubes|Background/Marching squares and marching cubes]], a cell face with two inside corners on one diagonal and two outside corners on the other can be joined in two ways. If neighboring cells choose differently, the surface has a hole.[9]

Methods that place one vertex in each cell, such as [[surface nets|Background/Surface nets]] and dual contouring, have a different weakness. Two sheets of surface that pass through one cell must share its single vertex. Scott Schaefer, Tao Ju and Joe Warren showed that this produces non-manifold vertices and edges, where the surface touches itself, in the same ambiguous cases.[10] Their remedy places one vertex for each separate piece of surface in the cell.[10] A non-manifold edge belongs to more than two triangles, so counting the triangles at every edge finds both kinds of fault. A closed surface has exactly two.

## Seams in the shading

Two meshes can meet exactly and still show a line, because light depends on the normal. A normal averaged from the triangles of one block ignores the triangles of the next. Geiss took the normal from the gradient of the density function, which does not depend on the triangles at all.[2] The fast-surface-nets library also takes its normals from the derivatives of the field, by central differences.[1]

Precomputed values must agree in the same way. Geometry clipmaps look up the normals of the current and the next-coarser level and blend them, so that the change of level shows neither in the shape nor in the light.[4]

## Holes cut in a terrain

A cave mouth joins two surfaces that different systems make: a height-field terrain with a hole in it, and a cave mesh. Unity's manual describes its Paint Holes tool in this way: the tool hides a part of the terrain, and the cave or overhang is then made as separate geometry.[11] The hole is stored in a texture, so its edge follows the grid of that texture and can look jagged. The manual offers two cures, which are to hide the edge behind other geometry such as rock meshes, or to raise the resolution of the height map at a cost in speed.[11] The hole is left out of the collision shape as well, so objects can fall through it.[11]

## See also

- [[Depth testing and overdraw|Background/Depth testing and overdraw]]
- [[Procedural caves|Background/Procedural caves]]
- [[Checking generated worlds|Background/Checking generated worlds]]

## References

1. ["fast_surface_nets"](https://docs.rs/fast-surface-nets/latest/fast_surface_nets/). *Docs.rs*. Retrieved December 26, 2026.
2. Geiss, Ryan (2007). ["Chapter 1. Generating Complex Procedural Terrains Using the GPU"](https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch01.html). *GPU Gems 3*. NVIDIA. Retrieved December 26, 2026.
3. Losasso, Frank; Hoppe, Hugues (2004). ["Geometry Clipmaps: Terrain Rendering Using Nested Regular Grids"](https://hhoppe.com/geomclipmap.pdf). SIGGRAPH 2004.
4. Asirvatham, Arul; Hoppe, Hugues (2005). ["Chapter 2. Terrain Rendering Using GPU-Based Geometry Clipmaps"](https://developer.nvidia.com/gpugems/GPUGems2/gpugems2_chapter02.html). *GPU Gems 2*. NVIDIA. Retrieved December 26, 2026.
5. Schneider, Jens; Westermann, Rüdiger (2006). ["GPU-Friendly High-Quality Terrain Rendering"](https://www.cs.cit.tum.de/fileadmin/w00cfj/cg/Research/Publications/2006/GPU-Friendly_High-Quality_Terrain_Rendering/wscg06.pdf). *Journal of WSCG*. 14.
6. Lengyel, Eric. ["The Transvoxel Algorithm"](https://transvoxel.org/). Retrieved December 26, 2026.
7. ["transvoxel 2.0.0"](https://docs.rs/crate/transvoxel/2.0.0/source/README.md). *Docs.rs*. Retrieved December 26, 2026.
8. Scholz, M.; Bender, J.; Dachsbacher, C. (2015). ["Real-Time Isosurface Extraction with View-Dependent Level of Detail and Applications"](https://animation.rwth-aachen.de/media/papers/2015-CGF-IsosurfaceExtraction.pdf). *Computer Graphics Forum*.
9. Newman, Timothy S.; Yi, Hong (2006). ["A survey of the marching cubes algorithm"](https://cgweb.informatik.uni-freiburg.de/intern/seminar/surfaceReconstruction_survey%20of%20marching%20cubes.pdf). *Computers & Graphics*. 30: 854–879.
10. Schaefer, S.; Ju, T.; Warren, J. ["Manifold Dual Contouring"](https://people.engr.tamu.edu/schaefer/research/dualsimp_tvcg.pdf). *IEEE Transactions on Visualization and Computer Graphics*.
11. ["Paint Holes"](https://docs.unity.com/en-us/engine/6000.7/manual/creating-environments/script-terrain/terrain-height/terrain-basic-sculpting/terrain-paint-holes). *Unity Manual*. Unity Technologies. Retrieved December 26, 2026.

*Categories: Computer graphics | Mesh generation | Terrain algorithms*
