# Procedural plants

---

**Procedural plants** are trees, shrubs, grasses and other plants whose shapes a computer program builds from rules and numbers instead of from hand-made models. In computer graphics, the field grew out of the Lindenmayer system, or L-system. This is a way of rewriting strings of symbols that Aristid Lindenmayer introduced in 1968 to study how simple many-celled organisms develop. A drawing "turtle" reads the symbols as moves and turns, and brackets start and end branches, so a few short rules can draw a branching plant. Random choices between rules give each plant a slightly different shape, and numbers attached to the symbols carry lengths, angles and widths.

Other methods describe a tree more directly. Parameter models describe a tree by its measurements, such as the ratios by which branches shorten and the angles at which they leave their parent. Space colonization grows branches toward points scattered inside the outline of a crown and removes each point once a branch reaches it. Branch thickness usually follows a rule linked to Leonardo da Vinci and to the pipe model of plant form. Under it, a branch is as thick as the branches it carries put together. The branching skeleton is then wrapped in tubes, and leaves are drawn as small textured cards. Tools such as SpeedTree serve games and film, and real-time drawing lowers the detail of trees far from the camera.

**Contents**

- 1 History
- 2 L-systems
  - 2.1 Rewriting
  - 2.2 Turtle interpretation
  - 2.3 Branching
  - 2.4 Stochastic and parametric L-systems
- 3 Parameter models
- 4 Space colonization
- 5 Branch thickness
- 6 From skeleton to mesh
  - 6.1 Branches
  - 6.2 Leaves and grass
- 7 Tools in games and film
- 8 Cost and variety
- 9 See also
- 10 References

## History

Aristid Lindenmayer published "Mathematical models for cellular interaction in development" in two parts in the *Journal of Theoretical Biology* in 1968.[1] Writing in 2025, Przemyslaw Prusinkiewicz described these papers as the origin of L-systems and called L-systems the leading formalism for modeling the development of plants.[1] *The Algorithmic Beauty of Plants* says that Lindenmayer introduced the systems to study how simple many-celled organisms develop.[2]

Geometry came later. In 1979, Szilard and Quinton showed that very simple L-systems, drawn with an exactly defined geometry such as chain codes, could produce the convoluted curves now called fractals.[2] According to Prusinkiewicz, L-systems were first used to generate pictures in 1984, by Aono and Kunii and by Smith.[3] Smith argued that such plant models are not truly fractal and gave the name "graftals" to a class of objects that draws on both plant and fractal theory. He noted their high "database amplification", the large result that a small description yields.[4] In 1986, Prusinkiewicz proposed that a turtle read an L-system string as drawing commands, and he gave the turtle a stack to save and restore its state.[3]

*The Algorithmic Beauty of Plants*, by Prusinkiewicz and Lindenmayer, was first published by Springer-Verlag in 1990 and reprinted in 1996, and an electronic edition followed in 2004.[2] Other lines of work grew alongside the grammars. Bloomenthal modeled a maple with smooth limb surfaces in 1985, and Weber and Penn published a parameter model of trees in 1995.[5][6] Adam Runions, Brendan Lane and Prusinkiewicz described space colonization in 2007.[7]

## L-systems

### Rewriting

An L-system has three parts: an alphabet of letters, a set of productions (rules that say what each letter becomes) and an axiom, the starting word.[8] Its defining trait is that every letter of a string is rewritten at each step, in parallel. Prusinkiewicz and Lindenmayer contrast this with Chomsky grammars, which apply productions one after another, and link the parallel step to cell divisions that happen at the same time.[2]

In the simplest family, the D0L-systems, the letter D marks a deterministic system with exactly one production for each letter, and the 0 marks that cells do not communicate with their neighbors.[8] Context-sensitive L-systems let a production test the letters beside the one being replaced, which can pass signals along a string.[2]

Strings can grow very fast. With the single rule F → FF, the number of F symbols doubles at each step, so the string has `2^n` letters after `n` steps.[2] The documentation of the L-System node in Houdini, a 3D program by SideFX, warns that the cost rises steeply with each added generation.[9]

### Turtle interpretation

A turtle is an imagined drawing tool with a position and a heading. In two dimensions its state is `(x, y, a)`, where `x` and `y` give its position and `a` the direction it faces, and the user also sets a step length `d` and a turning angle `delta`.[2] The symbol F moves the turtle forward by one step and draws a line, f moves it without drawing, + turns it left by `delta` and − turns it right.[2] Prusinkiewicz preferred the turtle to the older chain codes because its pictures are not tied to a grid, and his 1986 paper used it to draw Koch curves, space-filling curves and fairly lifelike plants.[3]

In three dimensions, the turtle keeps three directions at right angles, heading, left and up, and the symbols & and ^ pitch it down and up while \ and / roll it.[2] Houdini's L-System node reads the same kinds of symbols, but there + turns right and − turns left.[9]

### Branching

A bracketed L-system adds two symbols. The symbol [ pushes the turtle's current state onto a stack, and ] pops the last saved state back, so the turtle returns to the base of a branch without drawing.[2] One example in *The Algorithmic Beauty of Plants* uses the single rule F → F[+F]F[−F]F with an angle of 25.7 degrees, applied five times, to draw a branching plant.[2]

### Stochastic and parametric L-systems

A deterministic L-system draws the same plant every time. In a stochastic L-system, each production carries a probability, and the probabilities of all productions for one letter add up to one, so that plants grown from the same system differ from specimen to specimen.[2] The book's example gives the letter F three possible replacements with probabilities of 0.33, 0.33 and 0.34.[2]

Parametric L-systems attach numbers to the symbols. A module such as `A(x, y)` carries two real values, a production can apply only when a condition such as `y <= 3` holds, and the replacement can compute new values from the old ones.[2] In the book's tree models, for example, a module written `!(w)` sets the width of the segments drawn after it.[2]

## Parameter models

Some models skip grammars and describe a tree by its measurements. In a model by Honda that Prusinkiewicz and Lindenmayer reproduce, each straight segment produces two daughters that are shorter by constant ratios and leave it at constant angles.[2]

Weber and Penn aimed their 1995 model at users who know basic geometry but not botany. They put the tree's overall geometric shape ahead of botanical accuracy.[6] A tree has levels: the trunk is the first, its branches the second, and so on, with leaves at the end. Each level has its own set of numbers, and three or four levels are generally enough.[6] The radius of a branch is that of its parent times the ratio of their lengths raised to a power, and it can never be larger than the parent is at that point. The paper gives the power as 1.2 for an aspen, 1.3 for an oak and 2 for a willow.[6]

The same paper describes a way to lower the detail of trees smoothly at long distances, so that large forests can be drawn. Its full trees have about 5,000 to 100,000 facets. Farther away, stems turn from meshes into lines and leaves into single points, and then fewer of them are drawn. The aspen in its table has 53,248 leaf triangles up close, none at 240 meters (790 ft), and only 1,664 leaf points at 600 meters (1,970 ft).[6]

## Space colonization

Runions, Lane and Prusinkiewicz adapted a two-dimensional model of leaf veins to three dimensions and report that it gives surprisingly realistic trees, with parameters that match features of tree shape valued in landscaping.[7] The user first sets an envelope, a closed volume that bounds the crown, and the method fills it with attraction points that stand for free space; their examples use from 375 to 12,000 points.[7]

At each step, every attraction point is assigned to the closest tree node, but only if it lies within a radius of influence. A node with assigned points grows a new node one step length `D` away, in the average of the unit directions toward those points, and the direction can be bent by a vector for gravity or other tropisms.[7] Any point that a node comes within a kill distance of is then removed. Growth stops when no points are left, when no point is close enough to a node or after a set number of steps.[7] The step length `D` acts as the unit of length of the model, and the radius of influence and kill distance are given as multiples of it, such as a kill distance of `2D`.[7] Afterward, the skeleton can be thinned out, its sharp branching angles softened by moving each node halfway toward the node below it, and its limbs smoothed by subdivision.[7]

## Branch thickness

In 2011, *Inside Science* noted that Leonardo da Vinci had written in his notebook, about 500 years earlier, that the branches of a tree at any height, taken together, are as thick as the trunk.[10] In a 2011 paper, Christophe Eloy gave the rule as the conservation of total cross-sectional area at each branching, and he proposed that it follows from a self-similar branching skeleton combined with branch diameters that resist the loads caused by wind.[11] Eloy tested this with computer models of trees in a simulated wind tunnel, while other researchers held that explanations based on the transport of sap should not be set aside.[10]

The pipe model of Kichiro Shinozaki, Kyoji Yoda, Kazuo Hozumi and Tatuo Kira, published in 1964, came from diagrams of how leaves and other organs are spread by height in plant communities. The authors found that the amount of leaves above any height was proportional to the combined cross-sectional area of the stems and branches at that height, and they described stems and branches as bundles of unit pipes, each carrying a fixed amount of leaves.[12] In trees, pipes that once fed branches that have since fallen stay in the trunk and limbs, which shapes the form of the stem.[12]

Graphics models turn these ideas into formulas. Runions and his coauthors give every branch tip the same starting radius and work down toward the base: where branches of radii `r1` and `r2` join, the radius `r` of the branch below follows `r^n = r1^n + r2^n`, with an exponent `n` usually between 2 and 3.[7] In one model of *The Algorithmic Beauty of Plants*, the width of a segment shrinks by a factor of 0.707, about one over the square root of two, at each branching, a value the authors take from Leonardo's rule for two equal daughter branches.[2]

## From skeleton to mesh

### Branches

A grammar or growth model produces a skeleton of points and connections, and a separate step turns it into surfaces. Bloomenthal's 1985 maple modeled each limb as a generalized cylinder, a tube whose axis is a curve through the skeleton's points, joined the branches with a free-form surface, gave the trunk uneven cross sections, took a bump map from real bark and drew the leaves as textures on simple surfaces.[5] Runions and his coauthors also build their limbs as generalized cylinders, and they orient the cross sections with a parallel transport frame, a way of carrying a frame along a curve so that it does not twist.[7]

Houdini's L-System node can output either the skeleton as lines or tubes built around it. For tubes, one setting gives the number of sides of each cross section, where three sides make swept triangles, and another gives the number of cross sections for each F.[9]

### Leaves and grass

Leaves are usually far too many to model one by one. In the SpeedTree rendering that Kharlamov, Cantlay and Stepanenko describe in *GPU Gems 3*, leaves are flat cards that turn to face the camera, with 3D leaf meshes also supported, and leaves and fronds use textures with transparent areas.[13] They draw the cutout edges of these cards with alpha to coverage, which reduces pixelation and shimmering and, unlike alpha blending, does not need the cards to be sorted by depth.[13]

Pelzer's method for meadows packs several blades of grass into one texture and builds each grass object from three quads that cross in a star shape, so that it looks full from every side.[14] Back-face culling is turned off so that both sides of each quad show, the objects are sorted from back to front and drawn with alpha blending and [[depth testing|Background/Depth testing and overdraw]], and grass in the distance is faded in and out as the viewer moves.[14]

## Tools in games and film

SpeedTree is software for modeling vegetation, made by IDV, which Michael Sechrest and Chris King co-founded.[15] On February 7, 2015, Sechrest, King and the senior software architect Greg Croft received a Scientific and Technical Award from the Academy of Motion Picture Arts and Sciences for the software.[15][16] The company names *Avatar*, *The Avengers* and *Maleficent* among the films that used it.[15] The University of South Carolina reported in 2015 that it had been used in about 40 films and more than 1,000 video games.[16]

Unity Technologies announced on July 22, 2021, that it had bought Interactive Data Visualization, Inc. (IDV) and its suite of products for modeling vegetation.[17] The announcement names *Horizon Zero Dawn*, *The Witcher 3* and *Ghost of Tsushima* among the games that use SpeedTree and calls it the leading foliage tool in the games industry.[17] Unity describes the SpeedTree Modeler as combining procedural generators with manual art tools and exporting to most game engines.[18] Kharlamov and his coauthors describe SpeedTree as middleware for drawing trees in real time.[13]

General 3D programs also build plants from grammars. Houdini's L-System node is meant for trees, flowers and other branching forms, and its documentation calls *The Algorithmic Beauty of Plants* the definitive work on the subject.[9]

## Cost and variety

Generation time depends on the method. Runions and his coauthors report that one tree took a few seconds to a few minutes on a 3 GHz desktop computer, and that the time depends on the parameters, especially the step length `D`.[7]

Current tools lower detail continuously. In SpeedTree's dynamic level of detail, a branch shrinks to its spine before it is removed, branches are removed according to their size and how hidden they are inside the crown, inner leaves go before outer ones, and the remaining leaves can grow to keep the crown full.[19] Branches and fronds can also lose segments along their length or around their cross section.[19] Kharlamov and his coauthors fade between two levels of detail by drawing both at once with offset alpha to coverage.[13] Pelzer notes that moving grass in the vertex shader, based on each vertex's position, lets a whole meadow be drawn in one or a few draw calls but distorts the grass a little. Moving each grass object as a whole in the shader avoids the distortion with as few calls, while animating each cluster of grass on the processor needs a draw call per cluster.[14]

Variety in these methods comes from controlled randomness. Stochastic rules let one L-system produce many different plants,[2] and in Houdini a rule can carry a chance between 0 and 1 of being applied, with each random seed giving a new instance of the same system.[9]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
- [[Procedural animation|Background/Procedural animation]]
- [[Grammars and rewriting|Background/Grammars and rewriting]]
- [[Plant communities by program|Background/Plant communities by program]]

## References

1. Prusinkiewicz, Przemyslaw (2025). ["Pillars of Theoretical Biology: 'Mathematical models for cellular interaction in development, I and II'"](https://doi.org/10.1016/j.jtbi.2025.112142). *Journal of Theoretical Biology*. doi:10.1016/j.jtbi.2025.112142.
2. Prusinkiewicz, Przemyslaw; Lindenmayer, Aristid (1990). [*The Algorithmic Beauty of Plants*](https://algorithmicbotany.org/papers/abop/abop.pdf). Springer-Verlag.
3. Prusinkiewicz, Przemyslaw (1986). ["Graphical applications of L-systems"](https://graphicsinterface.org/proceedings/gi1986/gi1986-44). *Proceedings of Graphics Interface and Vision Interface '86*. pp. 247–253. doi:10.20380/GI1986.44.
4. Smith (1984). ["Plants, fractals, and formal languages"](https://history.siggraph.org/?p=107433). *ACM SIGGRAPH History Archives*. Retrieved December 25, 2026.
5. Bloomenthal (1985). ["Modeling the mighty maple"](https://history.siggraph.org/?p=107420). *ACM SIGGRAPH History Archives*. Retrieved December 25, 2026.
6. Weber, Jason; Penn, Joseph (1995). ["Creation and Rendering of Realistic Trees"](https://courses.cs.duke.edu/fall02/cps124/resources/p119-weber.pdf). *SIGGRAPH 95 Conference Proceedings*. ACM. pp. 119–128. Copy at Duke University. Retrieved December 26, 2026.
7. Runions, Adam; Lane, Brendan; Prusinkiewicz, Przemyslaw (2007). ["Modeling trees with a space colonization algorithm"](https://doi.org/10.2312/NPH/NPH07/063-070). *Eurographics Workshop on Natural Phenomena*. The Eurographics Association. pp. 63–70. doi:10.2312/NPH/NPH07/063-070.
8. ["L-systems"](https://encyclopediaofmath.org/wiki/L-systems). *Encyclopedia of Mathematics*. European Mathematical Society. Retrieved December 25, 2026.
9. ["L-System geometry node"](https://www.sidefx.com/docs/houdini/nodes/sop/lsystem). *Houdini documentation*. SideFX. Retrieved December 25, 2026.
10. Jacobsmeyer, Brian (November 29, 2011). ["Uncovering Da Vinci's Rule of the Trees"](https://www.aip.org/inside-science/uncovering-da-vincis-rule-of-the-trees). *Inside Science*. American Institute of Physics. Retrieved December 25, 2026.
11. Eloy, Christophe (2011). ["Leonardo's rule, self-similarity and wind-induced stresses in trees"](https://doi.org/10.1103/PhysRevLett.107.258101). *Physical Review Letters*. doi:10.1103/PhysRevLett.107.258101.
12. Shinozaki, Kichiro; Yoda, Kyoji; Hozumi, Kazuo; et al. (1964). ["A quantitative analysis of plant form: the pipe model theory, I. Basic analyses"](https://doi.org/10.18960/seitai.14.3_97). *Japanese Journal of Ecology*. 14 (3): 97–105. doi:10.18960/seitai.14.3_97.
13. Kharlamov, A.; Cantlay, I.; Stepanenko, Y. ["Next-Generation SpeedTree Rendering"](https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch04.html). *GPU Gems 3*, chapter 4. NVIDIA. Retrieved December 25, 2026.
14. Pelzer, K. (2004). ["Rendering Countless Blades of Waving Grass"](https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-7-rendering-countless-blades-waving-grass). *GPU Gems*, chapter 7. NVIDIA. Retrieved December 25, 2026.
15. ["2015 Science and Technical Academy Award"](https://store.speedtree.com/?p=140449). *SpeedTree*. Retrieved December 25, 2026.
16. Harman, Thom (February 18, 2015). ["Alumni win Oscar for SpeedTree software"](https://sc.edu/uofsc/posts/2015/02_alumni_win_oscar_for_speedtree_software.php). *University of South Carolina*. Retrieved December 25, 2026.
17. ["Unity Acquires Interactive Data Visualization, Inc. (IDV), Creators of SpeedTree Environment Creation Suite"](https://unity.com/news/unity-acquires-interactive-data-visualization-inc-idv-creators-speedtreer). *Unity*. July 22, 2021. Retrieved December 25, 2026.
18. ["SpeedTree: The Industry Standard for Procedural Modeling"](https://unity.com/products/speedtree). *Unity*. Retrieved December 25, 2026.
19. ["Level of detail"](https://docs.unity.com/en-us/speedtree-modeler/10/level-of-detail). *SpeedTree Modeler 10 documentation*. Unity. Retrieved December 25, 2026.

*Categories: Computer graphics | Procedural generation | Plant modeling*
