# Light shafts and volumetric light

---

**Light shafts**, also called crepuscular rays or god rays, are beams of light that show as bright bands in the air, with darker bands of shadow between them. In nature they form where clouds, mountain peaks or other objects block part of the sunlight. They can be seen only when the air holds particles, such as dust, smoke, water droplets or haze, that scatter some of the light toward the viewer. The same scattering, named after John Tyndall, makes a beam visible in a cloudy liquid but not in a clear one. The rays are nearly parallel, but perspective makes them seem to fan out from the sun, and they can seem to meet again in the part of the sky opposite the sun, where they are called anticrepuscular rays.

Video games draw light shafts in several ways, which differ widely in cost. Artists can place cone or billboard meshes with soft, glowing materials. A post-process can smear the bright parts of the image outward from the light's position on the screen, and a renderer can step along each view ray and test the shadow map at every step. A method shown at SIGGRAPH in 2014 for Assassin's Creed IV: Black Flag instead computes fog and its lighting in a coarse 3D grid that follows the camera's view. Unreal Engine and Godot 4 use grids of the same kind. On weak graphics processors, these effects are kept cheap with lower resolution, fewer samples and the reuse of earlier frames.

| **Light shafts** | |
|---|---|
| Also called | Crepuscular rays; god rays; sunbeams |
| Cause | Scattering of light by particles in the air |
| Scatterers | Dust; smoke; aerosols; water droplets; air molecules |
| Apparent shape | Fan out from the sun because of perspective; nearly parallel in fact |
| Opposite the sun | Anticrepuscular rays, meeting at the antisolar point |
| Game methods | Shaft meshes; screen-space scattering; ray marching; frustum-aligned volumetric fog |

**Contents**

- 1 Terms
- 2 Why a beam is visible
- 3 Crepuscular rays
- 4 Anticrepuscular rays
- 5 Shaft meshes and billboards
- 6 Screen-space light scattering
- 7 Ray marching through shadow maps
- 8 Frustum-aligned volumetric fog
- 9 Volumetric fog in Godot 4
- 10 Cost on weak graphics processors
- 11 See also
- 12 References

## Terms

Atmospheric scientists call shafts of sunlight that seem to stream through gaps in clouds crepuscular rays. The name comes from the hours when they are most often seen, around sunrise and sunset.[1] The word crepuscular means relating to twilight.[2] In computer graphics, Kenny Mitchell of Electronic Arts listed crepuscular rays, sunbeams, god rays and light shafts among the names of the same effect.[3]

In computer graphics, a medium such as dust, fog or smoke, through which light travels and scatters, is called a participating medium.[4] Bartlomiej Wronski of Ubisoft Montreal presented sky color, fog, clouds, god rays, light shafts, volumetric shadows and even smoke as effects that a single method can handle.[5]

## Why a beam is visible

In 1869, John Tyndall found that a beam of light passing through a colloidal suspension, a liquid with many fine particles spread through it, is visible, while the same beam cannot be seen through a solution or a pure substance.[6] The difference comes from the many small particles, which scatter the light. This is the Tyndall effect. It shows even in suspensions as weak as 0.1 parts per million, and it is often used to find out whether a colloid is present.[6] Very small particles make the scattered light look blue or violet, and larger ones make it look red.[6]

The same rule holds in the open air. Clouds and mountain peaks cast shadows when they block sunlight or moonlight, but blocking alone does not make a ray.[1] The light must also be scattered by particles in the air, such as dust, aerosols, water droplets or air molecules, so that the lit columns stand out against the shadowed ones.[1] For this reason the rays are visible only when the air holds enough haze or dust.[2]

## Crepuscular rays

Crepuscular rays form when mountain peaks or clouds partly block the sun, most often at sunrise or sunset.[2] The UK Met Office describes them as near-parallel beams that are scattered across the sky and seem to radiate from the position of the sun, and it names dust, smoke and other dry particles in hazy air as the scatterers.[7] The beams can stream through gaps in clouds or between other objects.[7]

The rays seem to spread out from the sun, but they are in fact parallel.[1] The effect is perspective, the same one that makes parallel railroad tracks seem to meet in the distance.[2] An astronaut photograph taken from the International Space Station on October 18, 2011, looked down on rays over the Indian subcontinent from above and showed their parallel structure.[1]

The rays often look red or yellow.[2] At sunrise and sunset, sunlight crosses up to about 40 times as much air as at midday, and particles scatter the short blue and green wavelengths more strongly than the long yellow and red ones, so mostly the longer wavelengths remain.[7]

## Anticrepuscular rays

Anticrepuscular rays are the opposite case. Dust and haze can scatter sunlight so that the rays, after crossing the sky from the sun, seem to converge on the antisolar point, the place on the horizon opposite the setting sun.[2] Their convergence is also an effect of perspective.[2] A photograph taken from an airplane in mid-April and shown by NASA's Astronomy Picture of the Day on June 24, 2019, showed such beams meeting at a point about 180 degrees around the sky from the sun.[8]

## Shaft meshes and billboards

A simple way to draw a light shaft in a game is to model it as a mesh with a glowing, partly transparent material. A tutorial in Epic Games' documentation for the Unreal Development Kit builds a beam from a cylinder with a tapered edge, and it gives a cylinder with 16 sides and four vertical slices as a good example.[9] Its material is unlit and translucent, and a falloff texture, turned toward the camera, makes the beam fade to nothing at its edges.[9] The beam also fades where it comes close to the camera and, as an option, where it meets the walls and floor, to hide the hard lines where the mesh cuts through them.[9] The whole material takes about 21 shader instructions, or about 39 with its optional features.[9] The tutorial notes that the depth fade does not shadow the beam volumetrically.[9]

Godot's documentation describes a similar trick for fog with flat quads. Each quad uses an unshaded material that always faces the camera, with proximity fade and distance fade so that its edges vanish softly.[10] The documentation says that this approach works in every Godot renderer, including Mobile and Compatibility, does not need temporal reprojection to look smooth, suits fast-moving effects such as lasers, and usually costs less than volumetric fog.[10] Its drawbacks are a less realistic falloff, especially when the camera enters the fog, possible errors in the order in which overlapping transparent sprites are drawn, and no certain gain in speed when many sprites lie close to the camera.[10] Such meshes are transparent layers. Blending is covered in [[Color and transparency|Background/Color and transparency]], and the overdraw of many overlapping transparent images in [[Particles on a budget|Background/Particles on a budget]]. Wronski described hand-placed billboards and particles as tedious to make, not robust and not dynamic.[5]

## Screen-space light scattering

Mitchell's chapter "Volumetric Light Scattering as a Post-Process", in the book GPU Gems 3, draws light shafts from the finished image alone.[3] For each pixel, a shader takes a series of samples along the line from that pixel toward the position of the light on the screen and adds them up, so that bright areas are smeared outward from the light in a radial blur.[3] The method starts from an analytic model of daylight scattering by Hoffman and Preetham (2003) and adds an estimate of how much of the light is blocked.[3] It needs no preprocessing or other scene setup.[3]

To find what blocks the light, a first pass draws the occluding objects in plain black, without textures, into the source image.[3] The blur runs on that image, the scene is then drawn normally, and the shafts are added on top with additive blending.[3] Four settings shape the result: exposure sets the overall brightness, weight scales each sample, decay (between zero and one) makes samples farther from the light count less, and density sets the spacing of the samples.[3] The source image can be drawn at reduced size to save memory bandwidth, and simple bilinear filtering was enough in Mitchell's demo.[3]

The method has known faults. With a light that is close by, shafts from the background can appear in front of objects in the foreground. Shafts flicker as occluders move across the edge of the screen, where there are no samples. When the camera faces at right angles to the light, the light's position on the screen moves toward infinity, so the effect must be clamped or faded.[3] Wronski noted that screen-space radial blur of this kind, as used in Unreal Engine 3 and CryEngine, disappears when the light source leaves the screen.[5]

## Ray marching through shadow maps

Ray marching treats the air between the camera and each visible surface as a series of small steps, and at each step adds the light that is scattered toward the camera and reduces what lies behind by the light lost on the way.[5] Balázs Tóth and Tamás Umenhoffer presented a GPU method in 2009 that computes the light shafts made by single scattering in participating media. It takes its shadowing from shadow maps and keeps the frame rate high with interleaved sampling.[4]

Wronski listed the weak points of ray marching for each pixel. It usually covers only a short range, and its loops use modern graphics processors poorly. It seldom supports varying density or many lights, it aliases at low resolution, and it handles forward-shaded objects badly.[5] Speaker notes for a talk that Nathan Hoobler of NVIDIA gave at GDC 2016 add that ray marching needs many steps to catch fine shadow detail.[11] The method in those notes turns the problem around: it builds a mesh of the lit volume from the shadow map, adds scattering where the mesh's front faces are drawn and subtracts it where its back faces are drawn, so that the cost follows the screen area of the volume and not the number of volumes.[11] Its high-quality setting renders at half resolution, and its medium setting at quarter resolution with four-times multisample anti-aliasing and an edge-aware (bilateral) upsampling.[11]

## Frustum-aligned volumetric fog

Wronski's 2014 talk at the SIGGRAPH course Advances in Real-Time Rendering in 3D Graphics and Games described the volumetric fog of Assassin's Creed IV: Black Flag.[5] The fog lives in a 3D texture aligned with the camera's view frustum: its width and height follow the screen, and its depth slices are spread exponentially, with more of them near the camera.[5] The texture measured 160 by 90 by 64 or 160 by 90 by 128 cells, depending on the platform, and covered about 50 to 128 meters (164 to 420 ft).[5] Compute shaders fill it, so the cost of almost all its passes is fixed and does not depend on the screen resolution.[5] Clay John of the Godot project calls such cells froxels, for "frustum-aligned voxels", and describes them as small near the camera and larger with distance.[12]

The method runs in passes. A first pass prepares a filtered, lower-resolution copy of the shadow maps. A second pass computes the density of each cell, from one octave of animated Perlin noise that thins with height, and its light from the sun or moon, ambient light and chosen point lights. A third pass steps through the slices from the camera. It adds scattered light and applies extinction by the Beer-Lambert law, under which light decays exponentially with the amount of medium it crosses.[5] Surfaces and transparent objects then read the result with a single texture lookup.[5] The whole effect took about 1.1 milliseconds, and about 1.6 milliseconds at double resolution.[5] The game had no physically based phase function, the function that describes how much light is scattered in each direction. The color gradient of its lighting toward the sun was chosen by artists, and Wronski proposed the Henyey-Greenstein function for later work.[5] He also listed temporal reprojection, reuse of the previous frame's result, as future work, and reported that a single jittered sample per frame with reprojection removed almost all edge artifacts in his tests.[5]

At the same course in 2015, Sébastien Hillaire of Frostbite proposed to unify particles, large-scale fog and their lighting under physically based parameters.[13] His talk described a cascaded volume that stores extinction, a way to voxelize particles into it, and a volumetric shadow map that lets any light cast shadows through every volumetric element.[13] Epic Games' documentation describes the volumetric fog of Unreal Engine as computed in low-resolution volume textures aligned with the camera frustum. It supports any number of lights and uses a heavy temporal reprojection filter with a different jitter inside each cell every frame.[14] The documentation warns that the filter leaves trails behind fast-changing lights such as flashlights and muzzle flashes.[14]

## Volumetric fog in Godot 4

Godot 4.0 added volumetric fog that stores density in a 3D buffer, so that fog responds to lights and shadows in real time.[12] Its default froxel grid is 64 by 64 by 64 cells.[12] The feature works only in the Forward+ renderer, not in the Mobile or Compatibility renderers.[10] It computes fog over a finite range in front of the camera, with exponential density and single scattering, so distant areas need the engine's traditional, non-volumetric fog as well.[10] The Environment resource sets the density, the albedo (the color of the fog where it meets light), emission, anisotropy (the direction of scattered light), the length of the range, and how the depth slices are spread.[10] All light types affect the fog, each light has a Volumetric Fog Energy setting, and lights with shadows enabled cast them into the fog.[10]

FogVolume nodes add fog in limited regions, with the shapes ellipsoid, cone, cylinder, box and world.[10] A FogMaterial sets their density, which can be negative to remove fog, as well as color, emission, height falloff, soft edges and an optional 3D density texture, for which the documentation advises a size of 64 by 64 by 64 or smaller.[10] Godot's developer Clay John wrote in 2022 that the shaped volumes are cheaper than the world shape because they limit where fog is computed, and that drawing volumes into the froxel buffer separates them from the lighting, so that the engine can support very many lights whatever the number of volumes.[12]

The documentation also describes a way to use the fog mainly as volumetric lighting. The global density is set to 0.0001, the lowest permitted value above zero, and each light's Volumetric Fog Energy is raised far above its default. The documentation for Godot 4.7 names 200 to 5,000 as usual values,[10] while the class reference of 4.7.1 names 10,000 to 100,000.[15] Unlit parts of the scene are then no longer darkened by fog, while lights still brighten it, though the documentation notes that this is not physically accurate.[10] Thin fog volumes can flicker, and the documentation suggests more depth slices, a shorter range, or a thicker volume with lower density.[10]

## Cost on weak graphics processors

Engines expose settings that trade the quality of these effects for speed, which matter on weak hardware such as [[integrated laptop GPUs|Background/Integrated laptop GPUs]]. In Godot, a smaller Volume Size, the setting for the width and height of the froxel grid, improves performance, and fewer depth slices are faster but can cause artifacts when the camera moves.[10] A filter option blurs the fog to hide hard edges and aliasing at the cost of fine detail, and setting a light's Volumetric Fog Energy to zero removes it from the fog and saves a little time.[10] Epic Games states that the GPU cost of Unreal's volumetric fog depends mainly on the resolution of the volume texture.[14] It gives about 1 millisecond on PlayStation 4 at High settings and about 3 milliseconds on an NVIDIA GeForce GTX 970 at Epic settings, which use eight times as many cells, and says that point and spot lights that cast volumetric shadows cost about three times as much as unshadowed ones.[14] The engine turns volumetric fog off at its Low and Medium shadow settings.[14]

Temporal reprojection lets a renderer use few samples per frame and blend them with earlier frames. Godot's documentation says it costs very little but causes ghosting, a trail behind moving fog volumes and lights, and that a higher blend amount gives smoother fog with more ghosting.[10] Screen-space and ray-marched shafts can be drawn at reduced resolution, as in Mitchell's downsampled source image and NVIDIA's half- and quarter-resolution modes.[3][11] Clay John wrote in 2022 that Godot chose compute shaders over geometry shaders for its fog because geometry shaders are poorly supported on a lot of hardware, and that the feature is efficient at default settings even on integrated GPUs.[12] Where volumetric fog is not available or too costly, the quad trick in Godot's documentation works with every renderer.[10]

## See also

- [[Fog and aerial perspective|Background/Fog and aerial perspective]]
- [[Caves in nature|Background/Caves in nature]]
- [[Depth testing and overdraw|Background/Depth testing and overdraw]]
- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]

## References

1. Stefanov, William L. (October 31, 2011). ["Crepuscular Rays, India"](https://science.nasa.gov/earth/earth-observatory/crepuscular-rays-india-76261/). *NASA Earth Observatory*. NASA. Retrieved December 25, 2026.
2. ["Crepuscular Rays: sun rays converging on the horizon"](http://ww2010.atmos.uiuc.edu/(Gl)/guides/mtr/opt/air/crp.rxml). *WW2010*. Department of Atmospheric Sciences, University of Illinois at Urbana-Champaign. Retrieved December 25, 2026.
3. Mitchell, Kenny. ["Chapter 13. Volumetric Light Scattering as a Post-Process"](https://developer.nvidia.com/gpugems/gpugems3/part-ii-light-and-shadows/chapter-13-volumetric-light-scattering-post-process). In *GPU Gems 3*. NVIDIA Developer. Retrieved December 25, 2026.
4. Tóth, Balázs; Umenhoffer, Tamás (2009). ["Real-time Volumetric Lighting in Participating Media"](https://doi.org/10.2312/egs.20091048). *Eurographics 2009 – Short Papers*. doi:10.2312/egs.20091048.
5. Wronski, Bartlomiej (2014). ["Volumetric Fog: Unified Compute Shader-Based Solution to Atmospheric Scattering"](https://www.advances.realtimerendering.com/s2014/wronski/bwronski_volumetric_fog_siggraph2014.pdf). *Advances in Real-Time Rendering in 3D Graphics and Games, SIGGRAPH 2014*. Retrieved December 25, 2026.
6. ["Molecular Expressions: Science, Optics and You – Timeline – John Tyndall"](https://micro.magnet.fsu.edu/optics/timeline/people/tyndall.html). *Molecular Expressions*. Florida State University. Retrieved December 25, 2026.
7. ["Crepuscular rays"](https://www.metoffice.gov.uk/learning/optics/crepuscular-rays). *Met Office*. Retrieved December 25, 2026.
8. Nemiroff, Robert; Bonnell, Jerry (June 24, 2019). ["Anticrepuscular Rays Converge Opposite the Sun"](https://science.nasa.gov/image-article/apod-2019-june-24-anticrepuscular-rays-converge-opposite-the-sun/). *Astronomy Picture of the Day*. NASA. Retrieved December 25, 2026.
9. ["Volumetric Lightbeam Tutorial"](https://docs.unrealengine.com/udk/Three/VolumetricLightbeamTutorial.html). *Unreal Development Kit documentation*. Epic Games. Retrieved December 25, 2026.
10. ["Volumetric fog and fog volumes"](https://docs.godotengine.org/en/stable/tutorials/3d/volumetric_fog.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 26, 2026.
11. Hoobler, Nathan (2016). ["Fast, Flexible, Physically-Based Volumetric Light Scattering" (speaker notes)](https://developer.download.nvidia.com/gameworks/events/GDC2016/Fast%20Flexible%20Physically-Based%20Volumetric%20Light%20Scattering%20-%20Notes.pdf). *Game Developers Conference 2016*. NVIDIA. Retrieved December 25, 2026.
12. John, Clay (July 6, 2022). ["Fog Volumes arrive in Godot 4.0"](https://godotengine.org/article/fog-volumes-arrive-in-godot-4). *Godot Engine*. Retrieved December 25, 2026.
13. Hillaire, Sébastien (2015). ["Towards Unified and Physically-Based Volumetric Lighting in Frostbite"](https://advances.realtimerendering.com/s2015/index.html). *Advances in Real-Time Rendering in Games, SIGGRAPH 2015*. Retrieved December 25, 2026.
14. ["Volumetric Fog in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/volumetric-fog-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 25, 2026.
15. ["Environment.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/Environment.xml). *Godot Engine class reference* (4.7.1). Retrieved December 26, 2026.

*Categories: Computer graphics | Atmospheric optics | Rendering techniques*
