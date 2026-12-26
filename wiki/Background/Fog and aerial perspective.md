# Fog and aerial perspective

---

In atmospheric optics and computer graphics, **fog and aerial perspective** are the ways in which air between a viewer and a distant object changes how that object looks. Light from the object is scattered and absorbed on its way to the eye, while light from the sun and sky is scattered into the line of sight. Over a long enough path, the object loses contrast and takes on the color of the air. Clean air looks blue, because its molecules scatter short wavelengths most, while haze looks gray or white, because its larger particles scatter all colors more evenly. Weather services set visibility thresholds for these conditions, and painters since the 15th century have imitated the effect to suggest depth.

Games draw the effect cheaply by blending each pixel toward a fog color by an amount that depends on its distance, using linear, exponential or squared exponential formulas. Engines such as Unreal Engine and Godot add height fog, which thickens near the ground, and tint the fog with the sun and sky. Volumetric fog, which stores density and lighting in a low-resolution 3D grid fitted to the camera, lets fog respond to lights and shadows but costs much more. Physically based sky models compute sky color and aerial perspective from the scattering properties of the atmosphere itself, and one such model from 2020 runs on phones.

**Contents**

- 1 Light in the air
  - 1.1 Scattering by molecules
  - 1.2 Scattering by larger particles
  - 1.3 Extinction and in-scattering
- 2 Visibility, mist, fog, haze and smog
- 3 Aerial perspective in painting
- 4 Distance fog in graphics
  - 4.1 Fog formulas
  - 4.2 Fog in modern engines
- 5 Height fog
- 6 Volumetric fog
- 7 Physically based sky and atmosphere
- 8 Cost on weak graphics processors
- 9 See also
- 10 References

## Light in the air

### Scattering by molecules

Rayleigh scattering is the scattering of light by particles that are smaller than its wavelength, such as the molecules of the air, and it grows stronger as the wavelength gets shorter.[1] Blue light is therefore scattered more than red, and this is why the sky overhead looks blue.[1] When the sun is low, its light crosses a long path through the air, blue light is scattered out of the direct beam, and the red light that remains gives the colors of sunrise and sunset.[1] Stephen Corfidi of the NOAA Storm Prediction Center gives the size of the effect: air scatters violet light three to four times more effectively than it scatters the longer wavelengths.[2]

### Scattering by larger particles

Particles that are larger than the wavelength of light, often called aerosols, scatter light in another way, described by Mie theory.[1] The wavelength dependence of Mie scattering is much weaker than that of Rayleigh scattering, which is why clouds look white.[1] Pollution aerosols come in a wide range of sizes, so the scattering they cause is not strongly wavelength dependent, and hazy daytime skies look grayish or even white instead of bright blue.[2]

Scattering also has a direction. A phase function describes how much light a medium scatters at each angle, and in his 2020 sky model Sébastien Hillaire used the Cornette-Shanks phase function for Mie scattering, with a default asymmetry value of 0.8, while noting that the simpler Henyey-Greenstein function also suits the task.[3] The same model treats the atmosphere as three media: Rayleigh scattering by air, Mie scattering by aerosols, and ozone, which absorbs light without scattering it.[3]

### Extinction and in-scattering

Light that travels through air loses energy by absorption and by out-scattering, which sends it off in another direction. Their sum is called extinction: `sigma_t = sigma_a + sigma_s`, with `sigma_a` the absorption coefficient and `sigma_s` the scattering coefficient.[3] The World Meteorological Organization (WMO) defines the extinction coefficient in the same way, as a measure of attenuation by both absorption and scattering, and notes that in the air scattering is the main part.[4]

Over a path of uniform air, the light that survives falls off exponentially with distance. The WMO's guide calls this Bouguer-Lambert law the basic equation of visibility measurement. It writes the law as `F = F0 * e^(-sigma * x)`, where `F0` is the luminous flux at the start, `F` the flux after a path of length `x`, and `sigma` the extinction coefficient.[4] The fraction that survives, `F / F0`, is called transmittance, and in a medium whose density varies, it is the exponential of the extinction summed along the path.[3]

The air also adds light: in-scattering is light from the sun and sky that the air along a view ray scatters toward the viewer. Hillaire's method computes both the in-scattered light and the transmittance toward the camera, and uses them to change the color of distant surfaces.[3]

## Visibility, mist, fog, haze and smog

Koschmieder's law, as the WMO guide gives it, says that the apparent contrast of an object falls off in the same exponential way. It reads `Cx = C0 * e^(-sigma * x)`, where `C0` is the contrast close up and `Cx` the contrast at distance `x`.[4] An object stops being seen when its contrast falls below a threshold. Koschmieder proposed a threshold of 0.02 in 1924, while aviation uses 0.05.[4] The WMO defines the meteorological optical range (MOR) as the length of path in which a collimated beam from a 2,700 K lamp loses 95 percent of its luminous flux, which gives `MOR = ln(20) / sigma`, or about `3 / sigma`.[4] The UK Met Office's automatic sensors find the extinction coefficient from the forward scattering of a xenon strobe beam, with reasonable accuracy for visibilities from a few tens of meters to a few tens of kilometers. The Met Office says that the result is close to, but not the same as, visibility judged by the contrast of a distant object against its background.[5]

The Met Office defines fog as obscurity in the surface layers of the atmosphere caused by a suspension of water droplets, with a visibility below 1 kilometer (0.6 mi) under international aviation agreement. Its public forecasts use the stricter limit of 180 meters (590 ft).[6] Mist is the same kind of obscurity when visibility is 1,000 meters (0.6 mi) or more, and it is made of water droplets at a lower density than fog.[6] Haze is different: it is a suspension of extremely small, dry particles that are invisible to the naked eye but give the air an opalescent look.[6] Environment and Climate Change Canada describes smog as poor air quality, often with reduced visibility, made of a mixture of pollutants, mainly ground-level ozone and particulate matter, and it lists poor visibility and haze among its effects.[7]

## Aerial perspective in painting

The National Gallery in London defines aerial or atmospheric perspective as the pictorial equivalent of the way the colors and tones of a landscape change, because of the atmosphere, as it recedes from the viewer.[8] Painters achieve it with gradual changes of tone between foreground and background.[8] According to the gallery, the effect first appears in early 15th-century Netherlandish painting and was taken up later by Italian painters. Alberti described the phenomenon inaccurately in *De Pictura*, and Leonardo da Vinci studied it more thoroughly in his writings.[8] The Tate describes the same technique as resting on the observation that the atmosphere appears more blue in the distance.[9]

## Distance fog in graphics

### Fog formulas

The fixed-function graphics interfaces, such as OpenGL and Direct3D 9, offered fog as a built-in step. For each vertex or each pixel, they compute a fog factor `f` from the distance to the viewer and use it to blend the object's color with a fog color. The factor usually starts at 1.0 near the camera, where the object keeps its own color, and falls to 0.0 far away, where only the fog color remains.[10]

OpenGL defined three modes. Linear fog falls off evenly between a start distance and an end distance: `f = (e - c) / (e - s)`, where `c` is the distance from the eye, `s` the start and `e` the end.[11] Exponential fog uses `f = exp(-d * c)`, where `d` is the fog density.[11] Squared exponential fog uses `f = exp(-(d * c)^2)`.[11] In the text of the EXT_fog_coord extension, `c` is the distance in eye coordinates from the eye to the center of the fragment, or, when the extension is used, a fog coordinate that the program supplies for each vertex.[11]

Direct3D 9 offers three matching modes, D3DFOG_LINEAR, D3DFOG_EXP and D3DFOG_EXP2, and its linear factor is 1.0 at the start distance and 0.0 at the end distance.[10] Its documentation describes the density as an arbitrary value from 0.0 to 1.0 and gives two ways to measure the distance: range-based fog uses the distance from the camera to a vertex, while non-range-based fog uses the absolute depth along the camera's axis.[10] The factor then scales the color of the polygon, and the result is added to the fog color scaled by the inverse of the factor, so the result moves from the object's color toward the fog color as distance grows.[10] Both pixel fog and vertex fog support the linear and exponential formulas.[10]

### Fog in modern engines

In Godot 4, the Environment resource has two fog modes: an exponential mode, which the documentation calls a physically based model defined mainly by density, and a depth mode, a simple model defined by start and end distances and a custom curve.[12] In depth mode, an end distance of zero uses the camera's far distance.[12] The fog has its own light color and energy.[12] A sun scatter setting draws the scene's directional lights into the fog color depending on the view angle.[12]

Godot's aerial perspective setting blends the fog color toward the color of the background sky, which the documentation says is useful for aerial perspective in large scenes with thin fog. The setting needs a sky background and has a small performance cost when used.[12] A separate sky affect setting controls how far fog covers the sky itself.[12]

## Height fog

Fog forms in the surface layers of the atmosphere,[6] and engines offer fog whose density depends on height. Unreal Engine's exponential height fog creates more density in low places of a map and less in high places, with a smooth change between them.[13] Its Fog Density value acts as the thickness of the fog layer, and Fog Height Falloff sets how fast density grows as height drops.[13] Other settings add a start distance before which no fog is drawn and a second fog layer at another height.[13] The fog uses two colors, one for the side that faces the main directional light and one for the opposite side, and directional inscattering approximates light from a directional light with a cone around its direction.[13]

Godot's height fog has a height at which the effect begins and a height density that increases fog as height decreases. A negative value makes fog increase with height instead.[12] In the shader source of the Mobile renderer (4.7.1), the amount of height fog follows from the height of the point alone, not from its distance to the camera, and the larger of the height and distance amounts is used.[14]

## Volumetric fog

Bartlomiej Wronski of Ubisoft Montreal, presenting at SIGGRAPH 2014, described the analytical, exponential distance fog of the previous console generation as unable to handle varying density and shadowing.[15] His technique for *Assassin's Creed IV* stored the fog in a volume texture aligned with the camera frustum, 160 by 90 cells across and 64 or 128 depth slices depending on the platform, with the slices spaced exponentially so that more of them lie near the camera.[15] The method fills each cell with density from [[Perlin noise|Background/Noise for terrain and placement]] animated by wind and with light from the main light (the sun or moon), a constant ambient term and point lights, then marches through the volume along each view ray to accumulate in-scattering and extinction, and finally applies the result to the scene with one filtered lookup.[15] The slides give a total cost of about 1.1 ms, or 1.6 ms at double resolution, and describe the data in the volume as low-frequency information.[15]

Unreal Engine's volumetric fog computes density and lighting at every point in the camera frustum and stores them in low-resolution volume textures aligned to the frustum. It also uses a heavy temporal reprojection filter, with a different sub-voxel jitter each frame. The filter makes fast-changing lights, such as muzzle flashes, leave lighting trails.[16]

Godot 4 also has volumetric fog, computed in a froxel buffer (froxels being the frustum-aligned cells of such a grid) over a limited distance from the camera.[17] Its settings include density, albedo (the color of the fog when lit), emission, an anisotropy value from -1.0 to 1.0 that controls forward or backward scattering, a length over which fog is computed, and a detail spread that places more depth slices near the camera.[17] Fog volumes in the shapes of an ellipsoid, cone, cylinder or box add local fog, or remove fog with a negative density, and can take a 3D noise texture.[17] Because the fog stops at a finite range, the documentation suggests combining it with non-volumetric fog to hide distant areas.[17] Thin fog volumes can flicker as the camera moves, and high densities can cause color banding.[17]

## Physically based sky and atmosphere

Physically based sky models compute the sky color and the aerial perspective on distant terrain from the Rayleigh and Mie scattering of a modeled atmosphere. Eric Bruneton and Fabrice Neyret's 2008 paper "Precomputed Atmospheric Scattering" renders the atmosphere in real time from any viewpoint between the ground and outer space, with multiple Rayleigh and Mie scattering, sky color, aerial perspective, and light shafts and shadows cast by mountains.[18] It precomputes the light transport so that it can be evaluated at run time in constant time, without sampling, and the authors describe a precomputation on the graphics processor that takes a few seconds.[18]

Hillaire's 2020 paper "A Scalable and Production Ready Sky and Atmosphere Rendering Technique" avoids the high-dimensional tables of such methods and approximates multiple scattering in real time, so that the makeup of the atmosphere can change without long table updates.[3] It uses small lookup textures, among them a sky-view table of 200 by 100 texels on PC and 96 by 50 on mobile, and an aerial perspective volume of 32 by 32 cells over the screen with 32 depth slices covering 32 kilometers (20 mi).[3] The aerial perspective volume stores in-scattered light in its color channels and transmittance in its alpha channel, and it is applied to opaque objects as a post process after lighting.[3]

## Cost on weak graphics processors

The fixed-function interfaces could compute the fog factor once per vertex or once per pixel.[10] Unreal Engine's documentation puts the cost of its exponential height fog close to that of two layers of constant-density height fog, and says that a far start distance lets the depth buffer skip pixels near the viewer, which can cut the cost to half or less.[13] In Godot, aerial perspective carries a small extra cost,[12] and so do the volumetric fog's inject settings for global illumination and ambient light.[17]

Volumetric fog does more work. In Wronski's design, every cell of the grid is lit once before the grid is marched, with shadows for the main light taken from downsampled exponential shadow maps, and the cost of almost all passes does not depend on the screen resolution.[15] Unreal Engine gives reference costs for a console and a desktop graphics card, not for [[integrated laptop GPUs|Background/Integrated laptop GPUs]]: about 1 ms on a PlayStation 4 at High settings and about 3 ms on an NVIDIA GTX 970 at Epic settings, which use eight times as many cells. Shadow-casting point and spot lights cost about three times as much in the fog as unshadowed ones, and the feature is turned off at the Low and Medium shadow quality levels.[16]

As of December 2026, the stable Godot documentation says that volumetric fog works only in the Forward+ renderer and not in the [[Mobile|Background/Godot's Mobile renderer and draw calls]] or Compatibility renderers.[17] Smaller volume sizes run faster, and fewer depth slices also run faster but can cause artifacts when the camera moves. A light whose volumetric fog energy is set to zero is left out of the fog, which slightly improves performance.[17] The documentation also describes faking volumetric fog with camera-facing or fixed quads that carry a fog texture, an approach that works in every renderer and generally costs less, at the price of a less realistic falloff when the camera enters the fog and of sorting problems between [[transparent sprites|Background/Particles on a budget]].[17]

Hillaire's technique scales down to phones. He reports a total time of 0.31 ms at 1280 by 720 pixels on an NVIDIA 1080, and a sky cost of roughly 1 ms on an iPhone 6s in Epic Games' *Fortnite*.[3] By his measurement, updating the tables of the Bruneton model took 250 ms, 99 percent of it in the repeated passes that estimate multiple scattering, a cost that his method avoids with a multiple-scattering table that needs no repeated passes.[3]

## See also

- [[Light shafts and volumetric light|Background/Light shafts and volumetric light]]
- [[Depth testing and overdraw|Background/Depth testing and overdraw]]
- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]
- [[Color and transparency|Background/Color and transparency]]

## References

1. ["Rayleigh Scattering and Mie Scattering"](https://acd-ext.gsfc.nasa.gov/anonftp/acd/daac_ozone/Lecture4/Text/Lecture_4/raymie.html). *NASA Goddard Space Flight Center*. Retrieved December 25, 2026.
2. Corfidi, Stephen F. (September 2014). ["The Colors of Sunset and Twilight"](https://www.spc.noaa.gov/publications/corfidi/sunset). *NOAA/NWS Storm Prediction Center*. Retrieved December 25, 2026.
3. Hillaire, Sébastien (2020). ["A Scalable and Production Ready Sky and Atmosphere Rendering Technique"](https://doi.org/10.1111/cgf.14050). *Computer Graphics Forum*. 39 (4): 13–22. doi:10.1111/cgf.14050.
4. ["Measurement of Visibility"](https://old.wmo.int/extranet/pages/prog/www/IMOP/publications/CIMO-Guide/Prelim_2018_ed/8_I_9_en_MR_tc.pdf). *Guide to Instruments and Methods of Observation, Volume I, Chapter 9*. World Meteorological Organization. Retrieved December 25, 2026.
5. ["How we measure visibility"](https://weather.metoffice.gov.uk/guides/observations/how-we-measure-visibility). *Met Office*. Retrieved December 25, 2026.
6. ["What is the difference between mist, fog and haze?"](https://metoffice.gov.uk/learning/fog/difference-mist-and-fog). *Met Office*. Retrieved December 25, 2026.
7. ["Smog"](https://www.canada.ca/en/environment-climate-change/services/air-pollution/issues/smog-causes-effects.html). *Government of Canada*. Environment and Climate Change Canada. July 15, 2014. Retrieved December 25, 2026.
8. ["Aerial perspective"](https://www.nationalgallery.org.uk/paintings/glossary/aerial-perspective). *The National Gallery*. Retrieved December 25, 2026.
9. ["Perspective"](https://www.tate.org.uk/art/art-terms/p/perspective). *Tate*. Retrieved December 25, 2026.
10. ["Fog Formulas (Direct3D 9)"](https://learn.microsoft.com/en-us/windows/win32/direct3d9/fog-formulas). *Microsoft Learn*. Microsoft. Retrieved December 25, 2026.
11. ["EXT_fog_coord"](https://github.com/KhronosGroup/OpenGL-Registry/blob/main/docs/fog_coord.txt). *OpenGL Registry*. Khronos Group. June 21, 1999. Retrieved December 25, 2026.
12. ["Environment"](https://docs.godotengine.org/en/stable/classes/class_environment.html). *Godot Engine documentation (stable)*. Godot Engine contributors. Retrieved December 25, 2026.
13. ["Exponential Height Fog in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/exponential-height-fog-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 25, 2026.
14. ["scene_forward_mobile.glsl"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/renderer_rd/shaders/forward_mobile/scene_forward_mobile.glsl). *Godot Engine source code* (4.7.1). Retrieved December 26, 2026.
15. Wronski, Bartlomiej (August 11, 2014). ["Volumetric Fog: Unified Compute Shader-Based Solution to Atmospheric Scattering"](https://www.advances.realtimerendering.com/s2014/wronski/bwronski_volumetric_fog_siggraph2014.pdf). *Advances in Real-Time Rendering in Games, SIGGRAPH 2014*. Retrieved December 25, 2026.
16. ["Volumetric Fog in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/volumetric-fog-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 25, 2026.
17. ["Volumetric fog and fog volumes"](https://docs.godotengine.org/en/stable/tutorials/3d/volumetric_fog.html). *Godot Engine documentation (stable)*. Godot Engine contributors. Retrieved December 25, 2026.
18. Bruneton, Eric; Neyret, Fabrice (2008). ["Precomputed Atmospheric Scattering"](https://doi.org/10.1111/j.1467-8659.2008.01245.x). *Computer Graphics Forum*. doi:10.1111/j.1467-8659.2008.01245.x.

*Categories: Atmospheric optics | Computer graphics | Rendering techniques*
