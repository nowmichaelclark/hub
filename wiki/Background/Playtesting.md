# Playtesting

---

In game development, **playtesting** is the practice of having people play an unfinished game in order to learn how it works for them. It differs from the search for bugs and from a design review inside a team, because it asks what a player understands, feels and does. Studios watch testers, ask them to speak while they play, give them questionnaires, and record what happens inside the game. Each method has blind spots, and records of play in particular are best combined with observation or players' own comments.

A test can also be tied closely to repair. In the method known by its initials as RITE, a team changes the game as soon as a problem and its fix are clear, sometimes after one tester, and uses the next testers to check the change. A research group at Microsoft joined automatic records with other methods such as surveys. Numbers show where players die or stop, but not why. Programs that play a game by themselves can estimate how hard a new level is for people.

**Contents**

- 1 Purpose
- 2 Methods
  - 2.1 Watching
  - 2.2 Thinking aloud
  - 2.3 Questions and questionnaires
  - 2.4 Records from the game
  - 2.5 Measurements of the body
- 3 From a finding to a fix
  - 3.1 Fast rounds of change
  - 3.2 Examples
- 4 Testers and timing
- 5 Automated play
- 6 Limits
- 7 See also
- 8 References

## Purpose

In her textbook *Game Design Workshop*, the designer Tracy Fullerton calls playtesting the most important single activity of a game designer. She separates it from an internal review, in which the makers play and discuss features, and from quality assurance, the work of finding faults.[1] Mike Ambinder, an experimental psychologist at Valve, describes a loop in which a design is a hypothesis, a playtest is the experiment and the result leads to the next version.[2] He gives several uses for a test: finding weak areas, ending arguments about design, and bringing up new ideas.[2]

## Methods

### Watching

The simplest method is to watch a person play. The team behind *Portal* did this from the beginning of a session to its end, and wrote that one can see clearly when a player is having fun, confused or sad, and that this tells much more than a questionnaire afterward.[3] Watching shows what players really do. Its weaknesses are that a person who is watched may act differently, and that one striking moment can color the observer's view of the whole session.[2]

### Thinking aloud

In a think-aloud test, players say what they think and feel while they play. It helps to explain why something happens. Speaking can disturb play, however, and people often give wrong accounts of their own behavior.[2] In retrospective testing, players first play without speaking and then comment on a recording of the session. It takes longer, but it leaves play undisturbed.[4]

### Questions and questionnaires

Interviews and surveys can answer exact questions, but answers in a group influence each other, and the questions themselves can be biased.[2] Scales with fixed choices allow versions of a game to be compared, at the cost of detail.[2]

Researchers have built standard questionnaires for this. The Player Experience Inventory asks 33 questions about 11 subjects, among them challenge, ease of control, clarity of goals, curiosity and enjoyment. A short form, the miniPXI, asks one question for each.[5] A study of 100 players published in 2024 asked them the short form twice. The agreement between the two occasions was poor to moderate, best for enjoyment and weakest for immersion and challenge, and the authors advised care with single questions in studies over time.[5]

### Records from the game

A game can write down what happens while it is played, such as the place of each death or the time spent in each part. The pattern over many players then shows where something is wrong. In a chapter of the book *Game Analytics*, Anders Drachen, Alessandro Canossa and Janus Rau Møller Sørensen describe several cases. One used only three testers of the weapons in *Kane & Lynch: Dog Days*, and another used about 38,000 deaths recorded while the designers of *Fragile Alliance 2* played one of its maps for fun.[6]

Such records do not explain themselves. The authors of the chapter write that the data can show what players do but cannot directly answer why, and they advise combining it with observation or players' comments.[6] A research group at Microsoft argued that records of behavior are often studied without the players' opinions and circumstances, so that nobody can tell why the players acted as they did. Its system, called TRUE for "tracking real-time user experience," joined the records with other methods such as surveys, and was used to improve games in two case studies.[7] Averages can also hide players at the extremes.[2]

### Measurements of the body

Heart rate, skin conductance and eye movements can show arousal and attention without asking the player.[2] Valve has used all three. John Hopson, who led user research at Bungie, told *GameSpot* that they added little to his studio's methods, since the same things could be learned by asking people.[8]

## From a finding to a fix

### Fast rounds of change

Michael Medlock, Dennis Wixon and colleagues at Microsoft and Ensemble Studios described the rapid iterative testing and evaluation method, or RITE. A session looks like an ordinary usability test. The difference is that a change is made as soon as the problem and the solution are clear, and the next players test the change.[9] After each session, problems are sorted into four groups. Those with a clear cause and a quick fix are repaired at once. Those with a clear cause and a slow fix are started, and the new version is tested when it is ready. Problems with no clear cause, and those that may come from the test itself, wait for more data.[9]

Their example is the tutorial of *Age of Empires II*. Sixteen people who had never played a real-time strategy game took part, and the team changed the tutorial after participants 1, 2, 5, 8, 9 and 10. Of 31 problems, 30 received a fix. The team made 36 fixes in all, a count that includes six repairs of earlier fixes.[9] The number of errors sometimes rose after a change, because players got further and met parts that nobody had reached before.[9] The authors ask that a team agree in advance on the tasks that every player must be able to do, and that enough players follow the last change to show that it holds.[9]

### Examples

In *Portal*, several players became stuck at a puzzle that asked them to redirect a ball of energy twice. The team added two sections that each needed only one redirection, and players who reached the last of the three understood the idea much faster than earlier testers had.[3] The same tests showed that the game became dry after 15 to 30 minutes, which led the team to add a story and the voice of GLaDOS.[3]

On *Left 4 Dead*, a change to the texture behind a ladder was enough to stop a whole test, because the players no longer saw the ladder. The writer Chet Faliszek said that developers often blame the testers in the first rounds and understand by the third or fourth that the fault lies in the design.[10]

## Testers and timing

Valve advises testing early and often, and continuing after release.[2] The *Portal* team had a rough first room to test within its first week, and then brought in a person who had never played the game about once a week or with each large addition. The team wrote that this helped it to stay objective about new content.[3]

Studios also look for different kinds of people. Bungie invited players who had never tried a shooting game to tests of *Halo*. Epic Games typically ran several tests a day, usually of one hour each, with changes often ready for the next one.[8] Long-term play needs another form. In a diary study, a group plays over a period, commonly two weeks or a little more, and reports on it.[11]

## Automated play

Programs can take over a part of the work. At King, the maker of *Candy Crush Saga*, researchers trained a neural network on the moves of human players and let it play new levels. From its rate of success they predicted the rate of human players, with an average error of about four percentage points on 200 levels that the model had not seen.[12] Running a game by machine to find crashes and places where a character gets stuck is covered in [[Automated testing of 3D games|Background/Automated testing of 3D games]].

## Limits

Ambinder's advice is to give weight to what players do and not to what they say, to frame design questions correctly, and to know the strengths and weaknesses of each method.[2] He also warns against seeing patterns in numbers where there are none.[2] In the RITE study, the authors calculated how sure they could be of their repairs. For a problem that affects three players in ten, the chance that it was really gone was at least 88 percent, but for one that affects one player in ten it was only 47 percent.[9]

## See also

- [[Game feel and juice|Background/Game feel and juice]]
- [[Difficulty and flow in games|Background/Difficulty and flow in games]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Listening tests|Background/Listening tests]]
- [[Tuning games from feedback|Background/Tuning games from feedback]]
- [[Opening minutes of a game|Background/Opening minutes of a game]]

## References

1. Fullerton, Tracy (2014). [*Game Design Workshop*, 3rd edition, chapter 9](https://www.oreilly.com/library/view/game-design-workshop/9781482217179/K22093_C009.xhtml). A K Peters/CRC Press.
2. Ambinder, Mike (2009). ["Valve's Approach to Playtesting"](https://cdn.fastly.steamstatic.com/apps/valve/2009/GDC2009_ValvesApproachToPlaytesting.pdf). Valve. Retrieved December 25, 2026.
3. Swift, Kim; et al. (November 4, 2008). ["Thinking With Portals: Creating Valve's New IP"](https://www.gamedeveloper.com/design/thinking-with-portals-creating-valve-s-new-ip). *Game Developer*. Retrieved December 25, 2026.
4. ["Testing Methods"](https://gur.ucsc.edu/testing-methods). *Games User Research*. University of California, Santa Cruz. Retrieved December 25, 2026.
5. Haider, A.; Wallner, G.; Gerling, K.; et al. (2024). ["An Investigation of the Test-Retest Reliability of the miniPXI"](https://doi.org/10.1145/3677058). *Proceedings of the ACM on Human-Computer Interaction*. 8 (CHI PLAY). doi:10.1145/3677058.
6. Drachen, A.; Canossa, A.; Sørensen, J. R. M. (2013). ["Gameplay Metrics in Game User Research: Examples from the Trenches"](https://cmps-people.ok.ubc.ca/bowenhui/game/readings/gameAnalyticsCh14.pdf). In Seif El-Nasr, M.; et al. (eds.), *Game Analytics*. Springer. Pages 285–319. doi:10.1007/978-1-4471-4769-5_14.
7. ["Tracking Real-Time User Experience (TRUE): A Comprehensive Instrumentation Solution for Complex Systems"](https://doi.org/10.1145/1357054.1357126). *CHI 2008*. doi:10.1145/1357054.1357126.
8. Parker, Laura. ["The Science of Playtesting"](https://www.gamespot.com/articles/the-science-of-playtesting/1100-6323661/). *GameSpot*. Retrieved December 25, 2026.
9. Medlock, M. C.; Wixon, D.; Terrano, M.; et al. (2002). ["Using the RITE method to improve products; a definition and a case study"](https://www.jpattonassociates.com/wp-content/uploads/2015/04/rite_method.pdf). Microsoft Games Studios.
10. Remo, Chris (August 7, 2008). ["Valve's Faliszek: Playtesters Aren't Idiots, It's You"](https://www.gamedeveloper.com/game-platforms/valve-s-faliszek-playtesters-aren-t-idiots-it-s-you). *Game Developer*. Retrieved December 25, 2026.
11. Cleaver, Dillon (May 30, 2017). ["The Do's and Don'ts of In-House Diary Studies"](https://www.gamedeveloper.com/business/the-do-s-and-don-ts-of-in-house-diary-studies). *Game Developer*. Retrieved December 25, 2026.
12. Gudmundsson, S. F.; Eisen, P.; Poromaa, E.; et al. (2018). ["Human-Like Playtesting with Deep Learning"](https://www.gwern.net/doc/reinforcement-learning/imitation-learning/2018-gudmundsson.pdf). *IEEE Conference on Computational Intelligence and Games 2018*.
