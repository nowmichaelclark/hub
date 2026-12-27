# Marching squares and marching cubes

---

In computer graphics, **marching squares** and **marching cubes** are methods that turn a grid of numbers into a line or a surface along which the numbers have one chosen value. Marching squares works on a flat grid and draws contour lines, such as the shore where the water level meets the ground. Marching cubes works on a three-dimensional grid and builds a triangle mesh, such as the wall of a cave.

Both methods look at one cell at a time. The corners of the cell are marked as inside or outside, the pattern of marks selects a prepared layout from a table, and linear interpolation places the ends of the line or the corners of the triangles on the edges of the cell. Some patterns allow more than one layout, and a poor choice can leave holes. William Lorensen and Harvey Cline published marching cubes in 1987.

**Contents**

- 1 Marching squares
- 2 Marching cubes
- 3 Ambiguous cells
- 4 Tetrahedra
- 5 Accuracy
  - 5.1 Thin triangles
  - 5.2 Moving vertices onto the surface
  - 5.3 Lost detail
- 6 See also
- 7 References

## Marching squares

A contour divides the grid points into those above the chosen value and those below it. A square cell has four corners, so there are 16 patterns.[1] In a cell that the contour crosses, a straight piece joins the crossed edges. The contour is therefore an approximation, straight between the edges of the grid.[1]

The crossing on each edge is found by linear interpolation between the two corner values.[1] If two corners hold a water depth of 1 meter and minus 3 meters, the shoreline crosses the edge a quarter of the way along. The scikit-image library for Python uses marching squares in its contour function and describes marching squares as a special case of marching cubes.[2] Its contours are closed loops, except where they run into the edge of the image.[2]

## Marching cubes

A cube has eight corners, which gives 256 patterns. Lorensen and Cline described the method in 1987. The standard form reduces the patterns to 15. It treats two patterns as the same if one is a rotation of the other, or if one has every mark of the other reversed.[3] Each corner with a value at or above the chosen one is marked, and any cube with a crossed edge is active.[3] The marks form an eight-bit number that selects a row of the table, and the row lists the triangles.[4] The cubes are visited in order, and each edge crossing is computed once and used again by the cubes that share the edge.[3]

On a graphics processor the same steps run in shaders. Ryan Geiss built blocks of terrain in this way in 2007, with a density function that is positive in the ground and negative in the air.[4] The normal of each vertex came from the gradient of the density, which is the direction in which it changes fastest.[4]

## Ambiguous cells

If two opposite corners of a square are inside and the other two are outside, the contour can join the inside corners or separate them.[1] In two dimensions both choices give a continuous line, and no choice affects another cell.[1]

In three dimensions the same pattern can appear on a face that two cubes share, and there the choice matters. If the two cubes choose differently, the surface has a hole.[3] Timothy Newman and Hong Yi, who reviewed the method in 2006, list seven ambiguous patterns among the 15. Six can be ambiguous on a face and six inside the cube, so five can be both.[3] An ambiguity inside one cube never causes a hole, but it can give a surface that differs from the real one.[3]

The review separates two goals. A surface is consistent if it has no holes except at the border of the data, and it is correct if it matches the function that the data came from. A surface can be consistent and still be incorrect.[3] The asymptotic decider, by Gregory Nielson and Bernd Hamann, settles the face case. It compares the chosen value with the value at the saddle point of the interpolated face.[3] Using rotation alone, without treating reversed marks as the same, gives 23 patterns, which the review calls a practical choice for new programs.[3]

## Tetrahedra

Marching tetrahedra splits each cube into tetrahedra and has no ambiguous cases, but it makes more triangles. Each cube must be split along a chosen diagonal, and the neighboring cubes limit the choice.[1]

## Accuracy

### Thin triangles

Marching cubes often makes many thin triangles.[5] If the surface passes exactly through a grid point, some triangles shrink to a point or a line. They add nothing to the surface but still take time and storage. One remedy is to choose a value that no grid point has.[3]

### Moving vertices onto the surface

Yutaka Ohtake and Alexander Belyaev described a method in 2002 that projects the centers of the triangles onto the true surface step by step, with the gradient as the direction, and then moves the vertices to fit.[5] It was made for surfaces with sharp features, and the authors reported that it rebuilds these features very well.[5]

### Lost detail

If a feature is small, all corners of its cell can have the same mark, and the feature is then missing from the mesh.[3] Benjamin Mark and others noted a similar limit in their generated caves, where marching cubes did not show fine details of the voxels accurately.[6]

## See also

- [[Surface nets|Background/Surface nets]]
- [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]
- [[Procedural caves|Background/Procedural caves]]
- [[Real-time water rendering|Background/Real-time water rendering]]
- [[Meshes from distance samples|Background/Meshes from distance samples]]

## References

1. Komura, Taku. ["Visualisation: Lecture 7"](https://www.inf.ed.ac.uk/teaching/courses/vis/lecture_notes/lecture7.pdf). School of Informatics, University of Edinburgh. Retrieved December 26, 2026.
2. ["Contour finding"](https://scikit-image.org/docs/0.26.x/auto_examples/edges/plot_contours.html). *scikit-image documentation*. Retrieved December 26, 2026.
3. Newman, Timothy S.; Yi, Hong (2006). ["A survey of the marching cubes algorithm"](https://cgweb.informatik.uni-freiburg.de/intern/seminar/surfaceReconstruction_survey%20of%20marching%20cubes.pdf). *Computers & Graphics*. 30: 854–879.
4. Geiss, Ryan (2007). ["Chapter 1. Generating Complex Procedural Terrains Using the GPU"](https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch01.html). *GPU Gems 3*. NVIDIA. Retrieved December 26, 2026.
5. Ohtake, Yutaka; Belyaev, Alexander G. (2002). ["Dual/Primal Mesh Optimization for Polygonized Implicit Surfaces"](https://people.engr.tamu.edu/schaefer/teaching/689_Fall2006/ohtake02dualprimal.pdf). *ACM Symposium on Solid Modeling and Applications (SM'02)*. Saarbrücken, Germany.
6. Mark, B.; Berechet, T.; Mahlmann, T.; et al. (2015). ["Procedural Generation of 3D Caves for Games on the GPU"](https://core.ac.uk/download/83789683.pdf). *Foundations of Digital Games*. Pacific Grove, California.

*Categories: Computer graphics | Isosurface algorithms | Mesh generation*
