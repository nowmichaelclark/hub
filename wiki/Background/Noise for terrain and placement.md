# Noise for terrain and placement

---

**Noise for terrain and placement** is the family of smooth random functions and point patterns that procedural generation uses to shape landscapes and to scatter objects such as trees and rocks. In computer graphics, a noise function gives a repeatable random value for each point in space that changes smoothly from place to place. Value noise blends random numbers set on a grid; gradient noise, first published by Ken Perlin in 1985, blends random directions instead and looks less blocky. Perlin's simplex noise and the public-domain OpenSimplex2 reduce the cost and the directional patterns of the grid.

Layers of noise at rising frequencies, called fractal Brownian motion, give terrain its detail, and domain warping bends the input of one noise with another for folded, flowing shapes. For placement, Poisson disk sampling produces points that keep a minimum distance from each other, a pattern called blue noise, which looks natural without clumps or a visible grid.

**Contents**

- 1 Value and gradient noise
  - 1.1 Improved noise
- 2 Simplex and OpenSimplex noise
- 3 Fractal layers and domain warping
- 4 Poisson disk sampling and blue noise
- 5 See also
- 6 References

## Value and gradient noise

Value noise places a random number at each point of a grid and interpolates between them. Patricio Gonzalez Vivo and Jen Lowe note in The Book of Shaders that it tends to look blocky.[1] Gradient noise interpolates random gradients, which are direction vectors, instead of values, and this reduces the blockiness. Perlin developed it in the early 1980s, when he was asked to make more realistic textures for the film Tron (1982).[1]

Perlin has written that his noise was first used in 1983 and first published in 1985. He meant it as a repeatable random signal over three-dimensional space that has a limited range of frequencies and looks the same in every direction, close to white noise passed through a low-pass filter.[2] At each point of an integer lattice, the function takes a gradient from a set of 256 vectors, picked by hashing the coordinates, and it blends the eight corners around the sample point with a cubic curve, which takes seven linear interpolations.[2]

### Improved noise

In his improved noise, Perlin fixed two problems of the original function. The cubic blending curve `3t^2 - 2t^3` has a slope of zero at both ends, where t, the position across a cell, is zero or one, but its second derivative is not zero there. Bump mapping depends on the derivative of the noise, so the result showed visible marks at cell edges.[2] The new curve `6t^5 - 15t^4 + 10t^3` has both its first and second derivatives equal to zero at both ends, and Perlin notes that graphics hardware can store it in a lookup table at almost no extra cost.[2]

The second problem was the set of gradients. The 256 random directions were not spread evenly over the sphere, and their bunching added unwanted high frequencies and a splotchy look. Perlin replaced them with the 12 directions from the center of a cube to the middles of its edges, which never lie close together, and repeated four of them to make 16, so that the hash can return four bits.[2]

## Simplex and OpenSimplex noise

Perlin presented simplex noise in 2001 as a replacement for his classic noise.[3] It divides space into simplices, the simplest shapes that fill a space: triangles in two dimensions, slightly skewed tetrahedra in three, and five-cornered shapes in four. A simplex in N dimensions has N plus one corners, while the square or cube cell of classic noise has 2 to the power N, so the cost of simplex noise grows about with the square of the number of dimensions instead of exponentially.[3] Instead of interpolating along each axis in turn, it adds one contribution from each corner, made of a gradient ramp times a round falloff that reaches zero before the edge of the simplex.[3] To find the simplex that holds a point, the input space is skewed along its main diagonal so that the cells become ordinary cubes, and the order of the point's coordinates inside the cube picks the simplex.[3]

Stefan Gustavson of Linköping University lists its advantages as fewer multiplications, no noticeable directional artifacts, and a continuous gradient that is cheap to compute.[3] The Book of Shaders also credits it with lower cost and no directional artifacts.[1]

OpenSimplex2 is a public-domain library of noise in two, three and four dimensions, released under the CC0 and Unlicense dedications.[4] Its OpenSimplex2 variant, also called OpenSimplex2F, looks most like simplex noise and runs at about the same speed; its OpenSimplex2S variant looks most like the original OpenSimplex of 2014 and gives a more uniform result in three and four dimensions, and the author recommends it for ridged noise.[4] The project replaced the grid layout of the original OpenSimplex, which gave less consistent contrast than simplex noise in three and four dimensions and produced diagonal bands when extended to five or more dimensions.[4] Its author writes that, to the best of his non-lawyer knowledge, no patent claims cover the code.[4]

## Fractal layers and domain warping

Fractal Brownian motion, or fBm, adds several layers of noise called octaves, each at a higher frequency and a lower amplitude than the one before, so that large shapes carry finer detail.[1] Lacunarity is the factor by which the frequency rises from one octave to the next, and gain is the factor by which the amplitude falls. A true fractal would need endless octaves, but programs stop when the details become smaller than a pixel.[1]

Variations of fBm change the character of the terrain. Turbulence adds the absolute values of signed noise, which makes sharp valleys; ridged noise turns those valleys upside down and squares the result, which makes sharp ridges like mountain crests.[1] Domain warping uses one fBm to move the input coordinates of another, in the form `f(p) = fbm(p + fbm(p + fbm(p)))` described by Inigo Quilez, where p is the point being sampled.[1] A mild warp gives a cloudy texture that keeps the self-similar look of fBm. The method is powerful but hard to control, and one alternative moves the coordinates along the gradient of the noise, the idea behind the flow noise of Ken Perlin and Fabrice Neyret from 2001.[1]

## Poisson disk sampling and blue noise

Poisson disk sampling places points so that no two lie closer than a chosen distance r. Robert Bridson of the University of British Columbia describes such blue-noise patterns as ideal for many uses in rendering, and notes that the simple method of throwing random points and rejecting those too close to others is too slow to use.[5] Bridson's method works in any number of dimensions. It keeps a background grid whose cells are at most r divided by the square root of the number of dimensions wide, so that each cell holds at most one point, and a list of active points.[5]

The method starts from one random point. It then picks a random active point and tries up to k new points, usually 30, chosen at random in the ring between distances r and 2r around it. It keeps the first candidate that is at least r from every existing point and adds it to the active list; if all k fail, it removes the chosen point from the list.[5] Each round either adds a point or removes one, so N points take exactly 2N minus one rounds, and the whole method runs in time proportional to N.[5]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Surface nets|Background/Surface nets]]
- [[Depression filling|Background/Depression filling]]
- [[Wave function collapse|Background/Wave function collapse]]
- [[Procedural plants|Background/Procedural plants]]
- [[Erosion-like noise|Background/Erosion-like noise]]
- [[Voronoi diagrams|Background/Voronoi diagrams]]
- [[Procedural caves|Background/Procedural caves]]
- [[Percolation in random fields|Background/Percolation in random fields]]
- [[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]
- [[Noise from waves and impulses|Background/Noise from waves and impulses]]
- [[Divergence-free noise|Background/Divergence-free noise]]
- [[Generation in any order|Background/Generation in any order]]
- [[Plant communities by program|Background/Plant communities by program]]

## References

1. Gonzalez Vivo, Patricio; Lowe, Jen (2015). ["The Book of Shaders: Noise"](https://thebookofshaders.com/11/) and ["Fractal Brownian Motion"](https://thebookofshaders.com/13/). *The Book of Shaders*. Retrieved December 15, 2026.
2. Perlin, Ken (2004). ["Chapter 5. Implementing Improved Perlin Noise"](https://developer.nvidia.com/gpugems/GPUGems/gpugems_ch05.html). In *GPU Gems*. NVIDIA. Retrieved December 15, 2026.
3. Gustavson, Stefan (March 22, 2005). ["Simplex noise demystified"](https://cgvr.cs.uni-bremen.de/teaching/cg_literatur/simplexnoise.pdf). Linköping University. Retrieved December 15, 2026.
4. ["OpenSimplex2"](https://github.com/KdotJPG/OpenSimplex2). *GitHub*. Retrieved December 15, 2026.
5. Bridson, Robert. ["Fast Poisson Disk Sampling in Arbitrary Dimensions"](https://www.cs.ubc.ca/~rbridson/docs/bridson-siggraph07-poissondisk.pdf). University of British Columbia. Retrieved December 15, 2026.
