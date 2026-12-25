# Property-based testing

---

**Property-based testing** is a way to test software with many generated inputs instead of a few chosen by hand. The programmer states a rule that must hold for every valid input, called a property, and a tool makes random inputs and looks for one that breaks it. When it finds one, it makes the input simpler step by step, until only the part that causes the failure is left. An early tool of this kind was QuickCheck, for the language Haskell, and later libraries brought the method to Python and Rust.

Some properties only ask whether a result is well formed, and others compare it with a simpler version of the same program. In one study, the second kind found faults much faster. Random inputs can miss rare cases, so chosen examples and past failures remain useful next to the generated ones.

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

Koen Claessen and John Hughes presented QuickCheck in the paper "QuickCheck: a lightweight tool for random testing of Haskell programs". The programmer writes each property as an ordinary function, and the tool calls it with random inputs. Programmers can also define their own makers of test data.[1]

The Hypothesis library brought the method to Python. David MacIver wrote on its website in 2016 that random data and types are not essential parts of the method. In his view, a person does the property-based testing by thinking about how a program should behave, and the computer only does the fuzzing, which means feeding a program with a large amount of varied data.[2] Proptest, a library for Rust, was inspired by Hypothesis.[3]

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

Hughes put eight faults into the tree on purpose. Validity checks alone missed five of the eight. He also counted how many random tests a property needed before it failed. The model-based properties needed about six tests on average, against 56 for metamorphic properties and 77 for postconditions. If time is short, he advises model-based properties together with a validity check.[4]

A rule such as "no height is NaN", where NaN marks a broken number, is a validity check. A generated landscape can pass it and still be wrong.

## Generators

A generator makes the inputs. In Proptest it is called a strategy, and it describes which values are allowed, such as a whole number from 0 to 100. Strategies can be joined to make larger values.[5] The generator needs tests of its own. If it makes an input that should not exist, other properties fail without a fault in the program. Hughes therefore tests the generators and the steps that simplify an input as well.[4]

The spread of the inputs decides what is tested. In Hughes's search tree, a random key was missing from the tree in almost 80 percent of the tests, so much of the work went into keys that had nothing to do with each other. A generator with a smaller range of keys raised the share of tests with a key that was present from about 21 to about 55 percent.[4]

## Smaller failures

A tool of this kind simplifies a failing input, which is called shrinking. QuickCheck searches for a similar, simpler input that still fails. It takes elements out of lists and moves numbers toward zero. Hughes calls this one of the most useful features of the method, because the small examples are usually easy to debug.[4]

QuickCheck shrinks a value by its type alone. Proptest remembers how the value was made, so the smaller value still obeys the limits of the strategy. The price is speed: making complex values can be up to ten times slower than in QuickCheck.[5]

A single seed, the number that starts a random generator, cannot be shrunk in a useful way, because the world of seed 11 is not a smaller form of the world of seed 12. Settings such as the size of the world or the number of rivers can be shrunk.

## Repeating a failure

A random test that fails today may pass tomorrow. Proptest writes the seed of each failed case to a file in the folder `proptest-regressions` and runs those cases first the next time. The guide recommends keeping these files under version control, so that other computers repeat them too. If the strategy changes later, the stored seed may no longer give the input that failed.[6] An ordinary test with the input written out does not have this weakness.

## Limits

Random tests rarely find a fault that needs one exact value. The Proptest book gives an example. The absolute value of a 64-bit number should never be negative, but the calculation fails for the smallest such number, and a random choice among all of them will almost never hit it. The book concludes that chosen test cases are still needed for many problems.[7]

The number of cases is a budget. Proptest runs 256 cases for each test by default, and the variable `PROPTEST_CASES` changes this.[8] A fault that shows in one world out of a hundred is missed by a run of 50 worlds about 60 percent of the time, and by a run of 500 worlds less than one percent of the time.

A test that crashes the program or never ends stops the tool as well. Proptest can run its cases in a separate process with a time limit, which is generally slower but lets it find and shrink such failures too.[9]

## Sequences of actions

Some faults need several steps, such as pick up, drop, save and load. State machine testing generates a list of actions and applies it both to the real program and to a simple model of it. After each action, it checks that the rules still hold and can compare the two. On a failure, the tool first deletes actions from the end of the list and then simplifies those that are left. Proptest offers this in a separate package.[10]

## Tests without a known answer

Metamorphic testing helps when nobody can say what the correct output is. It changes the input in a way that should not matter, or whose effect is known, and compares the two results. Alastair Donaldson and colleagues used it in 2017 on the compilers inside graphics drivers. They changed shaders in ways that should not change the picture and compared the pictures. The method found more than 60 separate faults, and all 17 combinations of graphics card and driver that they tested had some.[11]

## Proptest in Rust

A macro, `proptest!`, takes test functions whose arguments are drawn from strategies.[8] They run with `cargo test`, like other Rust tests.[9] The book notes that the library and its random number generator can use much processor time, and shows how to turn on full optimization for these two packages alone.[12] [[Rust compile times|Background/Rust compile times]] explains such settings. The project describes itself as nearly complete and mostly in passive maintenance.[3]

No special library is needed. MacIver counts the use of a particular tool among the parts that are not essential.[2] By that view, a plain loop over seeds is a property-based test as well, if the check inside it states a rule.

## Use on generated worlds

Rules for a generated world can be sorted into the kinds of Hughes. "Every object stands on ground that can carry it" is a validity check. "A path leads from the start to each cave" can be a postcondition of the step that makes caves. A map that must agree with a slow and simple version of the same calculation is tested against a model.

Other rules compare two worlds, as metamorphic tests do. The same seed can be run on one thread and on eight, or a piece of ground can be made before its neighbor and then after it. In a generator that promises the same world each time, both runs must give the same result. [[Seeded variety that stays good|Background/Seeded variety that stays good]] covers how games keep the results varied and still valid.

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Comparing rendered images|Background/Comparing rendered images]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Checking generated worlds|Background/Checking generated worlds]]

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
11. Donaldson, Alastair F.; Evrard, Hugues; Lascu, Andrei; et al. (2017). ["Automated testing of graphics shader compilers"](https://spiral.imperial.ac.uk/entities/publication/da44dac9-5aa9-4dd7-9107-938350c3816a). *Proceedings of the ACM on Programming Languages*. 1: 1–27. doi:10.1145/3133917.
12. ["Tips and Best Practices"](https://github.com/proptest-rs/proptest/blob/main/book/src/proptest/tips-and-best-practices.md). *Proptest book*. Retrieved December 25, 2026.

*Categories: Software testing | Programming tools*
