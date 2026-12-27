# Climbing in games

---

**Climbing** in games is movement up, down and across steep surfaces, from ladders and marked handholds to walls that a character can climb almost anywhere. Designers treat it as a problem of effort and choice: how the player grips, what limits the climb, how a route is found, and what a fall costs. In some games the character climbs by itself once the player pushes toward a wall, and others give the player control of each hand or even each limb.

Many climbing games set a limit through stamina, a store of effort that drains on the wall and returns with rest. *The Legend of Zelda: Breath of the Wild* let its hero climb walls almost anywhere, within the limit of a stamina gauge. *Peak* put hunger, injuries and heavy loads on the same bar as stamina, and *Cairn* has no stamina bar and shows strain through trembling limbs and heavy breathing. Climbing also carries risk, since a fall often takes away height that the player has worked for. A climbing system also has to find the surfaces that can be climbed, keep the character on them around corners, and fit its movement to each hold.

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

A 2026 paper on 2D games by Radek Richtr and Barbora Kyseľová counts still ropes and vines among the earliest rope mechanics in video games. In *Super Mario Bros.* and *DuckTales* they worked like ladders, and gave short stretches of climbing inside games about jumping.[1]

In *Shadow of the Colossus*, climbing became the way to fight. The weak points of each giant are always high on its body, so the player holds a button to grip any surface that gives a hold, while the creature shakes and bucks to throw the player off.[2] The first *Assassin's Creed*, from 2007, had its hero run up walls and climb by loose bricks, windowsills and other handholds to reach rooftops.[3] Ten years later, *Assassin's Creed Origins* let its hero climb nearly any surface, usually with no need to find a clear handhold.[3]

*Breath of the Wild*, also from 2017, made climbing part of exploring a whole landscape. Its director, Hidemaro Fujibayashi, has said that early prototypes had Link run into walls and jump over them, which did not feel right, until the team asked why he should not simply climb. The producer, Eiji Aonuma, said that joining climbing and gliding meant that players never have to stop moving.[4] In a later interview, Fujibayashi named climbing a cliff and gliding back down as one of the starting ideas of the game. He added that letting players climb walls almost anywhere made the team think harder about the landscape.[5]

## Control

### Pushing into a wall

Climbing can use the ordinary movement control. Aonuma described players of *Breath of the Wild* who push the stick forward and can keep going, up a wall and then off it with the glider.[4] A tutorial by the programmer Jasper Flick shows how such input can be read relative to a wall. For its ball-shaped character, forward input becomes movement up the wall, and left and right are found from the direction that the wall faces. The character is always pushed toward the surface, which stands for its grip and carries it around outer corners. This push is strong: 90 percent of the greatest climbing acceleration, a little less than the whole so that the character does not stick in inner corners.[6] Flick treats surfaces up to an angle of 140 degrees as climbable by default, where 90 degrees is a vertical wall, so that overhangs of a little more than 45 degrees work, and leaves ceilings out.[6]

### One control for each hand

Other games tie the hands of the character to the hands of the player. In *Grow Home*, released by Ubisoft in 2015, the left and right triggers of a gamepad each close one hand of the robot BUD, who can hold on to any object, according to Ubisoft. BUD has no prepared animations, and his movement is worked out from physics while the game runs.[7] His body hangs between his hands as he climbs, and Jordan Erica Webber, reviewing the game for *PC Gamer*, wrote that the strain of climbing was felt in the player's wrists after a couple of hours.[8]

*Jusant*, released in 2023 by Don't Nod, uses the triggers in the same way. Pressing one grips a hold, releasing it lets go, and releasing both lets gravity take over. Its co-creative director, Kevin Poupard, said that the team tried and dropped control of the legs to keep the game easy to approach.[9]

### Limb by limb

*Cairn*, by The Game Bakers, goes further and gives the player each arm and leg of the climber Aava in turn. Hands and feet can be placed anywhere, so the team combined inverse kinematics, which finds the pose of a limb from the place of its end, with procedural animation. One part of the program makes the movement while another measures the effort of each move and how stable the climber is.[10] The creative director, Emeric Thoa, told *TechRadar* that a more realistic limit on Aava's flexibility was less fun and felt more like a punishment.[11]

## Limits on climbing

### Stamina

A stamina gauge sets how far a character can climb before it must rest or let go. In *Breath of the Wild*, a writer for GamesRadar+ argued that the limited gauge is part of what makes each ascent feel earned.[12] Repeated jumps up a wall drain the gauge quickly. Vertical surfaces cannot be climbed in the rain, so a guide by *GamesBeat* advises players to look for slopes that are a few degrees less steep or to wait for the rain to stop.[13]

A resting move was once planned and then cut. For about half of the development, players could stab a weapon into the wall and rest on it. Shigeru Miyamoto objected that nobody can stand on the tip of a sword, and the team gave up the idea after it also considered cracks in the walls.[14] *Jusant* does let the climber rest on the wall, which gives back a small part of its stamina meter, while bright sunlight in one area has a large effect on the meter.[9]

### One bar for everything

In *Peak*, a cooperative game from 2025 by Aggro Crab and Landfall, stamina also stands for the condition of the climber. Nick Kaman of Aggro Crab said at the Game Developers Conference in 2026 that hunger, injuries and the weight of carried items all take up space on the same bar and so leave less stamina. He said that the idea "solves every design problem you could ever think of," and the report adds that any later idea fit as long as it concerned the wall or the bar.[15] After a bad fall, for example, the lost stamina comes back only with a medical kit.[16]

### Strain without a gauge

*Cairn* has no stamina bar, and the player reads the state of the climber from her body.[17] Her limbs shake, her breathing grows faster, and the controller vibrates.[10] The arms and legs tremble hardest on poor holds. Optional settings mark the limb under control and show a visual effect when a hold is good.[11] Players recover by eating or drinking, or by placing a piton, a metal spike that holds the rope, and hanging from it.[10]

## Routes and rest

Climbing asks the player to read a surface. Mark Serrels, the editor of *Kotaku Australia* and a regular climber, noted in 2015 that climbers call a route a "problem," and argued that games should offer a choice of routes that has to be worked out. He also asked that animation show the size of a hold and the strain on the climber, so that difficulty can be seen and felt.[18]

Routes differ between games. In *Breath of the Wild*, cliffs hide ledges and resting points, which turns a long climb into a puzzle of planning by eye.[12] In *Cairn*, no white marks lead the player along a single route.[19] Its walls are not meant to have one correct path, although some have more easy holds than others.[10] In *Jusant*, each wall is meant to work as its own puzzle, and each area adds a new difficulty.[9]

## Falling

William Hughes of *The A.V. Club* called climbing the tensest verb in games. He wrote that a fall does more than hurt the character, because it takes away progress that was hard to win.[20] Games soften or sharpen this in different ways. In *Grow Home*, leaves and flowers serve as parachutes, and a robot that is destroyed returns at the last checkpoint unlocked.[8] In *Shadow of the Colossus*, a fall from a colossus usually does little damage, but the player must climb up again.[2]

*Cairn* offers several levels of risk. Its team first considered a game with no save points and kept that as an option, and an assist mode can rewind time to before a fall or give an unlimited number of pitons.[11] The loss of progress as a design tool is discussed further in [[Failure and respawning in games|Background/Failure and respawning in games]].

## Technique

A climbing system needs to know where the wall is, when the climb starts and when it ends. In Flick's tutorial, surfaces that can be climbed are detected in the same way as ground and steep slopes, but counted separately, with their own combined direction. In the finished version, the character climbs only while a button is held and it touches a suitable surface, and it needs an acceleration that is high next to its climbing speed to hold on reliably. The default values are 20 and 2.[6]

Animation is the other half of the problem, since fixed animations fit only fixed holds. *Grow Home* and *Cairn* both replaced them with movement computed for each place where a hand or foot lands, a method covered in [[Procedural animation|Background/Procedural animation]].[7][10] Thoa estimated that work on *Cairn* that would take one week in another game took six to twelve times as long.[19]

## See also

- [[Third-person cameras|Background/Third-person cameras]]
- [[Platformer controllers|Background/Platformer controllers]]
- [[Game feel and juice|Background/Game feel and juice]]
- [[Difficulty and flow in games|Background/Difficulty and flow in games]]
- [[Traversal in games|Background/Traversal in games]]
- [[Swinging and grappling in games|Background/Swinging and grappling in games]]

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
11. Thwaites, Sarah (January 30, 2026). ["'Why do they climb mountains? Why do they sacrifice everything and take so many risks just to climb a rock – nobody asked them to?': Cairn's creative director unpacks the studio's survival-climber"](https://www.techradar.com/gaming/cairn-climbing-game-interview). *TechRadar*. Retrieved December 25, 2026.
12. Houghton, David (March 24, 2017). ["Zelda: Breath of the Wild's climbing is the secret ingredient that finally adds real adventure to open-world gaming"](https://www.gamesradar.com/the-legend-of-zelda-breath-of-the-wilds-climbing-is-the-secret-ingredient-that-finally-adds-real-adventure-to-open-world-gaming). *GamesRadar+*. Retrieved December 25, 2026.
13. Grubb, Jeff (March 14, 2017). ["Zelda: Breath of the Wild tips: How to kill Guardians, climb in the rain, and more"](https://gamesbeat.com/zelda-breath-of-the-wild-guide/). *GamesBeat*. Retrieved December 25, 2026.
14. Brown, Peter (April 5, 2017). ["New Tales From The Making Of Zelda: Breath Of The Wild"](https://www.gamespot.com/articles/new-tales-from-the-making-of-zelda-breath-of-the-w/1100-6449174/). *GameSpot*. Retrieved December 25, 2026.
15. McGlynn, Anthony (March 11, 2026). ["Peak devs originally borrowed from Zelda Breath of the Wild's climbing, but 'everything changed' 1 week into development: 'At this point, the game kind of made itself'"](https://www.gamesradar.com/games/co-op/peak-devs-originally-borrowed-from-zelda-breath-of-the-wilds-climbing-but-everything-changed-1-week-into-development-at-this-point-the-game-kind-of-made-itself/). *GamesRadar+*. Retrieved December 25, 2026.
16. Jones, Ali (August 15, 2025). ["Forget Elden Ring Nightreign or Expedition 33, the toughest boss fight I've faced this year is a slippery rock face on an empty stomach"](https://www.gamesradar.com/games/co-op/forget-elden-ring-nightreign-or-expedition-33-the-toughest-boss-fight-ive-faced-this-year-is-a-slippery-rock-face-on-an-empty-stomach). *GamesRadar+*. Retrieved December 25, 2026.
17. Watts, Rachel (January 7, 2026). ["'We wanted to explore that longing for absolute freedom': Cairn is a survival climbing game about human will, endurance, and sacrifice"](https://www.gamesradar.com/games/adventure/we-wanted-to-explore-that-longing-for-absolute-freedom-cairn-is-a-survival-climbing-game-about-human-will-endurance-and-sacrifice). *GamesRadar+*. Retrieved December 25, 2026.
18. Serrels, Mark (March 5, 2015). ["Five Ways We Can Improve Climbing In Video Games"](https://kotaku.com/five-ways-we-can-improve-climbing-in-video-games-1689757283). *Kotaku*. Retrieved December 25, 2026.
19. Kemp, Luke (January 12, 2025). ["'Climbing is in itself a game, with rules everybody knows': Cairn's tense, strategic ascents are making our palms sweat"](https://www.gamesradar.com/games/action/climbing-is-in-itself-a-game-with-rules-everybody-knows-cairns-tense-strategic-ascents-are-making-our-palms-sweat). *GamesRadar+*. Retrieved December 25, 2026.
20. Hughes, William (September 5, 2025). ["Is 'climbing' video gaming's best verb?"](https://www.avclub.com/game-theory-peak-climbing-verb). *The A.V. Club*. Retrieved December 25, 2026.
