# Mipmaps and texture seams

---

In computer graphics, **mipmaps** are a set of smaller and smaller copies of a texture. The graphics processor reads the copy whose pixels are about as large as the pixels on the screen. Distant ground then looks calm instead of glittering.

The choice of the copy is automatic, and it depends on how quickly the texture position changes from one screen pixel to the next. That rule has a side effect. Where a shader computes a position that jumps, such as at the border of a tile, the processor sees a very fast change and picks a copy that is far too small. The result is a thin line or a row of dots in a wrong color, along the border, that moves with the camera.

*Symptoms and usual causes*

| Symptom | Usual cause |
|---|---|
| Far ground glitters | No mipmaps, or a filter without them |
| Ground is blurred at a flat angle | No anisotropic filter |
| Dotted line along a tile border | The texture position jumps there |
| Color of a neighbor tile leaks in from far away | Several pictures share one texture |
| Wrong squares at the edge of a condition | A texture is read inside a branch |

**Contents**

- 1 The set of copies
- 2 How a level is chosen
- 3 Seams where the position jumps
- 4 Reads inside a condition
- 5 Several pictures in one texture
- 6 Filters in Godot
- 7 Textures that hold data
- 8 See also
- 9 References

## The set of copies

Lance Williams described the method in 1983 at the New York Institute of Technology. The word mip comes from the Latin phrase multum in parvo, many things in a small place. Each copy has a quarter of the pixels of the one before it.[1] The whole set therefore needs about one third more memory than the first copy alone, since a quarter, a sixteenth and so on add up to a third.

Williams blended inside a copy and also between two neighboring copies, so that the picture stays continuous where the choice changes. He also named the compromise that remains: a larger copy gives false patterns, and a smaller one gives a blurred picture.[1]

## How a level is chosen

Graphics processors shade pixels in groups of two by two. The difference between neighbors in such a group shows how far the texture position moves from one pixel to the next. The Vulkan specification calls this an implicit level of detail, because it follows from the coordinates in the neighboring fragments. From the changes in both screen directions it makes two scale factors, a larger one and a smaller one.[2]

When ground is seen at a flat angle, the two factors differ a lot. A plain filter follows the larger one, so the texture becomes blurred in both directions. An anisotropic filter takes several samples along the long direction instead. Vulkan derives their number from the ratio of the two factors, up to a set limit.[2]

## Seams where the position jumps

Shaders often wrap a position with a `fract` function, or look up which tile a pixel belongs to and then compute a position inside it. Between two pixels on either side of a border, the result jumps from nearly one to nearly zero. The hardware reads this as a texture that is squeezed into one pixel and takes one of the smallest copies, which holds little more than the mean color of the whole texture. Only the pixel groups that lie across the border are affected, which is why the fault looks like a dotted line.

The cure is to give the change of the position to the texture read. The shader computes it from a value that does not jump, such as the position in the world before it was wrapped. In a chapter of GPU Gems 2 about textures made of tiles, Li-Yi Wei of NVIDIA passes the changes of the unwrapped position to the texture read, to get the right level of detail.[3] In Godot's shader language, the functions `dFdx` and `dFdy` give the change between pixels, and `textureGrad` accepts it. The documentation notes that `dFdx` assumes a continuous expression.[4] `textureLod`, which reads a fixed level, also avoids the seam, but then the shader must choose the level itself.[4]

Wei's map of tile numbers needs no mipmaps at all, because it is read without that kind of filter.[3] Godot's `texelFetch` suits such maps, since it reads a single pixel of a chosen level.[4]

## Reads inside a condition

A texture read inside an `if` has a related problem. When only some pixels of a group enter the branch, the others have no value to compare with. A Khronos proposal for Vulkan describes a read in such a branch as having an undefined level of detail, and it calls the resulting faults subtle and hard to debug.[5] Two orders of work avoid this. The shader can compute the changes before the branch and use `textureGrad` inside it, or it can read the texture before the branch and throw the result away where it is not needed.

A [[software Vulkan driver|Background/Software Vulkan drivers]] and a real graphics card may treat such an undefined case differently, so a clean picture on one does not prove that the shader is right.

## Several pictures in one texture

An atlas is one texture that holds several pictures side by side. In the smaller copies, pixels at the border of two pictures are averages of both, so colors leak from one picture into the other at a distance. Wei calls wrong small copies a limit of every system that is based on tiles.[3] A texture array keeps each picture in a layer of its own. Godot's class reference says that the smaller copies are handled separately for each layer, while an atlas usually needs padding around its pictures.[6] Nothing leaks between layers, and a picture that fills its layer can repeat with the normal wrap mode. [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]] describes how several ground materials are mixed.

## Filters in Godot

In a Godot shader, a texture's filter is chosen by a hint such as `filter_linear_mipmap` or `filter_linear_mipmap_anisotropic`.[7] Anisotropic filters use the project setting `anisotropic_filtering_level`, which gives the largest number of samples as a power of two. Its default is 2, which means at most four samples.[8]

A second setting moves the choice of the level in the Forward+ and Mobile renderers. A negative `texture_mipmap_bias` makes textures sharper but grainier at a distance. Godot changes this value by itself in some cases: by -0.5 with temporal antialiasing, which only Forward+ has, by -0.25 with FXAA, and by the base-2 logarithm of the 3D render scale when that scale is below 1.0.[8] A texture that starts to glitter after a change of the antialiasing can have this cause.

An image that is made in code gets mipmaps when the program asks for them, with the `use_mipmaps` argument of `create_empty` or with `generate_mipmaps`.[9] A filter hint with mipmaps has nothing to choose from otherwise. [[Art without imported files in 3D|Background/Art without imported files in 3D]] covers textures from code.

## Textures that hold data

The averages in the smaller copies are right for colors, if they are made in linear light, as [[Color and transparency|Background/Color and transparency]] explains. For other data they can be wrong. The mean of two different directions in a normal map is shorter than either, so `generate_mipmaps` has an option that restores the length.[9] The mean of two tile numbers can be the number of a third, unrelated tile. A mask with fine lines fades toward an even gray, so a hard limit on it can make thin parts vanish at a distance.

## See also

- [[Depth testing and overdraw|Background/Depth testing and overdraw]]
- [[Shadow maps|Background/Shadow maps]]
- [[Comparing rendered images|Background/Comparing rendered images]]
- [[Geometry clipmaps|Background/Geometry clipmaps]]

## References

1. Williams, Lance (1983). ["Pyramidal Parametrics"](https://my.eng.utah.edu/~cs5610/handouts/mipmap.pdf). *Computer Graphics (SIGGRAPH '83)*. ACM; copy at the University of Utah. Retrieved December 26, 2026.
2. ["Image Operations"](https://docs.vulkan.org/spec/latest/chapters/textures.html). *Vulkan Specification*. Khronos Group. Retrieved December 26, 2026.
3. Wei, Li-Yi (2005). ["Chapter 12. Tile-Based Texture Mapping"](https://developer.nvidia.com/gpugems/GPUGems2/gpugems2_chapter12.html). *GPU Gems 2*. NVIDIA. Retrieved December 26, 2026.
4. ["Built-in functions"](https://docs.godotengine.org/en/4.6/tutorials/shaders/shader_reference/shader_functions.html). *Godot Engine documentation* (4.6). Retrieved December 26, 2026.
5. ["VK_KHR_shader_quad_control"](https://docs.vulkan.org/features/latest/features/proposals/VK_KHR_shader_quad_control.html). *Vulkan Documentation Project*. Khronos Group. Retrieved December 26, 2026.
6. ["Texture2DArray.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/Texture2DArray.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
7. ["Shading language"](https://docs.godotengine.org/en/4.6/tutorials/shaders/shader_reference/shading_language.html). *Godot Engine documentation* (4.6). Retrieved December 26, 2026.
8. ["ProjectSettings.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ProjectSettings.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
9. ["Image.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/Image.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
