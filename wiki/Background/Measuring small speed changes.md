# Measuring small speed changes

---

In computing, **measuring small speed changes** is the task of telling whether a change to a program made it faster or slower when the difference is about as large as the normal variation between two runs. A single run before and a single run after cannot answer that question.

The variation has many causes. Other programs take processor time, laptops slow down as they get warm, graphics processors change their clock speed with the load, and even details of the test setup that look harmless can matter. Good methods do not remove the noise. They repeat the runs, mix the two versions in time, and report how far the repeats lie apart next to the result.

*Common mistakes and their cures*

| Mistake | Cure |
|---|---|
| All old runs first, then all new ones | Take turns: old, new, old, new |
| One run of each | Several runs, with their spread |
| A mean with one very slow run in it | The minimum |
| A changed setting in a running program | A new process for each setting |
| Two changes at once | One change for each comparison |

**Contents**

- 1 Sources of noise
- 2 Order of the runs
- 3 Which number to report
- 4 Graphics processors
- 5 Tests in the cloud
- 6 Tools
- 7 See also
- 8 References

## Sources of noise

Todd Mytkowicz and three co-authors showed in 2009 that changes to a test setup that look harmless can lead to wrong conclusions. They called the effect measurement bias. They found it on all three processor designs and with both compilers that they tried, in the C programs of a standard benchmark set. They reviewed 133 research papers, and none of those with experimental results dealt with it properly.[1] In one test they changed only the size of the environment variables, the settings that a shell hands to a program. The benchmark perlbench then ran between 9 percent slower and 7 percent faster with the compiler's highest optimization level than with the one below it. The order in which the object files were linked had an effect of the same size.[1] They describe two methods against the bias. Causal analysis detects it, and a random choice of setups avoids it. Over 484 setups, the average gain of the higher level for perlbench was 0.7 percent, known to within 0.3 percent.[1]

Noise appears at several levels. The repeats inside one run of a program differ, separate runs differ, and separate builds can differ again. In one Java benchmark that Tomas Kalibera and Richard Jones measured, the repeats inside a run varied by 3.3 percent and separate runs by 30.3 percent.[2] A test that repeats only the inner loop can therefore look very exact and still be wrong for the next start of the program.

The method that they published in 2013 starts with a trial of about 20 to 30 repeats at each level. The variation found there, together with the time that each repeat costs, tells how many are needed at each level from then on.[2]

## Order of the runs

A computer changes over minutes and hours. A laptop warms up, a background job starts, a battery runs down. If all runs of the old version come first, such a change looks like an effect of the new version. Taking turns spreads it over both. A run of the unchanged version before each changed one also shows the drift directly, because the unchanged runs should all agree.

For the same reason, a number from last month is not a fair baseline. The old version has to be measured again in the same session. The first run of a series is often slower, since files are not yet in memory and shaders are not yet compiled, so it is left out or counted separately.

## Which number to report

Timing errors go mostly in one direction. Jiahao Chen, Jarrett Revels and Alan Edelman of MIT model outside influences as delays, which make a program slower and never faster. They found that repeated timings often do not follow a normal distribution and are not always independent of each other. For their purpose, a comparison of versions of the same code, they recommend the minimum, because rare slow runs distort the mean, and the median can jump from one measurement to the next.[3]

The minimum has a limit in games. It describes the best frame, while players notice the worst ones. A change that shortens the normal frame but adds a pause every few seconds has a better minimum and a worse feel. The time of the slowest one percent of frames and a list of the longest frames belong next to it, as [[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]] explains.

A result is complete only with its spread. Kalibera and Jones ask for a sentence that gives the size of the change and its uncertainty, such as faster by 5.5 percent, give or take 2.5 percent, with 95 percent confidence. Of 90 papers with such measurements that they looked at, 71 gave no measure of the variation at all.[2] "Faster by 0.3 milliseconds, repeats within 0.5" says that nothing was shown. More repeats, a longer test or a scene that uses the changed part more heavily can then make the effect larger than the noise.

## Graphics processors

Ryan Prescott of NVIDIA writes that most modern processors change their clock rates while a program runs, which makes comparisons harder. For measurements he recommends locking the core and memory clocks of the graphics card with the tool `nvidia-smi` and unlocking them afterwards. The Direct3D function `SetStablePowerState` alone is not enough, because it does not lock the memory clock.[4]

Integrated graphics processors share memory and a power budget with the main processor, so work on the processor side can change the graphics time. Godot's class reference describes another trap: when the graphics processor has little to do, it lowers its clock speeds, and the reported time can rise although the work is the same.[5] A test with a frame rate limit can therefore show a larger number for a lighter scene. Turning off the limit and V-Sync during a test keeps the graphics processor busier. [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]] describes how to read these times.

Savings on a graphics processor need not add up. If a frame has a fixed cost for each covered pixel, two changes that each save time alone can save little more together. Each combination that will be used has to be measured itself.

## Tests in the cloud

A rented machine may share its hardware with others, so its absolute times mean little. Comparisons within one session can still work for processor code, if the two versions take turns and the difference is large. Counts are better where they exist. The number of triangles, draw calls, memory allocations or processed cells does not depend on the load of the machine, and a test can put a fixed limit on it.

A [[software renderer|Background/Software Vulkan drivers]] in the cloud can show that a picture is right, but its times say nothing about a real graphics card, because the main processor does all the work.

## Tools

Criterion is a benchmark library for Rust that automates much of this. It warms up the code with growing numbers of rounds, takes many samples, and warns of outliers without removing them. It compares the new samples with those of the last run by drawing many random subsets from both. Changes below a noise threshold, such as one percent, are ignored.[6] It compares with a run from another time, however, so a slow drift of the computer can still show as a change.

For a whole game, a script can start the program with one setting for each run, take turns with the unchanged version, and write one line for each setting with the mean difference and the spread. Settings that are given on the command line make this possible without a new build.

## See also

- [[Fast processor code in Rust|Background/Fast processor code in Rust]]
- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]
- [[Comparing rendered images|Background/Comparing rendered images]]

## References

1. Mytkowicz, Todd; Diwan, Amer; Hauswirth, Matthias; et al. (March 2009). ["Producing Wrong Data Without Doing Anything Obviously Wrong!"](https://huang.isis.vanderbilt.edu/cs8395/readings/producing-wrong-data.pdf). *ASPLOS '09*. ACM. Copy at Vanderbilt University. Retrieved December 26, 2026.
2. Kalibera, T.; Jones, R. (June 2013). ["Rigorous Benchmarking in Reasonable Time"](https://kar.kent.ac.uk/id/document/3127886). *International Symposium on Memory Management*. ACM. Copy at the University of Kent. Retrieved December 26, 2026.
3. Chen, Jiahao; Revels, Jarrett; Edelman, Alan. ["Robust benchmarking in noisy environments"](https://math.mit.edu/~edelman/publications/robust_benchmarking.pdf). MIT. Retrieved December 26, 2026.
4. Prescott, Ryan (June 28, 2022). ["Advanced API Performance: SetStablePowerState"](https://developer.nvidia.com/blog/advanced-api-performance-setstablepowerstate). *NVIDIA Technical Blog*. Retrieved December 26, 2026.
5. ["RenderingServer.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/RenderingServer.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
6. ["Analysis Process"](https://bheisler.github.io/criterion.rs/book/analysis.html). *Criterion.rs Documentation*. Retrieved December 26, 2026.
