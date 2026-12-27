# Voronoi diagrams

---

In geometry, a **Voronoi diagram** divides a plane or a space into regions around a set of points, called sites. Each region holds all the places that are closer to its own site than to any other. The regions have straight sides and fit together with no gaps, much like plant cells or the columns of cooled lava.

The idea has been used in mathematics, crystallography and climate science, and it carries several names. In computer graphics it is used in two forms. The full diagram gives polygons that can become tiles, watersheds or rock columns. Cellular noise computes only the distances to the nearest sites, and draws the same pattern on a surface or bends the walls of a cave.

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

A point belongs to the region of a site if that site is the closest one of the whole set.[1] The border between two regions is a part of the line halfway between their sites, so each region is a convex polygon. In the plane, the average number of sides is always below six, whatever the arrangement of the sites.[1] The number of edges grows only in proportion to the number of sites.[1]

Diagrams of this kind also occur in nature, in the cells of plants and in soap foam.[1]

Connecting the sites of all neighboring regions gives the Delaunay triangulation, the dual of the diagram.[1] Each corner of the Voronoi diagram matches one triangle.[1]

## History

The diagram is named after the mathematicians Dirichlet, who used it in 1850, and Voronoi, who extended it to higher dimensions in 1908, and is also called the Dirichlet tessellation.[1] Much of the early work was motivated by crystallography. In 1911 the climatologist Thiessen used the regions around weather stations to estimate rainfall, which began the interest of geographers.[1] The regions are also called Wigner-Seitz zones, after the two scientists who first used them in the study of metals in 1933.[1]

## Computing the diagram

Early methods took time in proportion to the square of the number of sites in the worst case. Divide-and-conquer, a line that sweeps across the plane, and randomized insertion all reach a time proportional to `n log n` for `n` sites, which is the best possible in the plane.[1]

## Evening out the cells

Randomly placed sites are in general not at the centers of their cells. In a centroidal Voronoi tessellation, every site lies at the center of mass of its own region.[2] Lloyd's method finds one by repetition: build the diagram, move each site to the center of its region, and start again, until the sites hardly move.[2] In the plane, the cells of such a pattern tend toward regular hexagons as their number grows.[2]

Qiang Du, Vance Faber and Max Gunzburger, who reviewed the subject in 1999, list uses from image compression to the placement of resources, and natural examples such as the territories of tilapia, a fish whose breeding pits have borders in the shape of polygons.[2]

## Cellular noise

Steven Worley introduced a texture function based on the same idea in 1996.[3] Space is divided into unit cubes, and each cube holds a random number of feature points, with about four on average in use.[3] For any place, `F1` is the distance to the nearest feature point, `F2` the distance to the second nearest, and so on.[3] Because each cube makes its points from a random seed based on its own position, no table of points needs to be stored, and usually only one to three cubes must be searched.[3]

The difference `F2 - F1` is zero exactly on the borders of the Voronoi regions.[3] It can draw veins, or raise flat stones with grooves between them, and Worley shows crumpled paper and seawater as uses of the function.[3] The gradient of each distance is the direction from the feature point to the place, which makes bump mapping cheap.[3]

## Cracked and jointed rock

Lava that cools shrinks and cracks into columns. The cracks start at the cooling surfaces and grow inward, so the columns stand at right angles to those surfaces.[4] Most have six sides, but they can have from three to seven, and at Devils Postpile in California about 55 percent are hexagonal.[4] Columns there reach up to 18 meters (60 ft) in length.[4] Lucas Goehring, L. Mahadevan and Stephen Morris found in 2009 that the size of the columns follows from the speed of the cooling front: the faster it moves, the narrower the columns.[5]

The crack network puts itself in order at the moving front, which is what cuts the regular columns.[5]

## Uses in world generation

Voronoi cells give each river node its own piece of land in the terrain method of Jean-David Génevaux and others, where joined cells form the watersheds.[6] The same cells also make the rock piles of Adrien Peytavie and others. The points are kept a minimum distance apart in a tile that repeats, and the cells are worn down everywhere except near the places where the rocks touch.[7] Benjamin Mark and others mix Voronoi noise into the shape that carves their caves.[8]

## See also

- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Rock landforms in nature|Background/Rock landforms in nature]]
- [[Procedural rock formations|Background/Procedural rock formations]]
- [[Procedural rivers and lakes|Background/Procedural rivers and lakes]]
- [[Dry lakes and salt flats|Background/Dry lakes and salt flats]]
- [[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]
- [[Cracks, fragments and soft cells|Background/Cracks, fragments and soft cells]]

## References

1. Aurenhammer, Franz (1991). ["Voronoi Diagrams — A Survey of a Fundamental Geometric Data Structure"](https://www.cs.jhu.edu/~misha/Spring20/Aurenhammer91.pdf). *ACM Computing Surveys*. 23 (3).
2. Du, Qiang; Faber, Vance; Gunzburger, Max (1999). ["Centroidal Voronoi Tessellations: Applications and Algorithms"](https://people.math.sc.edu/burkardt/classes/urop_2016/du_faber_gunzburger.pdf). *SIAM Review*. 41 (4): 637–676.
3. Worley, Steven (1996). ["A Cellular Texture Basis Function"](https://cedric.cnam.fr/~cubaud/PROCEDURAL/worley.pdf). *SIGGRAPH 96*. pp. 291–294.
4. ["Columnar Jointing"](https://www.nps.gov/subjects/volcanoes/columnar-jointing.htm). *Volcanoes, Craters & Lava Flows*. U.S. National Park Service. Retrieved December 26, 2026.
5. Goehring, L.; Mahadevan, L.; Morris, S. W. (2009). ["Nonequilibrium scale selection mechanism for columnar jointing"](https://pmc.ncbi.nlm.nih.gov/articles/PMC2615021). *Proceedings of the National Academy of Sciences*. 106 (2): 387–392. doi:10.1073/pnas.0805132106.
6. Génevaux, J.-D.; Galin, É.; Guérin, É.; et al. (2013). ["Terrain Generation Using Procedural Models Based on Hydrology"](https://www.cs.purdue.edu/homes/bbenes/papers/Genevaux13ToG.pdf). *ACM Transactions on Graphics*. 32 (4): article 143. doi:10.1145/2461912.2461996.
7. Peytavie, A.; Galin, E.; Grosjean, J.; et al. (2009). ["Arches: a Framework for Modeling Complex Terrains"](https://perso.liris.cnrs.fr/egalin/Articles/2009-arches.pdf). *Computer Graphics Forum*. 28 (2): 457–467. doi:10.1111/j.1467-8659.2009.01385.x.
8. Mark, B.; Berechet, T.; Mahlmann, T.; et al. (2015). ["Procedural Generation of 3D Caves for Games on the GPU"](https://core.ac.uk/download/83789683.pdf). *Foundations of Digital Games*. Pacific Grove, California.

*Categories: Geometry | Procedural generation | Computer graphics*
