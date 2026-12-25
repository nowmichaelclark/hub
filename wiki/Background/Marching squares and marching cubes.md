# Marching squares and marching cubes

---

In computer graphics, **marching squares** and **marching cubes** are methods that turn a grid of numbers into a line or a surface along which the numbers have one chosen value. Marching squares works on a flat grid and draws contour lines, such as the shore where the water level meets the ground. Marching cubes works on a three-dimensional grid and builds a triangle mesh, such as the wall of a cave.

Both methods look at one cell at a time. The corners of the cell are marked as inside or outside, the pattern of marks selects a prepared layout from a table, and linear interpolation places the ends of the line or the corners of the triangles on the edges of the cell. Some patterns allow more than one layout, and a poor choice can leave holes. William Lorensen and Harvey Cline published marching cubes in 1987.

**Contents**

- 1 Marching squares
- 2 Marching cubes
- 3 Ambiguous cells
- 4 Triangles and tetrahedra
- 5 Accuracy
  - 5.1 Thin triangles
  - 5.2 Moving vertices onto the surface
- 6 Agreement between a mesh and its field
- 7 See also
- 8 References

## Marching squares

A contour divides the grid points into those above the chosen value and those below it. A square cell has four corners, so there are 16 patterns, which is few enough to handle each one on its own.[1] In a cell that the contour crosses, a straight piece joins the crossed edges. The contour is therefore an approximation, straight between the edges of the grid.[1]

The crossing on each edge is found by linear interpolation between the two corner values.[1] If the corners of a shore cell hold the water depth, with 1 meter on one side and minus 3 meters on the other, the shoreline crosses a quarter of the way along the edge. The result is a smooth line that does not follow the squares of the grid. The scikit-image library for Python uses marching squares in its contour function and describes marching squares as a special case of marching cubes.[2] Its contours are closed loops, except where they run into the edge of the image.[2]

## Marching cubes

A cube has eight corners, which gives 256 patterns. Lorensen and Cline reduced them to 15 by treating rotated and mirrored patterns as the same.[3] Each corner with a value at or above the chosen one is marked, and any cube with a crossed edge is active.[3] The marks form an eight-bit number that selects a row of the table, and the row lists the triangles.[4] The cubes are visited in order, and each edge crossing is computed once and used again by the cubes that share the edge.[3]

On a graphics processor the same steps run in shaders. Ryan Geiss built blocks of terrain in this way in 2007, with a density function that is positive in the ground and negative in the air.[4] The normal of each vertex came from the gradient of the density, which is the direction in which it changes fastest.[4]

## Ambiguous cells

If two opposite corners of a square are inside and the other two are outside, the contour can join the inside corners or separate them.[1] In two dimensions both choices give a continuous line, and no choice affects another cell.[1]

In three dimensions the same pattern can appear on a face that two cubes share, and there the choice matters. If the two cubes choose differently, the surface has a hole.[3] Timothy Newman and Hong Yi, who reviewed the method in 2006, list seven ambiguous patterns among the 15. In some the ambiguity lies on a face, and in others inside the cube.[3] An ambiguity inside one cube never causes a hole, but it can give a surface that differs from the real one.[3]

The review separates two goals. A surface is consistent if it has no holes except at the border of the data, and it is correct if it matches the function that the data came from. A surface can be consistent and still be incorrect.[3] The asymptotic decider, by Gregory Nielson and Bernd Hamann, settles the face case. It compares the chosen value with the value at the saddle point of the interpolated face.[3] Using rotation alone, without mirroring, gives 23 patterns, which the review calls a practical choice for new programs.[3]

## Triangles and tetrahedra

A triangle has only three corners, so at most one contour line can cross it and no pattern is ambiguous. The same holds for a tetrahedron in three dimensions. Marching tetrahedra splits each cube into tetrahedra and has no ambiguous cases, but it makes more triangles, and the diagonals of the split must agree between neighbors.[1] For a flat grid that is already drawn as triangles, such as a terrain or a sheet of water, cutting each triangle along the contour gives a line that agrees with the drawn mesh.

## Accuracy

### Thin triangles

Marching cubes often makes many thin triangles, because a crossing can lie very close to a corner.[5] If the surface passes exactly through a grid point, some triangles shrink to a point or a line. They add nothing to the surface but still cost time and storage. One remedy is to choose a value that no grid point has.[3]

### Moving vertices onto the surface

Linear interpolation is exact only if the function is linear along the edge. When the function itself can still be evaluated, a mesh can be corrected after it is built. Yutaka Ohtake and Alexander Belyaev described a method in 2002 that projects the centers of the triangles onto the true surface step by step, with the gradient as the direction, and then moves the vertices to fit.[5] The method also rebuilds sharp edges, which the plain interpolation rounds off.[5] [[Surface nets|Background/Surface nets]] place one vertex in the middle of a cell instead of on its edges, and the same projection can be applied to them.

## Agreement between a mesh and its field

A program that extracts a mesh often keeps the field as well and asks it questions, such as whether a point is in rock or how deep the water is. The two do not agree everywhere. The mesh is flat inside each cell, while the field may curve. Any feature thinner than a cell can lie between the grid points and be missing from the mesh. Benjamin Mark and others noted the same limit in their caves, where marching cubes did not show fine details of the voxels accurately.[6]

The difference matters when the picture and the physics use different answers, for example if a character collides with the mesh but a test for being underground reads the field. Two rules prevent the conflict. Either every question reads the same triangles as the picture, or every test allows an error of about one cell. A finer grid makes the difference smaller but does not remove it.

## See also

- [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]
- [[Procedural caves|Background/Procedural caves]]
- [[Real-time water rendering|Background/Real-time water rendering]]

## References

1. Komura, Taku. ["Visualisation: Lecture 7"](https://www.inf.ed.ac.uk/teaching/courses/vis/lecture_notes/lecture7.pdf). School of Informatics, University of Edinburgh. Retrieved December 26, 2026.
2. ["Contour finding"](https://scikit-image.org/docs/0.26.x/auto_examples/edges/plot_contours.html). *scikit-image documentation*. Retrieved December 26, 2026.
3. Newman, Timothy S.; Yi, Hong (2006). ["A survey of the marching cubes algorithm"](https://cgweb.informatik.uni-freiburg.de/intern/seminar/surfaceReconstruction_survey%20of%20marching%20cubes.pdf). *Computers & Graphics*. 30: 854–879.
4. Geiss, Ryan (2007). ["Chapter 1. Generating Complex Procedural Terrains Using the GPU"](https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch01.html). *GPU Gems 3*. NVIDIA. Retrieved December 26, 2026.
5. Ohtake, Yutaka; Belyaev, Alexander G. (2002). ["Dual/Primal Mesh Optimization for Polygonized Implicit Surfaces"](https://people.engr.tamu.edu/schaefer/teaching/689_Fall2006/ohtake02dualprimal.pdf). *ACM Symposium on Solid Modeling and Applications (SM'02)*. Saarbrücken, Germany.
6. Mark, B.; Berechet, T.; Mahlmann, T.; et al. (2015). ["Procedural Generation of 3D Caves for Games on the GPU"](https://core.ac.uk/download/83789683.pdf). *Foundations of Digital Games*. Pacific Grove, California.

*Categories: Computer graphics | Isosurface algorithms | Mesh generation*
