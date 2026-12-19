# 8-bit and 16-bit tricks

---

**8-bit and 16-bit tricks** are the ways that games for the NES, the Game Boy and the Super NES did more than their hardware seemed to allow. They built large characters from many small sprites and accepted flicker when too many sprites shared a line, drew different objects from the same graphics in different colors, built levels from blocks of tiles, and changed the screen partway through drawing it, which the Super NES could do line by line with its HDMA hardware.

**Contents**

- 1 Sprites and the per-line limit
- 2 Palette swaps and reused parts
- 3 Tiles and level data
- 4 Scrolling and mid-screen changes
- 5 Mode 7 on the Super NES
- 6 Line effects on the Super NES
- 7 See also
- 8 References

## Sprites and the per-line limit

The NES can show up to 64 sprites, each 8 by 8 pixels with one pattern or 8 by 16 with two, but only eight of them on any one horizontal line.[1] When more than eight overlap on a line, sprites drop out or flicker.[1] Each sprite takes four bytes of Object Attribute Memory (OAM), and copying all 256 bytes of OAM in one transfer during the pause between frames is faster than writing them one at a time.[1] A large character is built from several sprites; the book's example player ship is four 8 by 8 sprites in a square.[1] Sprites add 12 colors to the screen, for 25 colors in all.[1]

The Game Boy can show 40 objects, each 8 by 8 or 8 by 16 pixels, but only ten on one scanline.[2] Its hardware picks the first ten objects in OAM whose height covers that line, and it checks only their vertical position, so an object hidden off the side of the screen still uses one of the ten places and can stop a later object from being drawn.[2]

## Palette swaps and reused parts

In an Iwata Asks interview for the 25th anniversary of *Super Mario Bros.*, Miyamoto said that the team used the color palette to make the greenery and the clouds out of the same parts.[3] The clouds and the bushes in the game are the same graphic in different colors.[4] The castle at the start of a level is the top of the castle at the goal.[3]

Miyamoto said that the team had to find clever ways to fit a bigger game than any other into the small Famicom cartridge, and Nakago said that they worked hard on using a little data to show a lot.[3] Iwata recalled that programmers took pride in doing the same work with less memory.[3]

## Tiles and level data

An NES cartridge could hold from 8 KB to 1 MB of game data, but the console had only 2 KB of RAM.[5] In *Super Mario Bros.*, artists joined squares of 16 by 16 pixels, called tiles, to make levels, and a level could be stored as a large grid of numbers that each point to a tile in the sprite sheet.[5] Colt McAnlis notes that adding run-length encoding or simple LZ77 compression to such a grid gives a compact level format.[5] On *Super Mario Bros.*, Tezuka said, a drawn map could be tried in the game only once a day, and Iwata added that a careless level would waste a whole day.[3]

## Scrolling and mid-screen changes

The Game Boy's background is a tile map of 256 by 256 pixels, and the screen shows a 160 by 144 area of it.[6] Two registers, SCX and SCY, set where that area starts, and values past 255 wrap around to the other side of the map.[2][6] A second layer, the window, shows part of a tile map in a rectangle on top of the background.[6]

The hardware reads the scroll registers again each time it fetches a tile, except for the lowest three bits of SCX, which it reads only at the start of a line.[2] A change to SCX while the screen is being drawn, and not in the pause between frames, splits the screen in two.[6]

## Mode 7 on the Super NES

Mode 7 is a Super NES display mode that can move, scale, reflect and rotate one background layer.[7][8] *F-Zero* and *Super Mario Kart* used it to turn a flat image of a track into a scrolling surface that looks three-dimensional, with the vehicles drawn as sprites on top.[7] It cannot create height, which is why coins in *Super Mario Kart* are flat.[8] Other games that used Mode 7 include *Final Fantasy VI*, *Secret of Mana* and *Super Castlevania IV*.[7]

## Line effects on the Super NES

The Super NES can change parts of its picture from one line of the screen to the next without work from its main processor. A patent of Nintendo and Ricoh, filed on August 26, 1991 and granted on March 1, 1994, describes H-DMA, also written HDMA: a direct memory access transfer that runs in each horizontal blanking period, the short pause after the console draws one line.[9] Before a transfer, the hardware reads a table that gives the number of bytes and the addresses to copy from and to, and at the start of each blank it sends the next values to the video processor, so that settings such as the scroll position can change line by line.[9] The patent describes up to eight of these channels.[9] Hackaday's Bryan Cockfield writes that HDMA lets the console make effects such as shifting color gradients and masks on its picture.[10]

Mode 7 pictures also depend on this kind of transfer. The bsnes-hd emulator mod performs Mode 7 transformations, HDMA included, at up to four times the normal resolution.[11] Its documentation calls the 3D look of these games a pseudo-perspective, and says that the mod corrects it by interpolating between screen lines, which avoids limits of the Super NES's integer arithmetic.[12] The mod can also blend neighboring lines to smooth color gradients, such as the fade to dark at the far top of a perspective view.[12]

## See also

- [[The demoscene and size-coding|Background/The demoscene and size-coding]]
- [[Compression for small games|Background/Compression for small games]]
- [[A 2D renderer from scratch|Background/A 2D renderer from scratch]]
- [[Classic engine source code|Background/Classic engine source code]]

## References

1. Cruise, Tony (2024). "Move and shoot". [*Classic Game Programming on the NES*](https://www.manning.com/preview/classic-game-programming-on-the-nes/chapter-7). Manning Publications. Chapter 7. Retrieved December 19, 2026.
2. ["OAM"](https://gbdev.io/pandocs/OAM.html) and ["Scrolling"](https://gbdev.io/pandocs/Scrolling.html). *Pan Docs*. gbdev. Retrieved December 19, 2026.
3. ["Designing Levels Together"](https://www.nintendo.com/en-gb/Iwata-Asks/Super-Mario-Bros-25th-Anniversary/Vol-5-Original-Super-Mario-Developers/4-Designing-Levels-Together/4-Designing-Levels-Together-212908.html). *Iwata Asks: Super Mario Bros. 25th Anniversary*. Nintendo. Retrieved December 19, 2026.
4. Plunkett, Luke (June 4, 2010). ["Mario's Great And Terrible Secret"](https://kotaku.com/marios-great-and-terrible-secret-5555129). *Kotaku*. Retrieved December 19, 2026.
5. McAnlis, Colt (December 12, 2015). ["Where do all the bytes come from?"](https://www.freecodecamp.org/news/where-do-all-the-bytes-come-from-f51586690fd0/). *freeCodeCamp*. Retrieved December 19, 2026.
6. Dagois, Maximilien (2025). "High-Level Features". [*Game Boy Coding Adventure*](https://nostarch.com/download/GameBoyCodingAdventure_Chapter7.pdf). No Starch Press. Chapter 7. Retrieved December 19, 2026.
7. Trock, Daniel (September 23, 2023). ["The Magic Of Mode 7: The Super Nintendo's Secret Weapon"](https://www.slashgear.com/1397208/super-nintendo-mode-7-explained/). *SlashGear*. Retrieved December 19, 2026.
8. Hagues, Alana (March 15, 2022). ["Random: Discover How Mode 7 Works On Super NES, In Just 10 Minutes"](https://www.nintendolife.com/news/2022/03/random-discover-how-mode-7-works-on-super-nes-in-just-10-minutes). *Nintendo Life*. Retrieved December 19, 2026.
9. Otake, Masahiro et al. (March 1, 1994). ["Direct memory access apparatus in image processing system and external storage device used therein"](https://patents.google.com/patent/US5291189). US Patent 5,291,189. Nintendo Co., Ltd. and Ricoh Co., Ltd., via Google Patents. Retrieved December 19, 2026.
10. Cockfield, Bryan (November 14, 2018). ["Memory Mapping Methods In The Super Nintendo"](https://hackaday.com/2018/11/14/memory-mapping-methods-in-the-super-nintendo). *Hackaday*. Retrieved December 19, 2026.
11. Fenlon, Wes (April 15, 2019). ["This SNES emulator mod makes Mode 7 graphics 'HD' with amazing results"](https://www.pcgamer.com/this-snes-emulator-mod-makes-mode-7-graphics-hd-with-amazing-results/). *PC Gamer*. Retrieved December 19, 2026.
12. DerKoun. ["bsnes-hd"](https://github.com/DerKoun/bsnes-hd). *GitHub*. Retrieved December 19, 2026.
