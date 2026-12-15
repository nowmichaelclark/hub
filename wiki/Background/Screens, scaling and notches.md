# Screens, scaling and notches

---

In game development, **screens, scaling and notches** covers the work of making one game look right on screens of many sizes, shapes and pixel densities. A game is usually designed at one base resolution and then scaled to the screen it runs on. The choices are how to stretch the image, what to do when the screen's aspect ratio differs from the base, whether to scale by whole numbers or by fractions, and how to keep buttons and text clear of the parts of a phone's screen that the hardware or the system covers.

Pixel art needs the most care, because scaling it by a fraction such as 2.5 makes some pixels wider than others. Phones add two further problems: screens with very different pixel densities, and screens that are not quite rectangles, with rounded corners and cutouts for cameras and sensors. Platforms describe the usable part of such a screen as a safe area, and they give programs the insets that mark it.

**Contents**

- 1 A base resolution
- 2 Stretch modes
- 3 Aspect ratios
- 4 Integer and fractional scaling
- 5 Pixel density
- 6 Safe areas and cutouts
  - 6.1 Android
  - 6.2 Apple platforms
  - 6.3 Web browsers
- 7 See also
- 8 References

## A base resolution

The Godot engine's documentation on multiple resolutions describes the usual approach: design the game for one base resolution and scale it to other sizes. For desktop games it suggests 1920 × 1080, which Steam's hardware survey shows as the most common primary display. For phones held sideways it suggests 1280 × 720, or 1920 × 1080 for high-end targets, and for phones held upright the same sizes turned on their side. For tablets and foldable phones it suggests considering a 4:3 base such as 1280 × 960. For pixel art it suggests a much smaller base, such as 640 × 360, which scales by whole numbers to 1280 × 720, 1920 × 1080, 2560 × 1440 and 3840 × 2160.[1]

## Stretch modes

Godot offers three ways to scale the base resolution, which show the main choices that any engine faces. With stretching disabled, one unit in the scene is one pixel on the screen, which suits tools and other programs that are not games. In the canvas items mode, the scene is drawn directly at the screen's full resolution, so lines and text stay sharp, though 2D images can show scaling artifacts. In the viewport mode, the scene is first drawn into an image at exactly the base size, and that image is then scaled to fit the window, which gives the blocky look that pixel art wants.[1]

## Aspect ratios

Screens differ in shape as well as size, so the base image rarely fits exactly. Godot's documentation lists the options:[1]

| Option | What happens on a screen of another shape |
|---|---|
| Ignore | The image is stretched to fill the screen, so things look wider or taller than designed. |
| Keep | The whole base image stays visible, and black bars fill the rest. |
| Keep width | The width stays fixed, and the view grows taller on a taller screen. |
| Keep height | The height stays fixed, and the view grows wider on a wider screen. |
| Expand | The view grows in whichever direction the screen is larger. |

The documentation calls keep width often the best choice for scalable menus and heads-up displays, and keep height often the best choice for 2D games that scroll sideways. It recommends expand for the tall displays of phones. In 3D, keeping the height corresponds to the convention called Hor+, in which a wider screen shows more to the sides, and keeping the width to Vert-, which suits games held upright. With expand, the interface should use anchors and containers so that it adapts to the extra space.[1]

## Integer and fractional scaling

When the screen is not an exact multiple of the base size, the scale factor is a fraction, such as 2.5. Godot's documentation states that fractional scaling causes uneven scaling of pixels, which makes pixel art look wrong: at a scale of 2.5, some source pixels must cover two screen pixels and others three. Since Godot 4.2, an integer scale mode instead rounds the factor down to a whole number, which prevents the distortion, and fills the remaining space with black bars. Godot's suggested settings for pixel art combine the viewport stretch mode, the keep or expand aspect option and integer scaling.[1]

## Pixel density

Phones with the same screen size can have very different numbers of pixels, so a button sized in pixels would be large on one phone and tiny on another. Android solves this with the density-independent pixel, or dp, a virtual unit roughly equal to one pixel on a medium-density screen of 160 dots per inch. Android converts dp to real pixels by multiplying by the screen's density divided by 160. Text uses a related unit, sp, which also follows the size of text that the player chose in the system settings.[2]

Android sorts screens into density groups and lets an app supply images for each. The main groups are:[2]

| Group | Approximate density | Scale compared to medium |
|---|---|---|
| ldpi | 120 dpi | 0.75 |
| mdpi | 160 dpi | 1 |
| hdpi | 240 dpi | 1.5 |
| xhdpi | 320 dpi | 2 |
| xxhdpi | 480 dpi | 3 |
| xxxhdpi | 640 dpi | 4 |

A 48 × 48 image at medium density thus becomes 96 × 96 at xhdpi and 192 × 192 at xxxhdpi. As an alternative to many sizes of one image, Android's documentation recommends vector graphics, which scale to any size without artifacts but are best suited to icons and illustrations, not photos.[2]

## Safe areas and cutouts

Many phones extend the screen around the front camera and sensors, leaving a notch, a hole or an island in the image, and they also have rounded corners. A game can draw its background to the edges, but text, buttons and other controls must stay where the player can see and reach them.

### Android

Android calls such an area a display cutout and supports it from Android 9 onward. An app chooses whether its window may extend into cutouts. In the short edges mode, the window extends into cutouts on the short edges of the screen, in both orientations, but never into those on the long edges. A cutout in a corner counts as on the short edge. For apps that target Android 15's software development kit, the system lets full-screen windows always extend into cutouts, to give an edge-to-edge display. To place content, an app reads the safe insets and the bounding box of each cutout from the system, rather than assuming a fixed height for the status bar.[3]

Android's guidance includes two points that matter to games. Interactive elements that need precise touch should stay out of cutout areas, because touch may be less sensitive there. And an app that switches in and out of full-screen immersive mode should choose a fixed cutout mode, because with the default mode its content can jump up and down as the system bars appear and disappear. Developers without such a phone can simulate a cutout in Android's developer options.[3]

### Apple platforms

Apple's Human Interface Guidelines define a safe area as the part of a window that is not covered at its edge by a hardware feature or by another view, such as a toolbar or the status bar. They describe respecting it as essential, so that the system interface and hardware features such as the Dynamic Island do not hide content and controls. The guidelines add that even a game locked to landscape should resize well across devices, and that background artwork shown on a screen of another aspect ratio should be scaled to fill the screen rather than stretched out of shape. On televisions, Apple asks for primary content to be inset 60 points from the top and bottom and 80 points from the sides, so that it stays visible after overscan cropping.[4]

### Web browsers

A game that runs in a browser can read the same information through CSS. Mozilla's documentation describes four values, `safe-area-inset-top`, `-right`, `-bottom` and `-left`, read with the `env()` function. They give the distance from each edge within which content is safe from being cut off by the shape of a non-rectangular display, and they are zero on a plain rectangle. They first appeared in Apple's iOS browser, to keep content clear of notches and rounded corners.[5]

## See also

- [[Aliasing|Background/Aliasing]]
- [[Animating on twos|Background/Animating on twos]]
- [[Color and transparency|Background/Color and transparency]]

## References

1. ["Multiple resolutions"](https://docs.godotengine.org/en/stable/_sources/tutorials/rendering/multiple_resolutions.rst.txt). *Godot Engine documentation*. Retrieved December 13, 2026.
2. ["Support different pixel densities"](https://developer.android.com/training/multiscreen/screendensities). *Android Developers*. Google. October 23, 2026. Retrieved December 13, 2026.
3. ["Support display cutouts"](https://developer.android.com/develop/ui/views/layout/display-cutout). *Android Developers*. Google. December 9, 2026. Retrieved December 13, 2026.
4. ["Layout"](https://developer.apple.com/design/human-interface-guidelines/layout). *Human Interface Guidelines*. Apple. September 9, 2026. Retrieved December 13, 2026.
5. ["env()"](https://developer.mozilla.org/en-US/docs/Web/CSS/env). *MDN Web Docs*. Mozilla. November 10, 2026. Retrieved December 13, 2026.
