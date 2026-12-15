# Vector graphics on the GPU

---

In computer graphics, **vector graphics on the GPU** is the drawing of shapes described by lines and curves, such as icons, maps, charts, user interfaces and text, with a graphics processor rather than from stored images. A vector shape stays sharp at any size, but a graphics processor draws only triangles, so the shape must be turned into triangles, or into coverage values computed per pixel, and its edges must be antialiased.

There are several families of method. Triangulation cuts the shape into triangles, sometimes with curves evaluated exactly in a shader. Stencil methods first mark which pixels a path covers and then fill them. Signed distance fields store the distance to the edge in a texture. Compute-based renderers do most of the work in general-purpose shader programs. Libraries such as Skia, NanoVG and Vello package these methods for programs.

**Contents**

- 1 The problem
- 2 Triangulation and exact curves
- 3 Stencil, then cover
- 4 Antialiasing
- 5 Libraries
  - 5.1 Skia
  - 5.2 NanoVG
  - 5.3 Vello
- 6 See also
- 7 References

## The problem

A vector path is a list of straight segments and Bézier curves that may cross themselves and may contain holes. A fill rule decides which regions count as inside. A graphics processor, by contrast, draws triangles and runs a shader for each pixel that a triangle covers. Every method of vector drawing on the graphics processor answers two questions: how to find the pixels inside the path, and how to give pixels on the edge a partial coverage so the edge looks smooth.

## Triangulation and exact curves

Charles Loop and Jim Blinn of Microsoft Research describe a method that draws curves exactly. The interior of the shape is cut into ordinary triangles. Each curved piece of the outline is drawn as the triangles of its convex hull, with special texture coordinates at their corners. For each pixel, a shader evaluates the implicit form of the curve, for a quadratic curve the expression u² − v, and keeps or discards the pixel by its sign. Cubic curves are first sorted into types and use a related test with three coordinates.[1]

Because the curve is evaluated rather than approximated by many small triangles, the authors report an image free of artifacts from tessellation or undersampling, at any magnification, with no processing for each frame beyond what the hardware already does. The hard part is the preparation: assigning the coordinates for cubic curves is, in their words, nontrivial, and the method handles only integral, not rational, curves.[1]

## Stencil, then cover

NVIDIA's NV_path_rendering extension to OpenGL, released in its drivers in June 2011, draws a path in two steps. First the path is stenciled: its coverage is written into the stencil buffer, a per-pixel counter that the graphics processor keeps beside the image. Then the path is covered: bounding geometry is drawn over it, and only pixels that the stencil marks as inside are colored. The extension can stencil and cover either a path's fill or its stroke, and it can make paths from the glyphs of standard fonts. Whether a pixel is inside depends on how the path winds around it.[2]

## Antialiasing

A pixel on the edge of a shape is only partly covered, and drawing it either fully in or fully out gives jagged edges. Loop and Blinn instead approximate, for each pixel, the signed distance on screen to the curve, using the hardware's derivatives, and fade the opacity across a band about half a pixel wide on each side of the curve. Their method relies on multisampling for the straight edges of triangles, where the distance estimate breaks down.[1] NanoVG takes a third approach and adjusts the geometry itself to include antialiasing, a step that programs already using multisampling can turn off.[3]

Signed distance fields, which store the distance to the edge in a texture, are a fourth option, used especially for text, and are described in [[Text and fonts in games|Background/Text and fonts in games]].

## Libraries

### Skia

Skia is an open-source 2D graphics library sponsored and managed by Google and released under the BSD license. It provides common drawing interfaces on many platforms, and it is the graphics engine of Google Chrome, ChromeOS, Android, Flutter and Mozilla Firefox, among other products.[5]

### NanoVG

NanoVG is a small antialiased vector graphics library for OpenGL, with an interface modeled on the HTML5 canvas. Its OpenGL backend supports OpenGL 2.0, OpenGL ES 2.0, the OpenGL 3.2 core profile and OpenGL ES 3. It needs a stencil buffer and fills paths with the even-odd rule by default. Its page states that the project is not actively maintained.[3]

### Vello

Vello is a set of 2D vector renderers written in Rust by the Linebender project. The original Vello is a compute-centric renderer that does most of its work in graphics processor compute shaders, and its page now calls it an experimental implementation for graphics processors that support compute. Two newer renderers share an architecture called sparse strips. Vello CPU runs on the central processor and is optimized for multiple threads and SIMD instructions. Vello GPU prepares paths on the central processor and uses the graphics processor to rasterize and composite them, with a WebGL2 backend and a wgpu backend that do not need compute shaders. The project describes Vello CPU as the most mature of the three, and Vello GPU as intended to become its main production renderer for graphics processors.[4]

## See also

- [[Aliasing|Background/Aliasing]]
- [[Drawing only what changed|Background/Drawing only what changed]]
- [[Color and transparency|Background/Color and transparency]]

## References

1. Loop, Charles; Blinn, Jim. ["Chapter 25. Rendering Vector Art on the GPU"](https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch25.html). *GPU Gems 3*. NVIDIA. Retrieved December 15, 2026.
2. ["NV_path_rendering"](https://skia.googlesource.com/external/github.com/KhronosGroup/OpenGL-Registry/+/master/extensions/NV/NV_path_rendering.txt). *OpenGL Registry*. Khronos Group. September 9, 2014. Retrieved December 15, 2026.
3. ["NanoVG"](https://github.com/memononen/nanovg). GitHub. Retrieved December 15, 2026.
4. ["Vello"](https://github.com/linebender/vello). Linebender. GitHub. Retrieved December 15, 2026.
5. ["Skia"](https://skia.org/docs/). *Skia documentation*. Google. Retrieved December 15, 2026.
