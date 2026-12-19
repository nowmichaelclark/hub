# Classic engine source code

---

**Classic engine source code** is the published code of 1990s game engines such as *Doom*, *Quake* and the Build engine, which developers read to see how fast games ran on slow computers. id Software released the *Doom* and *Quake* code under the GNU GPL, and Ken Silverman released the Build engine under his own license, which forbids commercial use without a separate deal. Fabien Sanglard's Game Engine Black Book series explains two of these engines together with the hardware that they ran on.

**Contents**

- 1 Doom
- 2 Quake
- 3 The Build engine
- 4 The Game Engine Black Books
- 5 Lessons from the code
- 6 See also
- 7 References

## Doom

John Carmack released the *Doom* source code for non-profit use in a note dated December 23, 1997.[1] The repository now carries the GNU GPL version 2, with copyright held by ZeniMax Media, and the game's data files are still needed to play.[1] The release had no DOS code, because the DOS version used a sound library under someone else's copyright, so the code that was released built and ran only on Linux.[1] Carmack wrote that the code was portable and should be easy to bring up on other systems.[1]

## Quake

*Quake* came out for DOS PCs on June 22, 1996.[2][3] Its source code followed on December 21, 1999, when id Software put out the code under the GPL.[4] The release holds the complete source code of *WinQuake*, *GLQuake*, *QuakeWorld* and *GLQuakeWorld*.[5] Under its terms, people may change and even sell the code, but anyone who gives out a new program built from it must make all of its source free to everyone.[5] The game's data files stay under their original copyright, so they may not be passed on with the code.[5]

## The Build engine

The Build engine, which Ken Silverman wrote, draws a "2.5 dimensional" view into a frame buffer in software.[6] Silverman's license, dated June 20, 2000, lets people change the code and share what they make from it over the Internet, but only free of charge.[7] Commercial use needs a separate deal with him, and every copy must keep the notice "Build Engine & Tools" Copyright (c) 1993-1997 Ken Silverman, the license file, and a note on any file that was changed.[7] One port of the engine runs on Linux and Windows and still compiles for DOS; its makers say that it has no link to Silverman.[6]

## The Game Engine Black Books

Fabien Sanglard's *Game Engine Black Book: Wolfenstein 3D* explains how that game ran fast on an IBM PC with an Intel 386 processor and a VGA card, which were made for still pictures.[8] It covers ray casting, compiled scalers, the VGA's Mode Y and fixed-point arithmetic, and has forewords by John Carmack, John Romero and Tom Hall.[8] It is published by its author.[8]

*Game Engine Black Book: Doom* came out in December 2018, 25 years after *Doom*, with 427 pages in full color and forewords by John Carmack and Dave Taylor.[9] It covers the PC hardware of 1993 (the Intel 80486, the VESA Local Bus, DOS extenders and the Watcom compiler), NeXT hardware, above all the NeXTstation TurboColor, the engine itself, and the ports to the Jaguar, 32X, Super NES, PlayStation, 3DO and Saturn.[9] Both books can be downloaded as free PDFs, and readers may pay what they choose.[9][10]

## Lessons from the code

In his 1997 note, Carmack looked back on parts of the *Doom* code as silly, but said that it was still a good base to try ideas on.[1] He suggested that the renderer could become one front-to-back walk of the BSP tree, with floors and ceilings drawn as polygons.[1] He called the movement and line-of-sight checks against the map's lines one of the bigger mistakes, and suggested that a BSP line clip could do the line-of-sight test.[1] He listed projects for readers: ports, new rendering and play features, network games and a version for 3D graphics cards.[1]

Both Black Books treat the hardware as part of the subject: the *Wolfenstein 3D* book is about the engine and the 386 PC with its VGA card, and the *Doom* book covers the PC and NeXT hardware as well as the engine.[8][9]

## See also

- [[Licenses for open-source games|Background/Licenses for open-source games]]
- [[8-bit and 16-bit tricks|Background/8-bit and 16-bit tricks]]
- [[A 2D renderer from scratch|Background/A 2D renderer from scratch]]
- [[Fixed-point arithmetic|Background/Fixed-point arithmetic]]

## References

1. Carmack, John (December 23, 1997). ["README.TXT"](https://github.com/id-Software/DOOM). *DOOM Open Source Release*. id Software, via GitHub. Retrieved December 19, 2026.
2. Minotti, Mike (June 22, 2016). ["Quake shook up the shooter market 20 years ago"](https://gamesbeat.com/quake-shook-up-the-shooter-market-20-years-ago/). *GamesBeat*. Retrieved December 19, 2026.
3. Tyson, Mark (June 22, 2026). ["Quake changed gaming forever 30 years ago today"](https://www.tomshardware.com/video-games/pc-gaming/quake-changed-gaming-forever-30-years-ago-today-seminal-title-established-online-multiplayer-culture-and-made-3d-graphics-accelerators-essential-pc-components). *Tom's Hardware*. Retrieved December 19, 2026.
4. Gibson, Steve (December 21, 1999). ["Quake Source Released"](https://shacknews.com/article/3555/quake-source-released). *Shacknews*. Retrieved December 19, 2026.
5. ["Quake GPL Source Release"](https://github.com/id-Software/Quake). id Software, via GitHub. Retrieved December 19, 2026.
6. ["The BUILD Engine"](https://icculus.org/BUILD). *icculus.org*. Retrieved December 19, 2026.
7. Silverman, Ken (June 20, 2000). ["BUILDLIC.TXT"](https://ftp.riken.jp/Linux/gentoo-portage/licenses/BUILDLIC). Copy in the Gentoo license collection. Retrieved December 19, 2026.
8. Guadagno, Dean. ["Game Engine Black Book: Wolfenstein 3D"](https://www.thevideogamelibrary.org/book/game-engine-black-book-wolfenstein-3d). *TheVideoGameLibrary*. Retrieved December 19, 2026.
9. Sanglard, Fabien. ["Game Engine Black Book: DOOM"](https://fabiensanglard.net/gebbdoom). *Fabien Sanglard*. Retrieved December 19, 2026.
10. Sanglard, Fabien. ["Game Engine Black Books"](https://fabiensanglard.net/gebb/). *Fabien Sanglard*. Retrieved December 19, 2026.
