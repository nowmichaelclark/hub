# Voronoi diagrams

---

In geometry, a **Voronoi diagram** divides a plane or a space into regions around a set of points, called sites. Each region holds all the places that are closer to its own site than to any other. The regions have straight sides and fit together with no gaps, much like cracked mud, cells in tissue or the columns of cooled lava.

The idea appeared independently in mathematics, crystallography and climate science, and it carries several names. In computer graphics it is used in two forms. The full diagram gives polygons that can become tiles, watersheds or rock columns. Cellular noise computes only the distances to the nearest sites, and draws the same pattern in a shader or bends a rock surface along its lines.

**Contents**

- 1 Definition and properties
- 2 History
- 3 Computing the diagram
- 4 Evening out the cells
- 5 Cellular noise
- 6 Cracked and jointed rock
- 7 Uses in world generation
- 8 See also
- 9 References

## Definition and properties

A point belongs to the region of a site if that site is the closest one of the whole set.[1] The border between two regions is a part of the line halfway between their sites, so each region is a convex polygon. In the plane, the average number of sides is always a little below six, whatever the arrangement of the sites.[1] The number of edges grows only in proportion to the number of sites.[1]

Connecting the sites of all neighboring regions gives the Delaunay triangulation, the dual of the diagram.[1] Each corner of the Voronoi diagram matches one triangle, so a program that has one of the two can derive the other.

## History

The diagram is named after the mathematicians Peter Gustav Lejeune Dirichlet and Georgy Voronoi, and is also called the Dirichlet tessellation.[1] Much of the early work was motivated by crystallography. In 1911 the climatologist Alfred Thiessen used the regions around weather stations to estimate rainfall, which brought the idea into geography.[1] Physicists and chemists know the same regions as Wigner-Seitz zones.[1]

## Computing the diagram

Early methods took time in proportion to the square of the number of sites or worse. Divide-and-conquer, a line that sweeps across the plane, and randomized insertion all reach a time proportional to `n log n` for `n` sites, which is the best possible in the plane.[1] For the few dozen sites of one rock or one tile, a simpler way is often enough: start with a large polygon around a site and cut it once with the halfway line to each other site.

## Evening out the cells

Random sites give cells of very uneven size. In a centroidal Voronoi tessellation, every site lies at the center of mass of its own region.[2] Lloyd's method finds one by repetition: build the diagram, move each site to the center of its region, and start again, until the sites hardly move.[2] In the plane, the cells of such a pattern tend toward regular hexagons as their number grows.[2]

A few steps already remove the thinnest cells, and many steps give a honeycomb. The number of steps is therefore a control between irregular and regular. Qiang Du, Vance Faber and Max Gunzburger, who reviewed the subject in 1999, list uses from image compression to the placement of resources, and natural examples such as the territories of tilapia, a fish whose nesting areas form polygons.[2]

## Cellular noise

Steven Worley introduced a texture function based on the same idea in 1996.[3] Space is divided into unit cubes, and each cube holds a random number of feature points, about four on average in his version.[3] For any place, `F1` is the distance to the nearest feature point, `F2` the distance to the second nearest, and so on.[3] Because each cube makes its points from its own position, nothing needs to be stored, and usually only one to three cubes must be searched.[3]

The difference `F2 - F1` is zero exactly on the borders of the Voronoi regions.[3] It can draw veins, or raise flat stones with grooves between them, and Worley shows crumpled paper and water as other uses.[3] The line where the difference is small is not equally wide everywhere, because the two distances change at different rates in different places. The gradient of each distance is the direction from the feature point to the place, which makes bump mapping cheap.[3]

## Cracked and jointed rock

Lava that cools shrinks and cracks into columns. The cracks start at the cooling surfaces and grow inward, so the columns stand at right angles to those surfaces.[4] Most have six sides, but they can have from three to seven, and at Devils Postpile in California about 55 percent are hexagonal.[4] Columns there reach up to 18 meters (60 ft) in length.[4] Lucas Goehring, L. Mahadevan and Stephen Morris found in 2009 that the size of the columns follows from the speed of the cooling front: the faster it moves, the narrower the columns.[5]

The network of cracks grows more even as it moves into the rock.[5] An evened-out Voronoi diagram looks similar for a different reason. It is a way to imitate the pattern and does not simulate the cracking.

## Uses in world generation

Voronoi cells give each river node its own piece of land in the terrain method of Jean-David Génevaux and others, where joined cells form the watersheds.[6] The same cells, cut from a tile of evenly spread points and then worn down at the corners, make the rock piles of Adrien Peytavie and others.[7] Benjamin Mark and others mix Voronoi noise into the shape that carves their caves.[8]

A pattern of cells can also cut a single form. If each cell becomes an upright prism with its own height, the result is a group of basalt columns with sharp edges and few triangles. If the distance to the nearest border lowers a rock surface slightly, the rock appears split into blocks.

## See also

- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Rock landforms in nature|Background/Rock landforms in nature]]
- [[Procedural rock formations|Background/Procedural rock formations]]
- [[Procedural rivers and lakes|Background/Procedural rivers and lakes]]

## References

1. Aurenhammer, Franz (1991). ["Voronoi Diagrams — A Survey of a Fundamental Geometric Data Structure"](https://www.cs.jhu.edu/~misha/Spring20/Aurenhammer91.pdf). *ACM Computing Surveys*. 23 (3).
2. Du, Qiang; Faber, Vance; Gunzburger, Max (1999). ["Centroidal Voronoi Tessellations: Applications and Algorithms"](https://people.math.sc.edu/burkardt/classes/urop_2016/du_faber_gunzburger.pdf). *SIAM Review*. 41 (4): 637–676.
3. Worley, Steven (1996). ["A Cellular Texture Basis Function"](https://cedric.cnam.fr/~cubaud/PROCEDURAL/worley.pdf). *SIGGRAPH 96*. pp. 291–294.
4. ["Columnar Jointing"](https://www.nps.gov/subjects/volcanoes/columnar-jointing.htm). *Volcanoes, Craters & Lava Flows*. U.S. National Park Service. Retrieved December 26, 2026.
5. Goehring, L.; Mahadevan, L.; Morris, S. W. (2009). ["Nonequilibrium scale selection mechanism for columnar jointing"](https://pmc.ncbi.nlm.nih.gov/articles/PMC2615021). *Proceedings of the National Academy of Sciences*. 106 (2): 387–392. doi:10.1073/pnas.0805132106.
6. Génevaux, J.-D.; Galin, É.; Guérin, É.; et al. (2013). ["Terrain Generation Using Procedural Models Based on Hydrology"](https://www.cs.purdue.edu/homes/bbenes/papers/Genevaux13ToG.pdf). *ACM Transactions on Graphics*. 32 (4): article 143. doi:10.1145/2461912.2461996.
7. Peytavie, A.; Galin, E.; Grosjean, J.; et al. (2009). ["Arches: a Framework for Modeling Complex Terrains"](https://perso.liris.cnrs.fr/egalin/Articles/2009-arches.pdf). *Computer Graphics Forum*. 28 (2): 457–467.
8. Mark, B.; Berechet, T.; Mahlmann, T.; et al. (2015). ["Procedural Generation of 3D Caves for Games on the GPU"](https://core.ac.uk/download/83789683.pdf). *Foundations of Digital Games*. Pacific Grove, California.

*Categories: Geometry | Procedural generation | Computer graphics*
