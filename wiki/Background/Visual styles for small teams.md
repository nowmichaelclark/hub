# Visual styles for small teams

---

In game development, a **visual style for a small team** is a set of rules that leaves things out on purpose: textures, bounced light, outlines, colors or even resolution. A look with firm rules needs less work for each object, and it can hold together a world that one person or a few people make.

Makers of such games describe the same two problems again and again. What is left out was often doing a job, such as showing depth or telling a character from the ground, and something else must then do it. And a rule that looks charming in a picture can tire the eyes in motion.

**Contents**

- 1 Flat color and haze
- 2 Low polygon counts and pixels
- 3 One color
- 4 Materials that everyone has touched
- 5 Characters that stand out
- 6 Comparison
- 7 See also
- 8 References

## Flat color and haze

*Sable*, by the studio Shedworks, draws its desert in flat colors with lines. Its creative director Gregorios Kythreotis said in a talk in 2022 that flat shading was quick to make and to change, but that it takes away most of the usual signs of depth. The team put them back in layers: light with cast shadows, fog that was set for each region, and outlines that fade with distance. Fog helped most at middle and long range. The fading of the lines also hid the moment when far objects appear. A desert was chosen partly because the team was small, since open sand needs little detail and leaves the work for a few places.[1]

*Season: A Letter to the Future* used light that knows only lit and shadowed surfaces. Forests then became hard to read, because no bounced light reached the shade. The team studied the poster artist Norman Wilkinson to decide how much of a bush or a tree to draw at each distance. Its stylized materials, clouds and fog were not cheap: they were expensive to compute and hard to optimize.[2] A simple look and a fast one are thus different things.

[[Fog and aerial perspective|Background/Fog and aerial perspective]] covers haze itself.

## Low polygon counts and pixels

Several developers told *Game Developer* in 2016 why they use the look of 3D games of the 1990s. Trevor Ley built *Racing Apex* from meshes with colored vertices and no textures, and called the result clean and clear at 60 frames per second. He named detail without textures as the main difficulty. The makers of *morphê* warned about both ends: too much detail makes a scene noisy, and too little makes it look unfinished.[3]

Adam Robinson-Yu made *A Short Hike* with large, visible pixels as the core of the look. He says that the low resolution makes the world feel lush, because players fill in the details. Flat shading without smoothed edges and a soft outline keep objects readable. Some players disliked the pixels, so he added a setting for their size.[4]

The maker of *Easy Delivery Co.* describes the retro look as a way to work within the limits of what one person can do. The game has no sunlight and no shadows. One ambient color changes with the time of day, and the fog has the same color, so that snow melts into the distance. Shapes stay simple, and textures carry the detail, because they are easier to change.[5]

*Shumi Come Home*, also by one developer, joins flat-shaded models with simple hand-drawn textures. Blur in front and behind softens the picture, and the pixel effect can be turned off.[6]

## One color

*Return of the Obra Dinn* by Lucas Pope draws a 3D ship in two colors and makes gray from patterns of dots, which is called dithering. Pope expected the look to take six months, and it took far longer. At full screen the eye no longer blended the dots, and moving about made some testers ill. He tried several methods and then bent the pattern along with the camera. He also spent months on making the rooms easy to read.[7]

Pope sees advantages too. Two colors make shaders and textures simpler, and a player fills in what is missing. On the other hand the restriction worked against his own game, in which players must recognize faces.[8]

## Materials that everyone has touched

*Yoshi's Woolly World* is built from yarn and cloth. Its designer Emi Watanabe said that yarn works because everyone has touched it, so players can imagine how it feels. The look also gives hints: a loose thread that sticks out of the ground invites players to pull it, and a fluffy spot invites them to push it.[9]

*Unravel* tells its story through the material of its hero. Yarny is a figure of one thread that gets visibly thinner as it goes away from the things it loves. For its creator Martin Sahlin, the main rule was a strong and distinct outline, which is why the head is shaped like a crescent.[10]

## Characters that stand out

Valve wrote down the rules for *Team Fortress 2* in 2007. The outline of each character can be recognized with no shading inside it. Shadows shift toward cool colors and do not go to black. A bright rim marks the edge of a figure where other styles draw a dark line. The world has less detail and less repetition than the characters, so that it does not draw the eye. Textures with loose brush strokes hold up better from near than textures made from photos, according to the authors, and they stay steadier from frame to frame than an effect laid over the whole picture.[11]

## Comparison

*What each look leaves out, and what its makers had to add or fix.*

| Look | Left out | Had to be added or fixed |
|---|---|---|
| Flat color with lines[1] | shading, texture | cast shadows, fog for each region, lines that fade |
| Light and shade only[2] | bounced light | shapes in dark places; a high cost of the custom shaders |
| Colored vertices[3] | textures | enough detail to look finished |
| Large pixels[4] | resolution | soft outlines, a setting for the pixel size |
| One ambient color[5] | sun and shadows | fog in the same color, detail in textures |
| Two colors[7] | gray and color | a pattern that moves with the camera, months of work on clear rooms |

## See also

- [[Color palettes for game worlds|Background/Color palettes for game worlds]]
- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
- [[Motion sickness in games|Background/Motion sickness in games]]
- [[Cuteness in character design|Background/Cuteness in character design]]

## References

1. Kerr, Chris (March 25, 2022). ["How Shedworks refined the art of Sable in pursuit of readability"](https://gamedeveloper.com/gdc2022/how-shedworks-refined-the-art-of-sable-in-pursuit-of-readability). *Game Developer*. Retrieved December 26, 2026.
2. Kerr, Chris (March 8, 2023). ["Love like a sunset: The inspiration and ideology behind Season's hazy visuals"](https://gamedeveloper.com/art/love-like-a-sunset-the-inspiration-and-ideology-behind-season-s-hazy-visuals). *Game Developer*. Retrieved December 26, 2026.
3. Couture, Joel (June 1, 2016). ["Why are so many devs employing a retro low-poly mid-1990s aesthetic?"](https://gamedeveloper.com/art/why-are-so-many-devs-employing-a-retro-low-poly-mid-1990s-aesthetic-). *Game Developer*. Retrieved December 26, 2026.
4. Robinson-Yu, Adam (August 5, 2021). ["Crafting a tiny open world: A look behind the scenes at the creation of A Short Hike"](https://blog.playstation.com/2021/08/05/crafting-a-tiny-open-world-a-look-behind-the-scenes-at-the-creation-of-a-short-hike/). *PlayStation.Blog*. Retrieved December 26, 2026.
5. Jagneaux, David (May 7, 2026). ["Inside the Making of Easy Delivery Co."](https://80.lv/articles/inside-the-making-of-easy-delivery-co). *80 Level*. Retrieved December 26, 2026.
6. Lone, Noah (July 28, 2022). ["Deep Dive: Cultivating the soft art of Shumi Come Home"](https://gamedeveloper.com/art/deep-dive-cultivating-the-soft-art-of-shumi-come-home). *Game Developer*. Retrieved December 26, 2026.
7. Wright, Steven T. (January 23, 2019). ["Lucas Pope on the challenge of creating Obra Dinn's 1-bit aesthetic"](https://www.pcgamer.com/lucas-pope-on-the-challenge-of-creating-obra-dinns-1-bit-aesthetic). *PC Gamer*. Retrieved December 26, 2026.
8. ["Lucas Pope and the rise of the 1-bit 'dither-punk' aesthetic"](https://www.gamedeveloper.com/design/lucas-pope-and-the-rise-of-the-1-bit-dither-punk-aesthetic). *Game Developer*. November 30, 2015. Retrieved December 26, 2026.
9. Stewart, Marcus (November 17, 2015). ["Afterwords – Yoshi's Woolly World"](https://www.gameinformer.com/b/features/archive/2015/11/17/afterwords-yoshis-woolly-world.aspx). *Game Informer*. Retrieved December 26, 2026.
10. Kerr, Chris (February 9, 2016). ["How Unravel's memorable protagonist, Yarny, was woven together"](https://gamedeveloper.com/art/how-i-unravel-s-i-memorable-protagonist-yarny-was-woven-together). *Game Developer*. Retrieved December 26, 2026.
11. Mitchell, Jason; Francke, Moby; Eng, Dhabih (2007). ["Illustrative Rendering in Team Fortress 2"](https://www.cs.princeton.edu/courses/archive/fall07/cos597B/papers/mitchell-team-fortress.pdf). *Proceedings of the 5th International Symposium on Non-Photorealistic Animation and Rendering*.
