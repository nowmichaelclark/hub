# Horizon maps and sky visibility

---

In computer graphics, **horizon maps** and **sky visibility** are precomputed values that tell how much light each point of a scene can receive. A horizon map stores how high the surrounding land rises in each direction, which shows at once whether the sun is hidden behind a hill. Sky visibility is a single number, the part of the open sky that a point can see.

Both move work from every frame to one calculation, which suits worlds whose land does not change after it is generated. They give large, soft shadows at any distance, dark gullies and dim cave mouths without extra lights. They cannot follow moving objects, so games combine them with ordinary shadows near the camera.

**Contents**

- 1 Horizon maps
  - 1.1 Computing the horizon
  - 1.2 A fixed sun
- 2 Sky visibility
  - 2.1 Rays from each vertex
  - 2.2 Use when drawing
- 3 Caves
- 4 Seams and limits
- 5 See also
- 6 References

## Horizon maps

### Computing the horizon

From any point of a terrain, the horizon is the highest angle at which land blocks the view, one angle for each compass direction. A. James Stewart described a method that computes the horizon at every point of a terrain, with the directions divided into a number of sectors.[1] The simple way compares each point with every other. For the largest terrain in his tests, with 915,800 points, that would have taken about 33 days on a computer of the 1990s, and his method took a little over two hours.[1] The result needs to be computed only once and serves many positions of the sun.[1]

Ville Timonen and Jan Westerholm moved the work to the graphics processor in 2010. Their method finds exact horizons along a set of directions, with a cost that grows in proportion to the number of points and directions. It ran at 23 frames per second for 1,024 by 1,024 points and 64 directions.[2] The number of directions trades accuracy for speed.[2]

### A fixed sun

If the sun never moves, one direction is enough. A program walks across the height field away from the sun and keeps the height of the shadow line, which falls with the angle of the sun. A point below the line is in shadow. This visits every point once. Comparing the point with the line over a small range of heights, rather than testing above or below, gives an edge that grows softer with distance from the hill.

The result fits in one byte for each point and can be read by any shader. A shadow map drawn by the engine covers only a limited distance around the camera, and has to be drawn again as the camera moves.

## Sky visibility

### Rays from each vertex

The usual name for the darkening of hollow places is ambient occlusion. Hayden Landis and others at Industrial Light & Magic developed it in 2002, and Matt Pharr and Simon Green described a version for graphics hardware.[3] Rays are sent from each point over the half sphere above the surface. The share of rays that hit nothing is the accessibility, and the average direction of the free rays is called the bent normal.[3] Their example used 512 rays for each triangle and took about four minutes for 150,000 triangles in 2004.[3]

A generated terrain or cave that is described by a density or distance function needs no triangles for this. The rays can read the function directly. Ryan Geiss sent 32 rays from each vertex and tested 16 points along each while the terrain was being built.[4]

### Use when drawing

Accessibility can be stored as a vertex color and multiplied with the light of the sky.[3] It costs almost nothing to draw. It should not darken direct sunlight, which has its own shadow. With the bent normal, the color of the sky can be taken from the direction that is most open, so a point under a cliff takes its light from the side.[3]

The method is limited to matte surfaces, and the bent normal can point into a blocked direction when the open sky is split in two.[3]

## Caves

In a cave the visible sky is zero after the first bend, but some light arrives by reflection from the walls. A generator that knows its cave as a network of passages can replace the rays by a path length: the light falls with the distance along the passages to the nearest opening. This is smooth and cheap, and it follows bends as reflected light does. It does not know the size of the opening or the direction of the sun, so a shaft of sunlight needs its own shape. The cost and look of such shafts are described in [[Light shafts and volumetric light|Background/Light shafts and volumetric light]].

## Seams and limits

Precomputed light must agree across the borders of blocks. Geiss computed extra data around each block, since rays that left the known data returned bad results.[4] Two surfaces that meet, such as a terrain and a cave mesh, must take their light from the same function at the line where they touch, or the line shows (see [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]).

The stored light is right only for the world as it was. If the ground, the sun or a large object changes, it has to be computed again. Its detail is limited to one value for each vertex or map point, so it cannot show the shadow of a small object, which is left to the shadow map.

## See also

- [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]]
- [[Cheap 2D lighting|Background/Cheap 2D lighting]]
- [[Fog and aerial perspective|Background/Fog and aerial perspective]]

## References

1. Stewart, A. James. ["Fast Horizon Computation for Accurate Terrain Rendering"](https://research.cs.queensu.ca/home/jstewart/papers/terrains.pdf). Dynamic Graphics Project, University of Toronto.
2. Timonen, Ville; Westerholm, Jan (2010). ["Scalable Height Field Self-Shadowing"](https://diglib.eg.org/handle/10.2312/CGF.v29i2pp723-731). *Computer Graphics Forum*. 29 (2): 723–731. doi:10.1111/j.1467-8659.2009.01642.x.
3. Pharr, Matt; Green, Simon (2004). ["Chapter 17. Ambient Occlusion"](https://developer.nvidia.com/gpugems/GPUGems/gpugems_ch17.html). *GPU Gems*. NVIDIA. Retrieved December 26, 2026.
4. Geiss, Ryan (2007). ["Chapter 1. Generating Complex Procedural Terrains Using the GPU"](https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch01.html). *GPU Gems 3*. NVIDIA. Retrieved December 26, 2026.

*Categories: Computer graphics | Lighting | Terrain algorithms*
