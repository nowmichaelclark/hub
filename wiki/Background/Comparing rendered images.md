# Comparing rendered images

---

**Comparing rendered images** is a way to test graphics software: a program draws a known scene, and a tool compares the picture with an approved earlier one, called a reference, a baseline or a golden image. If the two differ too much, the test fails and a person looks at the pair. The method finds faults that no check of the data can see, such as a missing texture, a hole in a mesh or a shadow in the wrong place.

The hard part is to choose what counts as different. An exact comparison fails on harmless changes in a few pixels, while a loose one lets real faults pass. An average over the whole picture hides a small but serious change, so tools also look at single regions. Newer measures try to predict what a person would notice. The scene itself has to be repeatable, with a fixed camera, a fixed random seed and fixed time, or every run differs.

**Contents**

- 1 Workflow
- 2 Repeatable pictures
- 3 Measures
  - 3.1 Exact comparison
  - 3.2 Pixel differences
  - 3.3 Structural similarity
  - 3.4 FLIP
- 4 Limits and regions
- 5 Reference sets
- 6 Checks without a reference
- 7 See also
- 8 References

## Workflow

A test of this kind has four steps. It draws the scene, compares the picture with the reference, shows a person each pair that failed, and stores the person's decision. The third step is the reason why the tools show pictures and not only numbers. The screenshot tool in Unreal Engine shows the reference, the new picture and a picture of the difference side by side, with a slider that blends the first two.[1]

Skia, the drawing library in Chrome and Android, uses a web service called Gold for this. Each change to Skia produces more than 500,000 pictures over many systems. Pictures that nobody has judged yet are listed with the change that is likely to have caused them, and a person marks each one as positive or negative.[2]

## Repeatable pictures

Unreal's tool can turn off the effects that add noise from frame to frame: anti-aliasing, motion blur, screen-space reflections, automatic exposure and contact shadows. Even so, its default tolerance is low rather than zero, because temporal anti-aliasing changes the pixels a little each time.[1]

Particles, wind, water and animation need a fixed clock and a fixed seed. Godot can run with a fixed number of frames per second that is not tied to real time.[3] Work on other threads is another source of change, since a mesh that arrives one frame later is missing from the picture. A test should wait until all loading has ended, and not for a set number of seconds.

The graphics driver matters as well. The Vulkan standard promises the same pixels only for the same driver, and says of itself that it is not pixel exact between drivers.[4] A reference from a graphics card and a new picture from a [[software Vulkan driver|Background/Software Vulkan drivers]] therefore differ even when nothing is wrong.

## Measures

### Exact comparison

The strictest test asks whether the two files hold the same pixels, which a checksum answers at once. The Chrome browser's graphics tests work in this way with Gold, but they allow several approved pictures for one test. If a test gives a few versions that look the same, each of them is approved. The guide calls this simpler and less open to error than a fuzzy comparison, which can let a wrong picture pass.[5]

### Pixel differences

The simplest measure of size takes the difference of each pixel, squares it, averages the squares over the picture and takes the root. This is the root mean square error. A result of zero means that the pictures are the same. It is quick and easy to explain, but it treats all pixels alike and knows nothing about sight.

Its weak point is the average. If one percent of the pixels change from black to white and the rest stay the same, the average of the squares is 0.01 and the error is 0.1 on a scale from 0 to 1. A change of 0.1 in every pixel, such as a slightly brighter sky, gives the same number. A missing character far away can score lower than a cloud that moved.

Pictures are often made smaller before the comparison. This removes noise of single pixels and small shifts of edges. It also removes thin lines and small holes, so the size sets the smallest fault that the test can find.

### Structural similarity

Zhou Wang, Alan Bovik, Hamid Sheikh and Eero Simoncelli proposed another measure in 2004, the structural similarity index, or SSIM. Older methods measure how visible the errors are. SSIM starts from the idea that human sight is made to find structure, and it measures how much structure was lost. The authors tested it on pictures damaged by JPEG and JPEG 2000 compression against the judgment of people.[6] It was made for such damage, and not for renderings.

### FLIP

FLIP was made for renderings, by researchers at NVIDIA and three universities, and was published in 2020. It builds a map of the differences that a person would notice when switching back and forth between the two pictures in the same place. In the authors' own comparison and user study, it did better than a range of other measures.[7] The tool is open source under a BSD license and runs from the command line or from Python and C++. It writes the map as a picture.[8]

FLIP itself is not exact between systems. Its authors note that the Python version gives slightly different maps on different operating systems, while the averages agree to six decimal places.[9]

## Limits and regions

A limit has to lie between the noise of an unchanged scene and the smallest fault that matters. It can be found by measurement: the same scene is drawn several times with no change, and then with a known fault added. Scenes with moving water need a wider limit than a bare wall, so one limit for each kind of view works better than one for all.

Unreal uses two limits at once. The global error is the total for the whole picture, and the local error looks at small regions, so that a concentrated change does not disappear in the average.[1] The tolerance can also be set for each color channel and for very dark and very bright pixels.[1]

## Reference sets

References grow old. Each wanted change of the look makes some of them wrong, and each must then be approved again. Unreal keeps a separate set for each platform, graphics interface and shader level, and can store alternatives when more than one picture is correct.[1] Gold keeps its references outside the code repository but in step with its history, and it lets a person switch off a test for a short time while new references are approved.[2]

A picture should be approved only by someone who has looked at it. If the references are replaced automatically after each change, the test compares the program with its own mistakes.

## Checks without a reference

Some faults can be found in a single picture. If the sky is drawn in a color that nothing else uses, such as pure magenta, then any pixel of that color in a closed cave is a hole in the walls. Very bright or very dark averages point to broken light. Two frames of a still scene that differ point to flicker. Such checks need no approved picture, so they work in worlds that are generated from any seed, where no reference can exist for each place.

They also stay valid when the look changes on purpose.

A second way is to draw the same scene twice with a change that should not matter, and to compare the two pictures with each other. Researchers at Imperial College London found more than 60 faults in graphics drivers in this way.[10] [[Property-based testing|Background/Property-based testing]] describes the idea.

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Shadow maps|Background/Shadow maps]]

## References

1. ["Screenshot Comparison Tool"](https://dev.epicgames.com/documentation/en-us/unreal-engine/screenshot-comparison-tool-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 25, 2026.
2. ["Skia Gold"](https://skia.org/docs/dev/testing/skiagold/). *Skia documentation*. Google. Retrieved December 25, 2026.
3. ["Command line tutorial"](https://docs.godotengine.org/en/stable/tutorials/editor/command_line_tutorial.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
4. ["Invariance"](https://docs.vulkan.org/spec/latest/appendices/invariance.html). *Vulkan Specification*. Khronos Group. Retrieved December 25, 2026.
5. ["GPU Pixel Testing With Gold"](https://chromium.googlesource.com/chromium/src/+/2b15682c97f9b6f1a812d0c39044f29943b83ac1/docs/gpu/gpu_pixel_testing_with_gold.md). *Chromium documentation*. Google. Retrieved December 25, 2026. An older version of the page.
6. Wang, Zhou; Bovik, Alan C.; Sheikh, Hamid R.; et al. (2004). ["Image Quality Assessment: From Error Visibility to Structural Similarity"](https://ece.uwaterloo.ca/~z70wang/publications/ssim.html). *IEEE Transactions on Image Processing*. 13 (4).
7. ["FLIP: A Difference Evaluator for Alternating Images"](https://research.nvidia.com/publication/2020-07_FLIP). *NVIDIA Research*. July 13, 2020. Retrieved December 25, 2026.
8. ["README"](https://github.com/NVlabs/flip/blob/main/README.md). *FLIP*. GitHub. Retrieved December 25, 2026.
9. ["A note about precision"](https://github.com/NVlabs/flip/blob/main/misc/precision.md). *FLIP*. GitHub. Retrieved December 25, 2026.
10. Donaldson, Alastair F.; Evrard, Hugues; Lascu, Andrei; et al. (2017). ["Automated testing of graphics shader compilers"](https://spiral.imperial.ac.uk/entities/publication/da44dac9-5aa9-4dd7-9107-938350c3816a). *Proceedings of the ACM on Programming Languages*. 1 (OOPSLA): 1–27.

*Categories: Software testing | Computer graphics | Image processing*
