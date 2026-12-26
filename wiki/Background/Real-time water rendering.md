# Real-time water rendering

---

In real-time computer graphics, **real-time water rendering** is the set of techniques that games and other interactive programs use to draw oceans, lakes, rivers and pools fast enough to update many times per second. A water shader imitates several optical effects: reflection, refraction, the loss of red light with depth that makes deep water dark and blue, scattering, and the bright patterns called caustics. The Fresnel effect, by which water reflects little light when seen from above and almost all of it at a glancing angle, is computed in renderers such as Google's Filament with Schlick's approximation.

The moving surface is built from waves. Simple shaders add a few sine or Gerstner waves on the mesh, ocean simulations sum many waves from a statistical spectrum with the fast Fourier transform, and fine ripples go into normal maps that scroll or follow a flow map. Near the shore, shaders use the water's depth to fade the edge and draw foam. Reflections come from screen-space reflections, reflection probes or planar reflections, which differ in cost and in what they can show. On weak graphics processors transparency is costly, so engines offer opaque, masked and dithered alternatives to alpha blending.

| **Real-time water rendering** | |
|---|---|
| Field | Real-time computer graphics |
| Optical effects | Reflection; refraction; absorption; scattering; caustics |
| Fresnel model | Schlick's approximation; water reflects about 2% head-on |
| Wave models | Summed sine waves; Gerstner waves; FFT ocean spectra |
| Fine detail | Scrolling normal maps; flow maps for rivers |
| Reflection methods | Screen-space reflections; reflection probes; planar reflections |
| Shore effects | Depth-based opacity and foam; proximity fade |

**Contents**

- 1 Optics of water
  - 1.1 Reflection, refraction and the Fresnel effect
  - 1.2 Absorption and scattering
  - 1.3 Caustics
- 2 Surface waves
  - 2.1 Summed sine and Gerstner waves
  - 2.2 FFT ocean spectra
  - 2.3 Normal maps and flow maps
- 3 Depth and shore effects
- 4 Reflections
- 5 Water on weak GPUs
- 6 See also
- 7 References

## Optics of water

### Reflection, refraction and the Fresnel effect

Where air meets water, part of the light is reflected and the rest enters the water and bends, an effect called refraction. Jerry Tessendorf's course notes "Simulating Ocean Water" write the light that leaves the surface toward a viewer as reflected sunlight and skylight, both weighted by the surface's reflectivity, plus light that comes up from inside the water, weighted by a transmission coefficient. The reflectivity depends on the angle of view: it is low when the surface is seen from high above and high when the view grazes the surface. That angle depends mostly on the slope of the surface, so in Tessendorf's account slopes shape the look of the water more than wave heights do.[1]

The change of reflectance with angle is called the Fresnel effect. Google's Filament renderer computes it with an approximation that Christophe Schlick described in 1994, and its documentation writes it as `F = f0 + (f90 - f0) * (1 - v·h)^5`, where `f0` is the reflectance when light arrives along the surface normal, `f90` the reflectance at grazing angles, and `v·h` the cosine of the angle between the view direction and the half vector, the direction halfway between the view and the light. Filament states that every material has a Fresnel reflectance of 100% at grazing angles, and its table of materials gives water an `f0` of 2% and a refractive index of 1.33.[2]

Mark Finch's chapter "Effective Water Simulation from Physical Models" in the book *GPU Gems* (2004) sets opacity from the angle of view, so that its water is more transparent when seen straight on. The chapter also notes that a per-pixel Fresnel term could be computed by passing the view vector to the pixel shader.[3]

Godot and Unreal Engine both compute refraction from images of the scene that has already been drawn. In Godot, a material with refraction reads what has already been drawn behind the object, which makes the effect relatively fast. The material cannot refract itself or other transparent materials, however, and objects outside the screen cannot appear in it.[4] Unreal Engine's Single Layer Water shading model reads the lit scene color and depth for refraction, and it can downsample them to save time, at the cost of a blurrier view of what lies below the surface.[5]

### Absorption and scattering

Robert Stewart's oceanography textbook shows that when the absorption coefficient is constant, the intensity of light falls exponentially with distance. It writes this as `I2 = I1 * exp(-c * x)`, where `I1` and `I2` are the intensities at the start and end of the path, `c` is the attenuation coefficient and `x` is the distance traveled.[6] This form of exponential loss is generally called the Beer-Lambert law.[7] Blue light is absorbed least and red light most strongly, and in the clearest open-ocean water, called type I in Jerlov's classification, 10% of the light that enters reaches a depth of 90 meters (300 ft).[6]

In a 1993 article, Charles Braun and Sergei Smirnov of Dartmouth College explained the blue color of water as the result of selective absorption at the red end of the spectrum, where light excites vibrations of the water molecule. In their test, observers saw a blue tint through a 3-meter (10 ft) tube of water over white paper, and the authors calculated that 44% of light at 660 nanometers passes through such a tube. The blue becomes visible after light has passed through several meters of water. Braun and Smirnov add that particles in the water must scatter the light for the blue to return to the surface and reach an observer, and that skylight reflected by the surface also adds to the color seen, by an amount that depends on the viewing angle.[8]

Unreal's Single Layer Water model takes absorption and scattering as separate inputs. Each color channel has its own absorption, given in reciprocal meters, and higher scattering makes the water look thicker and more opaque, so that objects become harder to see the deeper they are.[5]

### Caustics

Caustics are patterns of light on surfaces under water, formed as the curved water surface focuses and spreads sunlight.[1] Juan Guardado and Daniel Sánchez-Crespo, in chapter 2 of *GPU Gems*, explain that computing them exactly by tracing rays is wasteful, because only a small share of the rays traced adds to the final image, often 1 to 5% in commercial software. The authors' own method assumes that the sun stands straight overhead. For each point of the floor, it finds the water surface above, refracts a vertical ray with a refractive index of 1.33, intersects the refracted ray with the floor plane and uses that point to look up a sun or sky texture. Computed per pixel on the screen, the work grows with the number of water pixels in view. Computed into a texture, the work per frame stays constant, but the choice of texture resolution becomes difficult.[9]

## Surface waves

### Summed sine and Gerstner waves

Finch's chapter, written at Cyan Worlds and used in the game *Uru: Ages Beyond Myst*, represents the height of the water as a sum of simple periodic waves. Each wave has a wavelength, an amplitude, a speed and a direction, and the normals and tangents of the surface come straight from the partial derivatives of the sum, with no need for finite differences. Directional waves model wind-driven waves on large bodies of water, while circular waves suit small pools such as the base of a waterfall, because their interference patterns never repeat. The chapter uses four geometric waves on the mesh and chooses each amplitude so that its ratio to the wavelength matches that of the median wave. The speed of each wave comes from its wavelength and gravity through the dispersion relation for water, which Finch takes from Tessendorf.[3]

Tessendorf describes Gerstner waves as an approximate solution of the equations of fluid flow, found almost 200 years ago, in which each point of the surface moves in a circle as a wave passes.[1] Finch's version adds a steepness parameter `Q`: a value of zero gives a rounded sine wave, and larger values move the vertices toward each crest to sharpen it. Values that are too large make loops form above the crests, so the chapter keeps the steepness below a limit.[3]

Finch describes the cost in terms of shader work. The chapter notes that each extra wave adds only more of the same vertex shader instructions and constants, that the simulation runs on the GPU and so does not compete with game logic and physics on the CPU, and that it needs only version 1.0 vertex and pixel shaders. Wavelengths too short for the local size of the triangles are filtered out, so the mesh does not need the same density everywhere, and more triangles can go to areas of interest.[3]

### FFT ocean spectra

For open ocean, Tessendorf's notes build the height of the surface from a large number of sine waves whose random amplitudes follow a statistical spectrum of ocean waves, and they evaluate the sum with the fast Fourier transform (FFT), a quick method for such sums. The notes use the Phillips spectrum, in which the largest waves raised by a steady wind of speed `V` have a length `L = V^2 / g`, where `g` is the acceleration of gravity. Each wave moves according to the deep-water dispersion relation `ω^2 = g k`, where `ω` is the angular frequency, `k` the wavenumber and `g` about 9.8 m/s^2 (32 ft/s^2). To sharpen the crests, the notes add a horizontal displacement that varies with the waves.[1]

The result is a square patch that tiles without seams, at the price of an artificial repetition. Tessendorf gives grid sizes in powers of two from 16 to 2048 and says that 128 to 512 are usually enough. The wave fields for the films *Waterworld* and *Titanic* were 2048 by 2048, with points about 3 centimeters (1.2 in) apart. In the 2004 version of the notes, a 512 by 512 FFT could be computed at nearly interactive rates on a processor of over 1 GHz, and the notes present a separate method, iWave, for interactive use.[1]

### Normal maps and flow maps

Normal maps, textures that tilt the shading normal at each pixel, hold detail too fine for the mesh. Finch renders a 256 by 256 normal map each frame from about 15 waves of different frequency and direction, in two to four passes, so that these small waves can move independently. The chapter reports that the fill-rate cost of making the map is negligible.[3] A simpler method scrolls tiled normal maps across the surface: Valve's *Left 4 Dead 2* had used scrolling normal maps in its swamps before it changed to flow maps.[10]

Rivers need the ripples to follow the channel. Alex Vlachos's 2010 SIGGRAPH talk "Water Flow in Portal 2" describes a flow map, a texture that stores a 2D flow vector for each point of the water at about four texels per meter, generated in Houdini from the level geometry because painting it by hand was impractical. The pixel shader distorts a tiled normal map in the direction of flow, and the length of the vector gives the speed. Because the distortion has to restart from time to time, two layers are blended, each offset by half a cycle so that the restart of one is hidden, and a noise texture breaks up the regular pulsing that remains. Compared with two scrolling normal maps, the technique added two texture fetches and 21 arithmetic instructions per pixel, at a time when the team was already at its performance limits on the Xbox 360 and on low-end PCs. In playtests of *Left 4 Dead 2*, testers made 17% fewer wrong turns with flowing water.[10]

## Depth and shore effects

Shallow water looks different from deep water, so many shaders need the depth of the water under each point. Finch's chapter stores it with the mesh. For a lake, the height of the bottom goes into each vertex, and the depth is the constant water level minus that height. For a river with a sloped surface, depth is extra vertex data, computed offline by casting rays from the surface to the riverbed or painted as a vertex color. The shader fades the water from transparent at the shore to full opacity at a chosen depth, for example from zero to about 0.9 meters (3 ft), and it also lowers the wave amplitude near the shore so that waves can lap at the edge while the mesh stays fixed against steep banks. The water is then [[alpha-blended|Background/Color and transparency]] onto the frame.[3]

Engines can also compute depth for each pixel from the depth buffer. In Godot, a shader reads the depth buffer through a texture uniform with the `hint_depth_texture` hint. The values are not linear and must be converted with the inverse projection matrix. Godot copies the screen after the opaque objects are drawn, so transparent objects do not appear in the screen texture. A material that reads the screen is itself treated as transparent.[11] A 2023 Unity article on nature shaders uses the depth difference between the transparent water surface and the opaque rock behind it, with the depth texture enabled, and sends that value to the emission output to draw a thin, foam-like line along the shore of a stream.[12]

For soft edges where water meets the shore, Godot's standard material offers proximity fade, which its documentation suggests for soft particles and for a mass of water that blends smoothly into the shore. The fade uses alpha blending, which costs more GPU time and can cause problems with the order in which transparent objects are drawn.[4]

## Reflections

Screen-space reflections (SSR) march a ray across the screen and use the depth buffer to find what each pixel reflects.[13] In Godot, a larger maximum number of steps gives longer reflections at a higher cost. Screen-space effects cannot see geometry outside the camera view or hidden behind other opaque geometry, and transparent materials are not reflected because they do not write to the depth buffer. As of Godot 4.7, SSR is available only in the Forward+ renderer, not in the Mobile or Compatibility renderers.[14] Unity's High Definition Render Pipeline (HDRP) fades screen-space reflections near the edges of the screen, and where a pixel is less smooth than a set minimum, it falls back to the next method in its reflection hierarchy. With too few ray steps, its reflections can stop abruptly.[13]

Reflection probes capture the surroundings into a cube map, a set of six square images that a surface then samples. Finch's water looked up into such a cubic environment map. It corrected the lookup by intersecting the view ray with a sphere, as if all reflected objects stood at a fixed distance, and the chapter names projected planar maps as an alternative.[3] Unity's documentation explains that a real-time probe renders each of the six faces separately from the probe's position, blurs its mipmap levels for glossy reflections and is rendered again for each level of reflection bounces. Updating every frame is the most expensive setting. Real-time probes are not compressed in memory, so sampling them usually costs more than sampling baked probes.[15] Unity's 2023 nature-shader article states that planar reflection is more expensive to compute than reflection probes.[12]

## Water on weak GPUs

Guidance for weak graphics processors warns about the cost of transparency. Advice from Android Developers, based in part on work by Arm, advises using opaque materials wherever possible, because rendering a transparent object always costs more than rendering the same object opaque, and because mobile graphics hardware makes transparency comparatively more expensive than desktop or console hardware does. Drawing the same pixel several times is called [[overdraw|Background/Depth testing and overdraw]], and the advice warns against multiple layers of transparent overdraw.[16]

Engines offer several cheaper forms. Godot's documentation calls opaque materials the fastest to render, alpha-blended materials significantly slower, especially where they overlap, and alpha scissor faster than blending and free of sorting problems. Its alpha hash mode draws semi-transparent areas with dithering, a pattern of drawn and skipped pixels. For fading with distance, the pixel alpha mode forces the material into the transparency pipeline, while the dither modes approximate transparency by drawing only a fraction of the pixels, and the mode that dithers the whole object at once is faster still.[4]

Unreal's Single Layer Water model takes another route: it works with the opaque or masked blend modes and draws water in a pass of its own after the base pass and lighting, before ordinary translucent objects. For mobile and low-end hardware, its simplest fallback is a plain translucent material with no volume integration and no SSR.[5]

## See also

- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]
- [[Wet fur, dirt and tears|Background/Wet fur, dirt and tears]]
- [[River channel patterns|Background/River channel patterns]]
- [[Waterfalls in nature|Background/Waterfalls in nature]]
- [[Fog and aerial perspective|Background/Fog and aerial perspective]]
- [[Procedural waterfalls|Background/Procedural waterfalls]]
- [[Depth testing and overdraw|Background/Depth testing and overdraw]]
- [[Color and transparency|Background/Color and transparency]]
- [[Colored lakes and rivers|Background/Colored lakes and rivers]]

## References

1. Tessendorf, Jerry (2004). ["Simulating Ocean Water"](https://jtessen.people.clemson.edu/reports/papers_files/coursenotes2004.pdf). Course notes. Clemson University. Retrieved December 25, 2026.
2. Guy, Romain; Agopian, Mathias. ["Physically Based Rendering in Filament"](https://google.github.io/filament/main/filament.html). *Filament*. Google. Retrieved December 25, 2026.
3. Finch, Mark (2004). ["Chapter 1. Effective Water Simulation from Physical Models"](https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-1-effective-water-simulation-physical-models). *GPU Gems*. NVIDIA Developer. Retrieved December 25, 2026.
4. ["Standard Material 3D and ORM Material 3D"](https://docs.godotengine.org/en/4.3/tutorials/3d/standard_material_3d.html). *Godot Engine documentation* (4.3). Retrieved December 25, 2026.
5. ["Single Layer Water Shading Model"](https://dev.epicgames.com/documentation/unreal-engine/single-layer-water-shading-model-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 25, 2026.
6. Stewart, Robert H. ["6.10: Light in the Ocean and Absorption of Light"](https://geo.libretexts.org/Bookshelves/Oceanography/Introduction_to_Physical_Oceanography_(Stewart)/06%3A_Temperature_Salinity_and_Density/6.10%3A_Light_in_the_Ocean_and_Absorption_of_Light). *Introduction to Physical Oceanography*. LibreTexts. Retrieved December 25, 2026.
7. Hautala, Susan. ["Absorption"](https://uw.pressbooks.pub/ocean285/chapter/absorption/). *Physics Across Oceanography: Fluid Mechanics and Waves*. UW Pressbooks. Retrieved December 25, 2026.
8. Braun, C. L.; Smirnov, S. N. (1993). ["Why is water blue?"](https://www.webexhibits.org/causesofcolor/ref/Braun-Smirnov.html). *Journal of Chemical Education*. 70 (8): 612. Reprinted at *WebExhibits*. Retrieved December 25, 2026.
9. Guardado, Juan; Sánchez-Crespo, Daniel (2004). ["Chapter 2. Rendering Water Caustics"](https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-2-rendering-water-caustics). *GPU Gems*. NVIDIA Developer. Retrieved December 25, 2026.
10. Vlachos, Alex (2010). ["Water Flow in Portal 2"](https://www.advances.realtimerendering.com/s2010/Vlachos-Waterflow(SIGGRAPH%202010%20Advanced%20RealTime%20Rendering%20Course).pdf). *Advances in Real-Time Rendering in 3D Graphics and Games*, SIGGRAPH 2010. Retrieved December 25, 2026.
11. ["Screen-reading shaders"](https://docs.godotengine.org/en/4.3/tutorials/shaders/screen-reading_shaders.html). *Godot Engine documentation* (4.3). Retrieved December 25, 2026.
12. Chen, Tracy (July 28, 2023). ["How to make nature shaders with Shader Graph in 2022 LTS"](https://unity.com/blog/engine-platform/nature-shaders-with-shader-graph-in-2022-lts). *Unity Blog*. Unity Technologies. Retrieved December 25, 2026.
13. ["Screen space reflection (SSR) reference"](https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.1/manual/reference-screen-space-reflection.html). *High Definition RP documentation* (17.1). Unity Technologies. Retrieved December 25, 2026.
14. ["Environment and post-processing"](https://docs.godotengine.org/en/stable/tutorials/3d/environment_and_post_processing.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 26, 2026.
15. ["Optimize reflections"](https://docs.unity.com/en-us/engine/current/manual/lighting-overview/reflections/ref-probe-performance). *Unity Manual*. Unity Technologies. Retrieved December 25, 2026.
16. ["Materials and shaders"](https://developer.android.com/games/optimize/materials). *Android Developers*. Google. February 26, 2026. Retrieved December 25, 2026.

*Categories: Computer graphics | Rendering techniques | Water*
