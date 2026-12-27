# Algorithmic composition

---

In music and computer science, **algorithmic composition** is the writing of music, in part or in whole, by a formal procedure that a computer or a person can carry out step by step. Its roots are older than the computer: eighteenth-century dice games built minuets from tables of prepared bars. The Illiac Suite for string quartet, made with a computer at the University of Illinois in 1956, is an early computer example. Since then the field has used many methods, and five common ones are described here.

A Markov chain learns from a body of music how likely each note is to follow the ones before it, and then makes new lines with the same odds. It is simple and sounds like its source, but it has no plan beyond the next few notes. A generative grammar rewrites symbols into longer strings, so it suits the nested phrases and sections of music, though good rules are hard to write. Rule and constraint systems state what a correct result must satisfy, as a textbook of harmony does, and then search for music that meets every rule; the search can be slow and the rules incomplete. Cellular automata give rich patterns from tiny rules, but nothing in them is musical until a composer chooses how to map cells to notes. Euclidean rhythms, which Godfried Toussaint linked in 2005 to a timing method by E. Bjorklund, spread a number of beats as evenly as possible over a cycle and reproduce many traditional rhythms, but they cover only one kind of pattern.

| **Algorithmic composition** | |
|---|---|
| Field | Music composition; computer music |
| Early precursor | Musical dice games, from 1757 |
| Early computer work | Illiac Suite (1956), Lejaren Hiller and Leonard Isaacson |
| Probabilistic methods | Markov chains |
| Structural methods | Generative grammars; L-systems; Experiments in Musical Intelligence |
| Search methods | Rule systems; constraint programming |
| Pattern methods | Cellular automata; Euclidean rhythms |
| Survey | Fernández and Vico, Journal of Artificial Intelligence Research (2013) |

**Contents**

- 1 Definition
- 2 History
  - 2.1 Dice games
  - 2.2 The Illiac Suite and early computer work
- 3 Markov chains
- 4 Generative grammars
  - 4.1 Grammars and L-systems
  - 4.2 Experiments in Musical Intelligence
- 5 Rule and constraint systems
- 6 Cellular automata
- 7 Euclidean rhythms
- 8 See also
- 9 References

## Definition

J. D. Fernández and F. Vico, in their 2013 survey of artificial intelligence methods for the field, define algorithmic composition as the partial or total automation of composing music by formal, computational means. They list grammars, probabilistic methods, neural networks, rule-based systems, constraint programming and evolutionary algorithms among the techniques used since the 1950s. They also name older formal methods as forerunners, among them the Micrologus of d'Arezzo, species counterpoint, Schoenberg's twelve-tone technique and the chance music of Cage. The survey places the work of Xenakis, who used stochastic algorithms to produce raw material and used computers from the early 1960s, closer to computer-aided composition than to automatic composition.[1]

## History

### Dice games

Dice games are an early example of such procedures. Ivars Peterson, writing in Science News in 2001, traces them to Johann Philipp Kirnberger, a former pupil of J. S. Bach, who in 1757 proposed choosing prepared fragments with dice to make polonaises and minuets. About twenty years later the Austrian composer Maximilian Stadler published bars and tables for minuets and trios.[2]

The best known game, the Musikalisches Würfelspiel, was printed in Berlin in 1792 under Mozart's name, although most scholars do not accept that he wrote it. It assembles a waltz of 16 bars from 176 prepared bars, set out in two tables of 11 rows and eight columns. A roll of two dice picks the row for each bar. Two dice make a total of seven the most likely, so some rows come up more often than others. Peterson gives the number of possible waltzes as 11 to the power 16, about 4.6 times 10 to the power 16, or fewer when identical bars in one column are counted once.[2]

### The Illiac Suite and early computer work

Lejaren Hiller, with Leonard Isaacson, used the ILLIAC I computer at the University of Illinois to make the Illiac Suite. The university's Distributed Museum describes it in four movements, or experiments. The first gives simple melodies in a Renaissance manner, held in check by many rules. The second has four voices and moves from random noise toward more ordered music. The third uses the chromatic scale in a twentieth-century style; its output was too dissonant and was changed by hand afterward. The fourth uses probability methods, among them a Markov chain Monte Carlo method, and its output was copied out as a score for string quartet. The museum says that a quartet of students played the first three movements on August 9, 1956, in the Illini Union, and that the work was complete by the end of that year.[3] Fernández and Vico add that classical counterpoint rules drove the first two movements.[1]

Other early work used Markov chains. Pinkerton's "Banal Tune-Maker" of 1956, described in Scientific American, was a chain built from nursery tunes, and Brooks and his colleagues explored the method in 1957.[1] In 1961 Olson and Belar built a machine that made melodies from a Markov analysis of the pitches and rhythms of eleven songs by Stephen Foster.[4]

## Markov chains

A Markov chain makes a sequence one step at a time, and the chance of each new state depends only on the last few states. In music the states are often the pitches or durations of a [[melody|Background/Melody]], as in the study of Foster's songs. The order of the chain is the number of past states it looks at. A chain of order zero only uses how often each state occurs overall, a first-order chain uses the one state before, and a second-order chain uses the two states before. The probabilities are counted from source music, so new material keeps the local habits of the source. As the order rises, the output comes closer to the source.[4]

The method has clear strengths. Fernández and Vico describe Markov chains as easy to build, either from a body of music or by hand, and as popular with composers and in software tools.[1] Its weaknesses are just as clear. A chain built from examples only captures short-range statistics. The survey cites a 1972 study by Moorer, who found that low-order chains gave strange, aimless music, while high-order chains repeated whole stretches of the source and cost a great deal to train. For this reason the survey says that Markov chains came to be seen mostly as a source of raw material, not as a complete composer.[1] Later systems tried to reduce these problems with chains of variable order, such as Pachet's Continuator of 2002, and with hidden Markov models.[1] The MIT course notes on the subject also present a change of order over time as a way to give longer-range behavior.[4]

## Generative grammars

### Grammars and L-systems

A formal grammar is a set of rules, called productions, each of which replaces a symbol with a string of symbols, starting from an initial word called the axiom.[6] Fernández and Vico say that grammars suit the hierarchical structure of music, in which small units group into larger ones. They add that almost all such research used regular or context-free grammars, because context-sensitive grammars are hard to build beyond toy systems.[1] Grammars also came from music theory. Fred Lerdahl and Ray Jackendoff's *A Generative Theory of Tonal Music* (1983) applies ideas from generative linguistics to describe the structure that an experienced listener of Western classical music hears without knowing it.[5] It was a theory of analysis, not a method of composition, but it influenced later composing grammars.[1]

An L-system is a kind of grammar that Lindenmayer introduced in 1968. It differs from a Chomsky grammar, which rewrites one symbol at a time, because it rewrites every symbol of the string at once. In 1986 Przemyslaw Prusinkiewicz turned L-system strings into scores. A "turtle" reads the string and draws a path; each horizontal piece of the path becomes a note, its height sets the pitch in a chosen scale and its length sets the duration. His main example was a score drawn from a Hilbert curve. He found that the results were fairly complex despite the very simple rules and had a clear inner structure, so they did not sound like a random assembly.[6]

Fernández and Vico report a lasting concern, which goes back to Moorer, that grammars fail to capture the coherence and the fine details that composition needs. Good rules are also hard to write by hand, and one remedy has been to infer grammars automatically from examples.[1]

### Experiments in Musical Intelligence

The composer David Cope, of the University of California, Santa Cruz, began Experiments in Musical Intelligence (EMI) in the early 1980s, when he was blocked on an opera commission. A 1996 university news release says that the program worked from 1987, when it wrote a sonata in the style of Mozart. EMI does not invent music from nothing. The user chooses works by one composer that are alike in tempo, range and scoring; EMI analyzes them, finds the composer's "signatures", breaks the music into parts and puts the parts together again into a new piece that keeps those signatures. It imitated Bach, Mozart, Stravinsky, Gershwin, Joplin and Cope himself.[7] Fernández and Vico describe the internal method: EMI finds signatures by pattern matching and builds an augmented transition network, a kind of grammar, from the analyzed works.[1]

EMI shows both the power and the limits of the data-driven approach. Chris Garcia of the Computer History Museum reports that in a listening test organized by Douglas Hofstadter, an audience took an EMI piece in the style of Bach for real Bach and took a human composer's piece for the computer's. Hofstadter was nevertheless troubled that the program does not make a style of its own and depends on earlier composers.[8] Fernández and Vico note that Wiggins in 2008 questioned the validity of Cope's method for his later program, Emily Howell.[1]

## Rule and constraint systems

Rule systems encode the knowledge that composers and teachers already state as rules, such as the rules of counterpoint, so the approach is a natural one for the field. A well-known example is Ebcioğlu's CHORAL of 1988, which used about 350 rules, written in a logic language of its own, to harmonize chorales in the style of Bach.[1] Constraint programming is a related approach: the program states the conditions that a result must meet and then searches for values that meet all of them. Torsten Anders and Eduardo Miranda, in a 2011 survey, say that this declarative and modular style resembles the way music theory is usually written. Models of this kind exist for counterpoint, harmony, rhythm, form and instrumentation, and general music constraint systems supply ready-made parts so that each theory need not be built from the start.[9]

The weaknesses lie in the rules and in the search. Rothgeb found in 1968 that the classical rules he coded were to some degree incomplete and inconsistent, and Ebcioğlu had to add rules of his own before his 1980 counterpoint program gave acceptable results. Search can be costly. One Prolog system from 1991, by Tsang and Aitken, needed up to 70 megabytes of memory to harmonize a phrase of 11 notes with 20 rules. Strict constraints can also leave no solution at all, so some systems, such as OMClouds, replace hard rules with costs to reduce, at the price of no longer being sure to search every option.[1]

## Cellular automata

A cellular automaton is a grid of cells, each in one of a few states, in which every cell changes at each step according to the states of its neighbors. Wolfram sorted such systems into four classes of behavior: patterns that die out or become fixed, patterns that repeat, chaotic patterns, and complex localized structures. Dave Burraston and Ernest Edmonds, in a 2005 review of their use in music, describe a very wide range of behavior from simple rules as "pattern for free".[10]

Xenakis used a cellular automaton, run on a pocket computer in 1986, to choose the succession of chords in his work Horos. Miranda's CAMUS system ran two automata side by side. In Conway's Game of Life, the position of each live cell set the intervals of a three-note chord, and a second automaton, Demon Cyclic Space, chose the instrument by sending each note to the [[MIDI|Background/MIDI]] channel that matched its cell's state. A later version, CAMUS 3D, added a third dimension for four-note chords and a first-order Markov chain.[10]

The main weakness is the mapping. A cellular automaton knows nothing about music, so every musical result depends on how a composer turns cells into sounds. Burraston and Edmonds cite the view of Bowcott that a mapping should follow the behavior of the automaton, not merely its picture on the screen. They also note that many systems use too few cells for complex behavior, which needs roughly 150 cells or more, that loudness and timing have had little attention next to pitch, and that the many different mappings make systems hard to compare.[10]

## Euclidean rhythms

A Euclidean rhythm places a number of onsets, `k`, among a number of equal time steps, `n`, so that the onsets are spread as evenly as possible around the cycle. Toussaint writes it as `E(k,n)`. The method came from nuclear physics: E. Bjorklund needed to spread timing pulses evenly for the spallation neutron source accelerator, and his algorithm has the same structure as the algorithm of Euclid, from about 300 BC, for the greatest common divisor of two numbers. Both work by repeated subtraction. Bjorklund's method starts with `k` ones followed by `n - k` zeros, and it repeatedly attaches the remaining zeros, and then the leftover groups, to the groups in front until the leftover is a single group.[11]

Toussaint's 2005 paper showed that the method produces many rhythms used as timelines, or ostinatos, which are short patterns repeated through a piece. `E(3,8)`, written `x . . x . . x .`, is the Cuban tresillo, and `E(5,8)` is the Cuban cinquillo. `E(7,12)` is a West African bell pattern, and `E(5,16)` is the bossa nova rhythm of Brazil.[11] A rhythm that starts on a different onset is a rotation of the same pattern, which the paper calls a necklace, and many traditional rhythms are rotations of one Euclidean rhythm.[11] In 2009 Erik D. Demaine, Toussaint and their colleagues proved that Euclidean rhythms are the only rhythms, up to rotation, that maximize the sum of the straight-line distances between all pairs of onsets placed on a circle. They also showed that several other methods, among them a construction by Clough and Douthett for maximally even sets, give the same patterns up to rotation. They also cite a result of Harris and Reingold that the Euclidean algorithm describes the Bresenham algorithm for drawing lines on a pixel grid.[12]

Bjorklund's method needs only the two numbers, and in the worst case it takes a number of steps proportional to `n`. Its limits follow from its definition. Each zero is a rest or an unaccented step, so the pattern says nothing about accents, pitches or durations. Not every traditional timeline is Euclidean: Toussaint gives an Afro-Cuban bell pattern that is not. He also leaves open why music of different regions favors different kinds of even pattern.[11] For each pair of numbers there is only one such rhythm, apart from rotation.[12]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Generated names and text|Background/Generated names and text]]
- [[Wave function collapse|Background/Wave function collapse]]
- [[Polyrhythm and phase music|Background/Polyrhythm and phase music]]
- [[Meter, swing and groove|Background/Meter, swing and groove]]
- [[Constrained Markov models in music|Background/Constrained Markov models in music]]
- [[Structure in generated music|Background/Structure in generated music]]
- [[Neural models of written music|Background/Neural models of written music]]

## References

1. Fernández, J. D.; Vico, F. (2013). ["AI Methods in Algorithmic Composition: A Comprehensive Survey"](https://doi.org/10.1613/jair.3908). *Journal of Artificial Intelligence Research*. 48: 513-582. doi:10.1613/jair.3908.
2. Peterson, Ivars (August 23, 2001). ["Mozart's Melody Machine"](https://www.sciencenews.org/article/mozarts-melody-machine-0). *Science News*. Retrieved December 15, 2026.
3. ["ILLIAC Suite"](https://distributedmuseum.illinois.edu/exhibit/illiac-suite/). *Distributed Museum*. University of Illinois Urbana-Champaign. Retrieved December 15, 2026.
4. ["Chapter 10. Meeting 10, Approaches: Probability and Markov Chains"](https://ocw.mit.edu/courses/21m-380-music-and-technology-algorithmic-and-generative-music-spring-2010/3897887714108d3a505e0a1993bb5e82_MIT21M_380S10_lec10.pdf). *21M.380 Music and Technology: Algorithmic and Generative Music*. MIT OpenCourseWare. Spring 2010. Retrieved December 15, 2026.
5. Lerdahl, Fred; Jackendoff, Ray (1983). [*A Generative Theory of Tonal Music*](https://library.usi.edu/record/1412188). MIT Press. ISBN 9780262621076.
6. Prusinkiewicz, Przemyslaw (1986). ["Score generation with L-systems"](https://www.algorithmicbotany.org/papers/score.icmc86.pdf). *Proceedings of the 1986 International Computer Music Conference*. 455-457.
7. ["UC Santa Cruz Professor Releases New Book On Computer Program That Composes Its Own Music"](https://news.ucsc.edu/1996/05/uc-santa-cruz-professor-releases-new-book-on-computer-program-that-composes-its-own-music/). *UC Santa Cruz News*. May 16, 1996. Retrieved December 15, 2026.
8. Garcia, Chris (April 29, 2015). ["Algorithmic Music – David Cope and EMI"](https://computerhistory.org/blog/algorithmic-music-david-cope-and-emi/). *Computer History Museum*. Retrieved December 15, 2026.
9. Anders, T.; Miranda, E. R. (2011). ["Constraint Programming Systems for Modeling Music Theories and Composition"](https://researchportal.beds.ac.uk/en/publications/constraint-programming-systems-for-modeling-music-theories-and-co-3/). *ACM Computing Surveys*. 43 (4): 30.
10. Burraston, D.; Edmonds, E. (2005). ["Cellular automata in generative electronic music and sonic art: a historical and technical review"](https://doi.org/10.1080/14626260500370882). *Digital Creativity*. 16 (3): 165-185. doi:10.1080/14626260500370882.
11. Toussaint, Godfried (2005). ["The Euclidean Algorithm Generates Traditional Musical Rhythms"](https://archive.bridgesmathart.org/2005/bridges2005-47.html). *Renaissance Banff: Mathematics, Music, Art, Culture* (Bridges 2005). 47-56. ISBN 0-9665201-6-5.
12. Demaine, E. D.; Gomez-Martin, F.; Meijer, H.; et al. (2009). ["The distance geometry of music"](https://doi.org/10.1016/j.comgeo.2008.04.005). *Computational Geometry*. 42 (5): 429-454. doi:10.1016/j.comgeo.2008.04.005.
