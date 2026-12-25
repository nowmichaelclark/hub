# Climbing in games

---

**Climbing** in games is movement up, down and across steep surfaces, from ladders and marked handholds to walls that a character can climb almost anywhere. Designers treat it as a problem of effort and choice: how the player grips, what limits the climb, how a route is found, and what a fall costs. In some games the character climbs by itself once the player pushes toward a wall, and others give the player control of each hand or even each limb.

Many climbing games set a limit through stamina, a store of effort that drains on the wall and returns with rest. *The Legend of Zelda: Breath of the Wild* let its hero climb almost any surface with a stamina gauge as the main limit. *Peak* put hunger, injuries and heavy loads on the same bar as stamina, and *Cairn* shows strain mainly through trembling limbs and heavy breathing. Climbing also carries risk, since a fall often takes away height that the player has worked for. The camera, the reading of holds and the behavior at corners and ledges are practical problems that every climbing system has to solve.

**Contents**

- 1 History
- 2 Control
  - 2.1 Pushing into a wall
  - 2.2 One control for each hand
  - 2.3 Limb by limb
- 3 Limits on climbing
  - 3.1 Stamina
  - 3.2 One bar for everything
  - 3.3 Strain without a gauge
- 4 Routes and rest
- 5 Falling
- 6 Technique
- 7 See also
- 8 References

## History

In early 2D games, climbing was mostly done on ladders, vines and ropes. A 2026 paper on rope mechanics by Radek Richtr and Barbora Kyseľová describes the still ropes of *Super Mario Bros.* and *DuckTales* as working like ladders: short set pieces inside games about jumping.[1]

In *Shadow of the Colossus*, climbing became the way to fight. The weak points of each giant are always high on its body, so the player holds a button to grip any surface that gives a hold, while the creature shakes and bucks to throw the player off.[2] The first *Assassin's Creed*, from 2007, had its hero run up walls and move along loose bricks, windowsills and other handholds to reach rooftops.[3] Ten years later, *Assassin's Creed Origins* let its hero climb nearly any surface, usually with no need to find a clear handhold.[3]

*Breath of the Wild*, also from 2017, made climbing part of exploring a whole landscape. Its director, Hidemaro Fujibayashi, has said that early prototypes had Link run into walls and jump over them, which did not feel right, until the team asked why he should not simply climb. The producer, Eiji Aonuma, said that joining climbing and gliding meant that players never have to stop moving.[4] In a later interview, Fujibayashi named climbing a cliff and gliding back down as one of the starting ideas of the game.[5]

## Control

### Pushing into a wall

In one common method, the player simply moves toward a wall and the character climbs. The movement input then has to be read relative to the wall. A tutorial by the programmer Jasper Flick describes this for a ball-shaped character: up and down follow the upward direction, and left and right are found from the direction that the wall faces. The character is always pushed slightly toward the surface, which stands for its grip and carries it around outer corners.[6] Flick treats surfaces up to an angle of 140 degrees as climbable by default, so that some overhangs work, and leaves ceilings out.[6]

### One control for each hand

Other games tie the hands of the character to the hands of the player. In *Grow Home*, released by Ubisoft in 2015, the left and right triggers of a gamepad each close one hand of the robot BUD, who can hold on to nearly any object. BUD has no prepared animations, and his movement is worked out from physics while the game runs.[7] His body hangs between his hands as he climbs, and a reviewer for PC Gamer noted no stamina gauge, only sore wrists.[8]

*Jusant*, released in 2023 by Don't Nod, uses the triggers in the same way. Pressing one grips a hold, releasing it lets go, and releasing both lets gravity take over. Its co-creative director, Kevin Poupard, said that the team dropped control of the legs to keep the game easy to approach.[9]

### Limb by limb

*Cairn*, by The Game Bakers, goes further and gives the player each arm and leg of the climber Aava in turn. Hands and feet can be placed anywhere, so the team combined inverse kinematics, which finds the pose of a limb from the place of its end, with procedural animation. One part of the program makes the movement while another measures the effort of each move and how stable the climber is.[10] The creative director, Emeric Thoa, told TechRadar that a more realistic limit on how far the legs can bend was less fun and felt more like a punishment.[11]

## Limits on climbing

### Stamina

A stamina gauge sets how far a character can climb before it must rest or let go. In *Breath of the Wild*, a writer for GamesRadar+ argued that the limited gauge is part of what makes each ascent feel earned.[12] Jumping up the wall drains the gauge faster, and rain makes vertical surfaces almost impossible to climb, so players look for slopes that are a few degrees less steep or wait for the weather to change.[13]

A resting move was once planned and then cut. For about half of the development, players could stab a weapon into the wall and rest on it. Shigeru Miyamoto objected that nobody can stand on the tip of a sword, and the team gave up the idea after it also considered cracks in the walls.[14] *Jusant* does let the climber rest on the wall, which gives back a small part of its stamina meter, while strong sunlight in one area drains the meter faster.[9]

### One bar for everything

In *Peak*, a cooperative game from 2025 by Aggro Crab and Landfall, stamina also stands for the condition of the climber. Nick Kaman of Aggro Crab said at the Game Developers Conference in 2026 that hunger, injuries and the weight of carried items all take up space on the same bar and so leave less stamina. He said that the idea "solves every design problem you could ever think of" and that later ideas only had to concern the wall or the bar.[15] After a bad fall, for example, the lost part of the bar comes back only with medical supplies.[16]

### Strain without a gauge

*Cairn* shows effort mostly through the body. A poor hold makes a limb shake, breathing grows faster, and the controller vibrates.[10] The game also marks which limb the player controls and gives a sign when a hold is good.[11] Players recover by eating or drinking, or by placing a piton, a metal spike that holds the rope, and hanging from it.[10]

## Routes and rest

Climbing asks the player to read a surface. Mark Serrels, a journalist, noted in 2015 that climbers call a route a "problem," and argued that games should offer a choice of routes that has to be worked out. He also asked that animation show the size of a hold and the strain on the climber, so that difficulty can be seen and felt.[17]

The two styles of route differ between games. In *Breath of the Wild*, cliffs hide ledges and resting points, which turns a long climb into a puzzle of planning by eye.[12] The walls of *Cairn* are not marked and are not meant to have one correct path, although some have more easy holds than others.[10] In *Jusant*, each wall is meant to work as its own puzzle, and each area adds a new difficulty.[9]

## Falling

William Hughes of *The A.V. Club* called climbing the tensest verb in games, because a fall does more than hurt the character: it takes away progress that was hard to win.[18] Games soften or sharpen this in different ways. In *Grow Home*, leaves and flowers serve as parachutes, and a robot that breaks returns at the last checkpoint reached.[8] In *Shadow of the Colossus*, a fall from a colossus usually does little damage, but the player must climb up again.[2]

*Cairn* offers several levels of risk. Its team considered a game with no saving at all and kept that as an option, and an assist mode can rewind time to before a fall or give an unlimited number of pitons.[11] The loss of progress as a design tool is discussed further in [[Failure and respawning in games|Background/Failure and respawning in games]].

## Technique

A climbing system needs to know where the wall is, when the climb starts and when it ends. In Flick's tutorial, surfaces that can be climbed are detected in the same way as ground and steep slopes, but counted separately, with their own average direction. The character climbs while a button is held and a suitable surface is near, and it needs a strong acceleration toward its climbing speed to hold on reliably.[6]

Animation is the other half of the problem, since fixed animations fit only fixed holds. *Grow Home* and *Cairn* both replaced them with movement computed for each place where a hand or foot lands, a method covered in [[Procedural animation|Background/Procedural animation]].[7][10] Thoa estimated that work on *Cairn* that would take one week in another game took six to twelve times as long.[19]

## See also

- [[Third-person cameras|Background/Third-person cameras]]
- [[Platformer controllers|Background/Platformer controllers]]
- [[Game feel and juice|Background/Game feel and juice]]
- [[Difficulty and flow in games|Background/Difficulty and flow in games]]

## References

1. Richtr, Radek; Kyseľová, Barbora (2026). ["Swinging Through History: Rope Mechanics in 2D Games"](https://dl.digra.org/index.php/dl/article/download/2861/2845/2904). *Proceedings of DiGRA 2026*.
2. ["Shadow of the Colossus Review"](https://www.gamespot.com/reviews/shadow-of-the-colossus-review/1900-6135831/). *GameSpot*. Retrieved December 25, 2026.
3. Reparaz, Mikel (September 17, 2024). ["The Evolution of Assassin's Creed's Parkour"](https://news.ubisoft.com/en-us/article/7tPPFQdG9mmV7yCiUmkO1K/the-evolution-of-assassins-creeds-parkour). *Ubisoft News*. Retrieved December 25, 2026.
4. Raine, Jarrod (December 23, 2017). ["Breath of the Wild's Developers Talk About Why They Added Climbing and the Paraglider"](https://www.zeldadungeon.net/?p=126509). *Zelda Dungeon*. Retrieved December 25, 2026.
5. Schilling, Chris (April 26, 2023). ["The Legend of Zelda: Breath of the Wild director on how Link embraced the open world"](https://www.gamesradar.com/the-legend-of-zelda-breath-of-the-wild-director-on-how-link-embraced-the-open-world). *GamesRadar+*. Retrieved December 25, 2026.
6. Flick, Jasper. ["Climbing"](https://catlikecoding.com/unity/tutorials/movement/climbing/). *Catlike Coding*. Retrieved December 25, 2026.
7. Lewis, Anne (January 22, 2015). ["Get Ready to Grow Home"](https://news.ubisoft.com/en-us/article/7fDmgKCCwWJQtyoVoOvvGM/get-ready-to-grow-home). *Ubisoft News*. Retrieved December 25, 2026.
8. Webber, Jordan Erica (February 10, 2015). ["Grow Home review"](https://www.pcgamer.com/uk/grow-home-review). *PC Gamer*. Retrieved December 25, 2026.
9. Kerr, Chris (August 29, 2023). ["Unlocking the catharsis of climbing in meditative puzzler Jusant"](https://www.gamedeveloper.com/design/unlocking-the-catharsis-of-climbing-in-meditative-puzzler-jusant). *Game Developer*. Retrieved December 25, 2026.
10. Francis, Bryant (October 3, 2024). ["Cairn's manual climbing system is like a 'vertical Death Stranding'"](https://www.gamedeveloper.com/design/cairn-s-manual-climbing-system-is-like-a-vertical-death-stranding-). *Game Developer*. Retrieved December 25, 2026.
11. Thwaites, Sarah (January 30, 2026). ["Cairn climbing game interview"](https://www.techradar.com/gaming/cairn-climbing-game-interview). *TechRadar*. Retrieved December 25, 2026.
12. Houghton, David (March 24, 2017). ["Zelda: Breath of the Wild's climbing is the secret ingredient that finally adds real adventure to open-world gaming"](https://www.gamesradar.com/the-legend-of-zelda-breath-of-the-wilds-climbing-is-the-secret-ingredient-that-finally-adds-real-adventure-to-open-world-gaming). *GamesRadar+*. Retrieved December 25, 2026.
13. Grubb, Jeff (March 14, 2017). ["Zelda: Breath of the Wild tips: How to kill Guardians, climb in the rain, and more"](https://gamesbeat.com/zelda-breath-of-the-wild-guide/). *GamesBeat*. Retrieved December 25, 2026.
14. Brown, Peter (April 5, 2017). ["New Tales From The Making Of Zelda: Breath Of The Wild"](https://www.gamespot.com/articles/new-tales-from-the-making-of-zelda-breath-of-the-w/1100-6449174/). *GameSpot*. Retrieved December 25, 2026.
15. McGlynn, Anthony (March 11, 2026). ["Peak devs originally borrowed from Zelda Breath of the Wild's climbing, but everything changed 1 week into development"](https://www.gamesradar.com/games/co-op/peak-devs-originally-borrowed-from-zelda-breath-of-the-wilds-climbing-but-everything-changed-1-week-into-development-at-this-point-the-game-kind-of-made-itself/). *GamesRadar+*. Retrieved December 25, 2026.
16. Jones, Ali (August 15, 2025). ["Forget Elden Ring Nightreign or Expedition 33, the toughest boss fight I've faced this year is a slippery rock face on an empty stomach"](https://www.gamesradar.com/games/co-op/forget-elden-ring-nightreign-or-expedition-33-the-toughest-boss-fight-ive-faced-this-year-is-a-slippery-rock-face-on-an-empty-stomach). *GamesRadar+*. Retrieved December 25, 2026.
17. Serrels, Mark (March 5, 2015). ["Five Ways We Can Improve Climbing In Video Games"](https://kotaku.com/five-ways-we-can-improve-climbing-in-video-games-1689757283). *Kotaku*. Retrieved December 25, 2026.
18. Hughes, William (September 5, 2025). ["Is 'climbing' video gaming's best verb?"](https://www.avclub.com/game-theory-peak-climbing-verb). *The A.V. Club*. Retrieved December 25, 2026.
19. Kemp, Luke (January 12, 2025). ["'Climbing is in itself a game, with rules everybody knows': Cairn's tense, strategic ascents are making our palms sweat"](https://www.gamesradar.com/games/action/climbing-is-in-itself-a-game-with-rules-everybody-knows-cairns-tense-strategic-ascents-are-making-our-palms-sweat). *GamesRadar+*. Retrieved December 25, 2026.
