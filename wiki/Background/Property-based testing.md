# Property-based testing

---

**Property-based testing** is a way to test software with many generated inputs instead of a few chosen by hand. The programmer states a rule that must hold for every valid input, called a property, and a tool makes random inputs and looks for one that breaks it. When it finds one, it usually makes the input smaller step by step, until only the part that causes the failure is left. The idea became known through QuickCheck, a tool for the language Haskell, and most programming languages now have a version of it.

The method suits code whose right answer is hard to write down but easy to check. A generated game world is an example: nobody can list the correct map for each seed, but every map must have a start point on dry ground and rivers that run downhill. The hard part is to find properties that are strong enough. Random inputs also miss rare cases, so chosen examples and past failures remain useful next to the generated ones.

**Contents**

- 1 History
- 2 Kinds of property
- 3 Generators
- 4 Smaller failures
- 5 Repeating a failure
- 6 Limits
- 7 Sequences of actions
- 8 Tests without a known answer
- 9 Proptest in Rust
- 10 Use on generated worlds
- 11 See also
- 12 References

## History

Koen Claessen and John Hughes presented QuickCheck in the paper "QuickCheck: a lightweight tool for random testing of Haskell programs". The programmer writes each property as an ordinary function, and the tool calls it with random inputs. The paper also describes a small language for programs that make their own test data.[1]

The Hypothesis library brought the method to Python. Its author, David MacIver, wrote in 2016 that random data and types are not the essential part. In his view, a person does the property-based testing by thinking about how a program should behave, and the computer only does the fuzzing, which means feeding a program with many varied inputs.[2] Proptest, a library for Rust, follows Hypothesis.[3]

## Kinds of property

In a tutorial from 2020, John Hughes sorts properties into five kinds, with a search tree as the example.[4]

*Kinds of property, after Hughes.[4]*

| Kind | Question |
|---|---|
| Validity | Is the result well formed? |
| Postcondition | Does the result of one call show what the call should have done? |
| Metamorphic | Do the results of two related calls fit together? |
| Inductive | Does the result fit the result for a smaller input? |
| Model-based | Does the result agree with a simpler version of the same thing? |

Hughes put eight faults into the tree on purpose and counted how many tests each kind needed to find them. Validity checks alone missed five of the eight. The model-based properties were the strongest and needed about six tests on average, against about 56 for metamorphic properties and 77 for postconditions. If time is short, he advises model-based properties together with a validity check.[4]

The result matters for tests that only look for broken output. A rule such as "no height is NaN" is a validity check. It is cheap and worth having, but a world can pass it and still be wrong.

## Generators

A generator makes the inputs. In Proptest it is called a strategy, and it describes which values are allowed, such as a number from 0 to 100 or a list of up to ten such numbers. Strategies can be joined to make larger values.[3][5] The generator needs tests of its own. If it makes an input that should not exist, properties fail for no reason, and Hughes therefore tests the generators and the steps that shrink an input as well.[4]

The spread of the inputs decides what is found. Values at the ends of a range break code more often than values in the middle, so a test of a program with many settings gains from cases in which one setting stands at its lowest or highest value.

## Smaller failures

A failure in a large random input is hard to read. Shrinking removes parts of the input and tests again, and keeps each step that still fails.[3] QuickCheck shrinks a value by its type alone. Proptest remembers how the value was made, so the smaller value still obeys the limits of the strategy. The price is speed: making complex values can be up to ten times slower than in QuickCheck.[5]

A single seed cannot be shrunk, because the world of seed 11 is not a smaller form of the world of seed 12. A test that wants smaller failures must generate the settings of the world, such as its size or the number of rivers, and not only the seed.

## Repeating a failure

A random test that fails today may pass tomorrow. Proptest writes the seed of each failed case to a file in the folder `proptest-regressions` and runs those cases first the next time. The guide recommends keeping these files under version control, so that other computers repeat them too. The seed gives the same input only while the strategy stays the same.[6] A failure that matters should therefore also become an ordinary test with its input written out.

## Limits

Random tests rarely find a fault that needs one exact value. The Proptest book gives an example: the absolute value of the smallest 64-bit number is a known error, but a random choice among all such numbers will almost never hit it. The book concludes that chosen test cases are still needed.[7]

The number of cases is a budget. Proptest runs 256 cases for each test by default, and the variable `PROPTEST_CASES` changes this.[8] A fault that shows in one world out of a hundred is missed by a run of 50 worlds about 60 percent of the time, and by a run of 500 worlds less than one percent of the time. A short run for each change and a long one each night share the work.

A test that crashes the program or never ends stops the tool as well. Proptest can run each case in a process of its own with a time limit, which is slower but keeps the search alive.[9]

## Sequences of actions

Some faults need several steps: pick up, drop, save, load. State machine testing generates a list of actions and applies it both to the real program and to a simple model of it, and checks after each action that the two agree. On a failure, the tool deletes actions from the list until the shortest list that still fails remains. Proptest offers this in a separate package.[10] In a game, a bot that presses random buttons is a loose form of the same idea, with rules such as "the player never falls through the ground" in place of the model.

## Tests without a known answer

Metamorphic testing avoids the need for a correct answer. It changes the input in a way that should not matter, or whose effect is known, and compares the two results. Alastair Donaldson and colleagues used it in 2017 on the compilers inside graphics drivers. They changed shaders in ways that must not change the picture and compared the pictures. The method found more than 60 separate faults and at least one on each of the 17 combinations of graphics card and driver that they tested.[11]

Generated worlds offer many such pairs. The same seed on one thread and on eight threads must give the same world. A piece of ground must be the same whether its neighbor was made first or last. A small change of one setting should move a few things and not all of them.

## Proptest in Rust

Proptest tests sit among the ordinary tests and run with `cargo test`. A macro, `proptest!`, takes a function whose arguments are drawn from strategies.[3] The book notes that the library and its random number generator can be slow in an unoptimized build, and shows how to optimize these two packages alone.[12] [[Rust compile times|Background/Rust compile times]] explains such settings. The project describes itself as nearly complete and mostly in passive maintenance.[3]

A simple loop over seeds is a property-based test as well, if the check inside it states a rule. It needs no library. What a library adds is the smaller failing input, the stored failures and the control of time.

## Use on generated worlds

Rules for a generated world fall into the kinds above. Every object stands on ground that can carry it, which is a validity check. A path exists from the start to each cave, which is a postcondition of the cave step. The map agrees with a slow and simple version of the same calculation, which is a model.

Two habits keep such tests useful. A rule reports the seed and the place, so that a person can go there. A rule that finds a fault in most worlds needs a limit or a list of known cases, because a test that always fails is soon ignored. [[Seeded variety that stays good|Background/Seeded variety that stays good]] covers how games keep the results varied and still valid.

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Comparing rendered images|Background/Comparing rendered images]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Deterministic replays|Background/Deterministic replays]]

## References

1. Claessen, Koen; Hughes, John (2011). ["QuickCheck: a lightweight tool for random testing of Haskell programs"](https://research.chalmers.se/en/publication/155860). *ACM SIGPLAN Notices*. 46 (4): 53–64. doi:10.1145/1988042.1988046.
2. MacIver, David R. (May 14, 2016). ["What is Property Based Testing?"](https://hypothesis.works/articles/what-is-property-based-testing/). *Hypothesis*. Retrieved December 25, 2026.
3. ["Introduction"](https://github.com/proptest-rs/proptest/blob/main/book/src/intro.md). *Proptest book*. Retrieved December 25, 2026.
4. Hughes, John (2020). ["How to Specify It! A Guide to Writing Properties of Pure Functions"](https://research.chalmers.se/publication/517894/file/517894_Fulltext.pdf). Chalmers University of Technology. Retrieved December 25, 2026.
5. ["Differences between QuickCheck and Proptest"](https://github.com/proptest-rs/proptest/blob/main/book/src/proptest/vs-quickcheck.md). *Proptest book*. Retrieved December 25, 2026.
6. ["Failure Persistence"](https://github.com/proptest-rs/proptest/blob/main/book/src/proptest/failure-persistence.md). *Proptest book*. Retrieved December 25, 2026.
7. ["Limitations of Property Testing"](https://github.com/proptest-rs/proptest/blob/main/book/src/proptest/limitations.md). *Proptest book*. Retrieved December 25, 2026.
8. ["Configuring the number of tests cases required"](https://github.com/proptest-rs/proptest/blob/main/book/src/proptest/tutorial/config.md). *Proptest book*. Retrieved December 25, 2026.
9. ["Forking and Timeouts"](https://github.com/proptest-rs/proptest/blob/main/book/src/proptest/forking.md). *Proptest book*. Retrieved December 25, 2026.
10. ["State Machine testing"](https://github.com/proptest-rs/proptest/blob/main/book/src/proptest/state-machine.md). *Proptest book*. Retrieved December 25, 2026.
11. Donaldson, Alastair F.; Evrard, Hugues; Lascu, Andrei; et al. (2017). ["Automated testing of graphics shader compilers"](https://spiral.imperial.ac.uk/entities/publication/da44dac9-5aa9-4dd7-9107-938350c3816a). *Proceedings of the ACM on Programming Languages*. 1 (OOPSLA): 1–27.
12. ["Tips and Best Practices"](https://github.com/proptest-rs/proptest/blob/main/book/src/proptest/tips-and-best-practices.md). *Proptest book*. Retrieved December 25, 2026.

*Categories: Software testing | Programming tools*
