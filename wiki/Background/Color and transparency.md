# Color and transparency

---

In computer graphics, **color and transparency** covers two ways that the numbers in an image differ from the light and coverage that they stand for. The first is gamma. Most image files and screens store color in a nonlinear form, the sRGB color space, so that a value halfway between black and white does not give half the light. Lighting, blending and filtering give correct results only when they work on linear values, so a renderer must convert colors at the right steps. The second is the alpha channel, the value that says how much of a pixel a surface covers. Alpha can be stored straight, with color and alpha independent, or premultiplied, with the color already scaled by alpha.

The two choices explain a common fault in 2D and 3D games: dark fringes or light halos around the soft edges of sprites, leaves and decals. When a texture with straight alpha is filtered, the colors hidden in its fully transparent pixels leak into its visible edge. Engines avoid this by filling those hidden pixels with the colors next to them, or by working in premultiplied alpha, and by doing their blending in linear color.

**Contents**

- 1 Gamma and sRGB
  - 1.1 Errors in gamma space
  - 1.2 sRGB in hardware
- 2 Straight and premultiplied alpha
- 3 Dark fringes and halos
- 4 In Godot
  - 4.1 Colors in 3D shaders
  - 4.2 Vertex colors
  - 4.3 Light energy
- 5 See also
- 6 References

## Gamma and sRGB

A display does not turn its input values into light in a straight line. Larry Gritz and Eugene d'Eon of NVIDIA describe the response as roughly a power curve, whose exponent is called the gamma. A typical value is 2.2, and real displays fall between about 2.0 and 2.4. With a gamma of 2.2, a pixel at 50 percent gives much less than half the light of a pixel at 100 percent. Black and white stay the same, and only the middle tones move. By convention, JPEG photos are stored already corrected for a gamma of 2.2, so most photos, scans and paintings hold nonlinear values. This also gives 8-bit images more precision in dark tones, where the eye is more sensitive.[1]

The sRGB color space fixes one such curve. The Khronos Group's OpenGL ES extension for sRGB textures says that its transfer function is roughly a power function with a gamma of 2.2. To turn an sRGB value *c* between 0 and 1 into a linear value, it divides by 12.92 when *c* is at most 0.04045, and otherwise raises (*c* + 0.055) / 1.055 to the power 2.4. The alpha component is left as it is.[2]

### Errors in gamma space

Arithmetic on nonlinear values gives wrong answers. Gritz and d'Eon give several examples. When a mipmap, a smaller copy of a texture, averages a black texel and a white texel, the result is 0.5, but on a display with a gamma of 2.0 it shows at about a quarter of full brightness, so textures change brightness with distance. A surface lit at 60 degrees should reflect half as much light as one lit head-on, but in gamma space it looks a quarter as bright, which makes shadow edges too sharp and corners too dark. Their cure has three steps: assume a display gamma of about 2.2, convert color textures to linear values before use, and apply the inverse curve only as the last step before display. Normal maps, heights, alpha and other data that are not color stay as they are.[1]

### sRGB in hardware

Graphics processors can do the conversions themselves. When a texture has an sRGB format, the hardware turns each texel into a linear value as it reads it, so the shader receives linear color. The Khronos extension says that implementations should ideally convert each sample before filtering, but that they may convert after filtering instead.[2] Gritz and d'Eon report that NVIDIA's GeForce 8 graphics processors and later convert before filtering, while older ones applied the curve after filtering, which gives the wrong average.[1]

A framebuffer can also have an sRGB format. When the program writes linear color to it, the hardware encodes the result to sRGB. When blending is on, the Khronos extension says that the red, green and blue values already in the framebuffer must be converted to linear before the blend, and the result is converted back to sRGB afterward. Alpha is not converted in either direction.[2] Without an sRGB framebuffer, a shader can apply the curve itself, but Gritz and d'Eon note that blending is then done on nonlinear values and gives wrong results.[1]

## Straight and premultiplied alpha

Microsoft's documentation for the Win2D graphics library describes the two forms of alpha. With straight alpha, the red, green and blue values give the color of the thing that is drawn, and alpha gives how solid it is, so each can change without the other. With premultiplied alpha, the color values give how much color the thing adds to the result, and alpha gives how much it hides what lies behind it. To convert straight color to premultiplied, the program multiplies red, green and blue by alpha. To convert back, it divides them by alpha.[3]

The forms use different formulas to draw one layer over another. Where *S* is the source being drawn and *D* is the color already there:[3]

| Form | Result |
|---|---|
| Straight alpha | *S*.rgb × *S*.a + *D*.rgb × (1 − *S*.a) |
| Premultiplied alpha | *S*.rgb + *D*.rgb × (1 − *S*.a) |

With straight alpha, a fully transparent pixel can still hold any color. In Win2D's own example, its built-in transparent color is white with zero alpha. With premultiplied alpha, a fully transparent pixel has no color left, so only one value means fully transparent: zero in all four channels. The documentation states that renderers use premultiplied alpha because it gives better results when they filter images or combine layers. Win2D takes colors in straight alpha through its programming interface, but it stores bitmaps in premultiplied form and converts image files to that form when it loads them.[3]

Image files often use straight alpha. The PNG format stores alpha that is not premultiplied. The format's rationale explains that this lets images with separate transparency masks be stored without loss, and that premultiplying would lose for good any image data hidden by the mask, in effect compositing the image against black. Its authors chose the more general form and did not want to require every viewer to handle both.[4]

## Dark fringes and halos

The trouble comes at the soft edge of a sprite, where opaque pixels meet transparent ones. When the texture is drawn with bilinear filtering, the graphics processor mixes each sample from neighboring texels. With straight alpha, it mixes their colors and their alphas separately. The color of a transparent texel is invisible on its own, but at the edge it is blended into the visible result.

A worked example with the formulas above shows the size of the error. Take an opaque red texel, (1, 0, 0) with alpha 1, next to a transparent texel that holds black, (0, 0, 0) with alpha 0. Halfway between them, straight filtering gives the color (0.5, 0, 0) with alpha 0.5, and the straight formula adds 0.25 of red to half of the background. The premultiplied texels are (1, 0, 0, 1) and (0, 0, 0, 0), so the same sample is (0.5, 0, 0, 0.5), and the premultiplied formula adds 0.5 of red, the amount that half-covered red should add. With straight alpha, the edge is darker than either the sprite or the background, which shows as a dark outline. If the hidden color is white instead, as in Win2D's transparent color, the edge turns pale, which shows as a light halo.

Godot's documentation describes the same outline effect for textures that are exported from an image editor and drawn with bilinear filtering, and it offers both common fixes. One fills the transparent pixels at the edge with the colors of their opaque neighbors, so that the color that leaks in is the right one. The other converts the texture to premultiplied alpha, which removes the hidden colors altogether, but the texture must then be drawn with a premultiplied blend mode.[5] Gritz and d'Eon add that nonlinear data leads to wrong alpha values and compositing faults, so a soft edge is blended correctly only when the blend also happens in linear color.[1] The same edge problem arises when a figure is cut out of a photo, where [[matting|Background/Background removal]] produces partly covered pixels around hair and fur.

## In Godot

The Godot engine's import settings for images include both fixes. **Fix Alpha Border** puts the color of the surrounding pixels into the transition from transparent to opaque areas. The documentation recommends leaving it on unless it causes a problem with a particular image. **Premult Alpha** converts the texture to premultiplied alpha on import. In 2D, such a texture needs a CanvasItemMaterial with the Premul Alpha blend mode, and in 3D a BaseMaterial3D with the same blend mode.[5]

The documentation lists two related settings. Generated mipmaps add roughly 33 percent to a texture's memory. The documentation recommends them in 3D, but in 2D only when the project visibly benefits, such as when the camera zooms out. The **HDR as sRGB** setting is for high dynamic range images that wrongly hold sRGB data instead of linear data. Turning it on for a correct image makes the image too dark.[5]

### Colors in 3D shaders

Godot's Forward+ and Mobile renderers work in linear color, but the engine's `Color` type normally holds sRGB values. The class reference says that the red, green and blue parts are expected to be encoded as sRGB unless something else is stated, that lighting calculations need linear values, and that `srgb_to_linear()` and `linear_to_srgb()` convert between the two. Alpha is always linear.[6] In a shader, the hint `source_color` marks a color uniform or a color texture. The shader documentation calls the hint necessary in these two renderers for any texture that holds sRGB color. Without it, the texture looks washed out.[7]

The same fault can come from code. A program that hands an sRGB color to a shader value without the hint, or that packs colors into a vector or a data texture, has to convert them itself. If it does not, the color comes out too bright and too pale, because the shader reads the encoded value as an amount of light.

### Vertex colors

A mesh in Godot stores each vertex color in four bytes. The engine's source code multiplies each channel by 255 and limits it to the range from 0 to 255, so a value above 1 becomes exactly 1 and a negative value becomes 0, with no warning.[8] A size, a distance or a bright color that is stored in a vertex color is therefore cut off at 1. The custom channels of a mesh can hold larger numbers when their format is one of the half or full float types. The format with the number 0, which a channel has when no other is given, is again one byte for each value, from 0 to 1.[9]

Vertex colors are taken as linear by default. The material setting `vertex_color_is_srgb` tells the Forward+ and Mobile renderers to convert them.[10]

### Light energy

The energy that is set on a light is not the number that the renderer uses. When physical light units are off, the source code of Godot 4.7.1 multiplies the energy of each directional light by pi before it sends it to the shaders.[11] The built-in light functions divide by pi again in their diffuse formulas, so there the two steps cancel.[12] The built-in fog, however, adds the glow around the sun from the multiplied value.[13] In a shader of one's own that copies the fog or the lighting with the energy from the Light3D node, the part that comes from the light is thus too dark by a factor of about 3.14, unless the shader includes the same step.

## See also

- [[Aliasing|Background/Aliasing]]
- [[Shader compilation stutter|Background/Shader compilation stutter]]
- [[Procedural meshes in Godot|Background/Procedural meshes in Godot]]
- [[Depth testing and overdraw|Background/Depth testing and overdraw]]
- [[Color palettes for game worlds|Background/Color palettes for game worlds]]

## References

1. Gritz, Larry; d'Eon, Eugene. ["Chapter 24. The Importance of Being Linear"](https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch24.html). *GPU Gems 3*. NVIDIA. Retrieved December 13, 2026.
2. Ribble, Maurice; et al. (September 14, 2011). ["EXT_sRGB"](https://skia.googlesource.com/external/github.com/KhronosGroup/OpenGL-Registry/+/master/extensions/EXT/EXT_sRGB.txt). *OpenGL Registry*. Khronos Group. Retrieved December 13, 2026.
3. ["Premultiplied alpha"](https://learn.microsoft.com/en-us/windows/apps/develop/win2d/premultiplied-alpha). *Win2D documentation*. Microsoft. Retrieved December 13, 2026.
4. ["Rationale"](https://www.w3.org/TR/PNG-Rationale.html). *PNG (Portable Network Graphics) Specification*. World Wide Web Consortium. Retrieved December 13, 2026.
5. ["Importing images"](https://docs.godotengine.org/it/4.5/_sources/tutorials/assets_pipeline/importing_images.rst.txt). *Godot Engine documentation* (4.5). Retrieved December 13, 2026.
6. ["Color.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/Color.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
7. ["Shading language"](https://docs.godotengine.org/en/4.6/tutorials/shaders/shader_reference/shading_language.html). *Godot Engine documentation* (4.6). Retrieved December 26, 2026.
8. ["servers/rendering/rendering_server.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/rendering_server.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
9. ["Mesh.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/Mesh.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
10. ["BaseMaterial3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/BaseMaterial3D.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
11. ["light_storage.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/renderer_rd/storage_rd/light_storage.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
12. ["scene_forward_lights_inc.glsl"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/renderer_rd/shaders/scene_forward_lights_inc.glsl). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
13. ["scene_forward_mobile.glsl"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/renderer_rd/shaders/forward_mobile/scene_forward_mobile.glsl). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
