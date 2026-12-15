# Text and fonts in games

---

In game development, **text and fonts** covers how a game turns strings of characters into images on the screen. A game usually draws each glyph, the shape of one character in a font, from a texture: either a cache of glyphs drawn at a fixed size, or a signed distance field that stays sharp at any size. Before drawing, a text shaping engine chooses and positions the glyphs, which many writing systems need because letters change form or combine. A line breaker then decides where lines may wrap, which in Thai and some other scripts requires knowledge of the language, since words are not separated by spaces.

These steps carry costs on weak hardware. Drawing new glyphs takes processor time and can cause brief stutters the first time they appear, distance field fonts cost more per pixel, and shaping and line breaking need large libraries and data. The Godot engine uses the HarfBuzz shaping engine and the ICU library in its default text system.

**Contents**

- 1 Glyph caches
- 2 Signed distance field fonts
  - 2.1 Multi-channel fields
- 3 Text shaping
- 4 Line breaking without spaces
- 5 In Godot
- 6 See also
- 7 References

## Glyph caches

A font file stores each glyph as a vector outline. To draw text quickly, an engine rasterizes the glyphs it needs into images and keeps them for reuse. Godot's documentation describes this cache for its dynamic fonts, which are kept per font and per size. It says the cache reduces stuttering, but that a stutter can still happen the first time a glyph is shown, so glyphs can be drawn ahead of time when the game is imported, for example all the characters used in its translations. Glyphs that are not prepared are rasterized when they are first needed, on the central processor, so a faster graphics processor does not help.[1]

## Signed distance field fonts

A signed distance field stores, for each texel, the distance to the nearest edge of the shape, positive on one side and negative on the other. Chris Green of Valve described the method for games in 2007. A distance field computed from a large, sharp image is stored in a much smaller texture: a 4,096 × 4,096 source can yield a field as small as 64 × 64. When the texture is magnified, the graphics processor interpolates the distances, and a threshold at the midpoint recovers a sharp edge. Green states that with simple alpha testing the method works on even the lowest-end 3D hardware with no loss of speed.[2]

The distances also make effects cheap. A shader can soften the edge for antialiasing by blending across a narrow range of distances, and it can draw outlines, glows and drop shadows by coloring bands of distance or sampling the field at an offset. The weakness is corners: a single distance value rounds off sharp corners as the field's resolution falls. Green notes that storing two distances in separate channels can keep corners sharp. Valve used the technique in Team Fortress 2.[2]

### Multi-channel fields

Chlumsky's msdfgen tool generates multi-channel signed distance fields, a development of this idea from his master's thesis. Each edge of the shape is assigned to color channels, and the field stores a distance in each of the red, green and blue channels. The shader samples all three and takes their median, which it then uses like a single distance. The project describes the result as reproducing sharp corners almost perfectly. Its documentation adds that the channels must be read as linear values, not as sRGB color.[3]

## Text shaping

Text shaping turns a string of character codes into a list of glyphs from a font and their positions. The HarfBuzz project's documentation explains that the result depends on the string, the font, the script and the language. In many scripts, shaping applies rules for joining, reordering and positioning. In Arabic, a letter takes a different form depending on its place in the word. In Tamil, a consonant and a vowel sign can be replaced by one combined glyph. Even in Latin text, a font may join letters such as f and i into a single ligature. The position of an accent can depend on the height and width of the letter beneath it.[4]

HarfBuzz is a shaping engine with a C programming interface that takes Unicode text and a font and returns the selected glyphs and their positions, applying the font's layout rules and features. It reads TrueType and OpenType fonts, supports color and variable fonts, runs on Linux, Android, Windows, macOS and iOS, and is designed to run on top of the FreeType font renderer.[4]

## Line breaking without spaces

Unicode's line breaking algorithm, Unicode Standard Annex 14, sorts characters into classes that decide where a line may wrap. Thai, Lao and Khmer belong to a class of their own, called complex context dependent. The annex explains that such scripts allow line breaks only at word boundaries but do not mark those boundaries in any way, so finding them requires morphological analysis, which lies outside the scope of the Unicode Standard. It gives dictionaries of Thai words as an example of the techniques that implementations use.[5]

## In Godot

Godot's default text system, TextServerAdvanced, uses HarfBuzz, ICU and SIL Graphite to support text that runs in both directions, complex layouts and contextual OpenType features.[6] Its fonts can render as multi-channel signed distance fields instead of cached glyphs. Godot's documentation recommends that mode for large text or text that changes size often, since it needs no new rasterizing at each size. It warns that the mode has a higher baseline cost, which can matter on low-end phones, that small text looks less clear because it has no hinting, and that fonts with self-intersecting outlines do not render correctly. For outlines, the distance range set when the field is made should be at least twice the width of the outline. When a font lacks a glyph, Godot tries fallback fonts in order, and it uses the system's fonts as a last fallback, which can provide Chinese, Japanese and Korean characters and emoji without bundling a font.[1]

## See also

- [[Shader compilation stutter|Background/Shader compilation stutter]]
- [[Color and transparency|Background/Color and transparency]]
- [[Screens, scaling and notches|Background/Screens, scaling and notches]]

## References

1. ["Using Fonts"](https://docs.godotengine.org/en/stable/_sources/tutorials/ui/gui_using_fonts.rst.txt). *Godot Engine documentation*. Retrieved December 15, 2026.
2. Green, Chris (2007). ["Improved Alpha-Tested Magnification for Vector Textures and Special Effects"](https://cdn.akamai.steamstatic.com/apps/valve/2007/SIGGRAPH2007_AlphaTestedMagnification.pdf) (PDF). Valve. Retrieved December 15, 2026.
3. Chlumsky. ["msdfgen"](https://github.com/Chlumsky/msdfgen). GitHub. Retrieved December 15, 2026.
4. "What is HarfBuzz?", "What does HarfBuzz do?" and "Why do I need a shaping engine?". *HarfBuzz Manual*. [Online](https://harfbuzz.github.io/what-is-harfbuzz.html). Retrieved December 15, 2026.
5. ["Unicode Line Breaking Algorithm"](https://www.unicode.org/reports/tr14/tr14-52.html). *Unicode Standard Annex #14* (revision 52, draft for Unicode 16.0.0). Unicode Consortium. July 16, 2024. Retrieved December 15, 2026.
6. ["TextServerAdvanced"](https://docs.godotengine.org/en/stable/_sources/classes/class_textserveradvanced.rst.txt). *Godot Engine documentation*. Retrieved December 15, 2026.
