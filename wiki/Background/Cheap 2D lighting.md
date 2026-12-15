# Cheap 2D lighting

---

In 2D game development, **cheap 2D lighting** covers ways to light a flat scene, with glowing lamps, dark caves and shadows behind walls, at a cost that weak graphics processors can bear. Engines offer real 2D lights that brighten sprites from a light texture, can use normal maps so that flat sprites seem to have depth, and can cast shadows from occluder polygons. Each of these features has a cost that grows with the screen area that lights cover, with the number of lighting layers and with the softness of shadows.

Cheaper tricks stand in for real lights where they can. Additive sprites, plain images drawn so that they brighten what is behind them, look like glows but cast no shadows. A visibility polygon, the region that a point can see past walls, gives sharp shadows from geometry alone. Engines also let a game draw its light buffers at a lower resolution.

**Contents**

- 1 Ambient darkness and lights
- 2 Normal maps
- 3 Shadows
  - 3.1 Occluders
  - 3.2 Visibility polygons
- 4 Additive sprites
- 5 Costs and savings
- 6 See also
- 7 References

## Ambient darkness and lights

The Godot engine's 2D lighting starts from a base color that darkens the whole scene, its ambient light, set by a node called CanvasModulate. Point lights add light around a spot, in all directions or as a spotlight, using a texture whose shape and size set the light's reach. Directional lights act like the sun or moon, with parallel rays. A light normally adds its color to the pixels beneath it. It can instead subtract, which gives negative lights that are not physically accurate but can be useful for effects, or mix with the pixels beneath it.[1]

Unity's 2D lights, in its Universal Render Pipeline, work through light render textures, screen-sized images that hold the color and shape of the lights. The engine first draws the lights into these textures and then draws the sprites, which read the light from them. Each blend style, a way of combining light with sprite color, has its own light texture. Unity's documentation says that its 2D lights are not physically based.[2]

## Normal maps

A normal map stores, for each pixel of a sprite, the direction that its surface faces, so that light can fall more brightly on one side of a flat image than the other. In Godot, a sprite gets a normal map and a specular map through a CanvasTexture resource that holds the color, normal and specular images together. Once normal mapping is on, the documentation suggests raising each light's height, and perhaps its energy, to keep the lighting as bright as before.[1]

Normal maps can be costly. Unity's documentation calls its 2D normal mapping currently a very expensive operation, because it draws a full-size texture in a depth pass for each batch of layers, and it suggests turning normal maps off on lights that do not need them.[2]

## Shadows

### Occluders

In Godot, a shadow comes from an occluder, a polygon placed on a node or painted into a tilemap that marks what blocks light. Shadows appear only inside the area that a point light covers, and they point away from its center. Godot offers three filters for the edges of shadows. No filter is the fastest and suits pixel art. The PCF5 filter gives softer shadows, and the PCF13 filter the softest, but the documentation says that PCF13 should be used for only a few lights at once because of its high cost. A directional light has a maximum distance, past which it skips occluders.[1]

### Visibility polygons

A visibility polygon is a purely geometric answer to the same question. The visibility region of a point is the set of points that can be seen from it, and in a 2D level made of wall polygons, it is the area that a light at that point would reach. The CGAL library of computational geometry offers three algorithms for it. For a simple polygon without holes, an algorithm by B. Joe and R. B. Simpson takes time in proportion to the number of vertices. For a polygon with holes, such as a room with pillars, a rotational sweep after T. Asano takes time in proportion to n log n, and a triangular expansion method by Bungiu and colleagues answers queries quickly after it first prepares the polygon.[3] Drawing the resulting polygon with a light texture gives sharp shadows with no shadow filter at all.

## Additive sprites

Godot's documentation describes additive sprites as a faster alternative to its 2D lights. A sprite drawn with additive blending brightens what lies behind it, so it can look like a glow. The documentation says that such sprites are much faster to render because they do not pass through a separate rendering pipeline. Their limits are that they cannot cast shadows, because they are not lights, and that they ignore normal and specular maps.[1]

## Costs and savings

Godot's documentation notes that larger lights cost more because they affect more pixels on the screen.[1] Unity draws its light render textures at half the screen's resolution by default, and a game can change that scale. Unity also batches consecutive sorting layers that share exactly the same lights, so that their light textures are drawn once. Fewer blend styles also mean faster rendering.[2]

## See also

- [[Particles on a budget|Background/Particles on a budget]]
- [[Spatial partitioning|Background/Spatial partitioning]]
- [[Tilemaps and autotiling|Background/Tilemaps and autotiling]]

## References

1. ["2D lights and shadows"](https://docs.godotengine.org/en/stable/_sources/tutorials/2d/2d_lights_and_shadows.rst.txt). *Godot Engine documentation*. Retrieved December 15, 2026.
2. ["Introduction to the 2D Lighting system"](https://docs.unity3d.com/Packages/com.unity.render-pipelines.universal@14.0/manual/Lights-2D-intro.html). *Universal Render Pipeline* (14.0). Unity Technologies. Retrieved December 15, 2026.
3. Hemmer, Michael; Huang, Kan; Bungiu, Francisc; Xu, Ning. ["2D Visibility Computation"](https://doc.cgal.org/latest/Visibility_2). *CGAL User and Reference Manual*. Retrieved December 15, 2026.
