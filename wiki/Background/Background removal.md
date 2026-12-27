# Background removal

---

**Background removal**, in image editing and computer vision, is the work of separating a subject from the rest of a photo, so that the subject can be shown on another background. It has two related forms. Segmentation decides which pixels belong to the object. Matting goes further and estimates, for each pixel at the edge, how much of it the object covers, which matters for soft edges such as hair and fur.

The problem began in film, where a matte was a strip of film that blocked out part of the picture, and blue screen work separated actors from a colored backing. Digital compositing added an alpha channel beside the color channels, and research showed that pulling a matte from a single picture has no unique answer without extra input, such as a trimap or brush strokes. Since 2020, deep neural networks such as U2-Net, IS-Net and BiRefNet have been trained to find whole objects in photos, down to their fine structures. Even with a good mask, the old background can show through in a light or dark fringe at soft edges, so editors offer a separate step that estimates the true color of the foreground.

**Contents**

- 1 Principles
  - 1.1 Alpha and compositing
  - 1.2 Trimaps and scribbles
- 2 History
- 3 Deep segmentation models
- 4 Fringes and foreground color
- 5 Running models on a processor
- 6 See also
- 7 References

## Principles

### Alpha and compositing

An alpha value is a number from 0 to 1 that goes with each pixel. In computer graphics it is the share of the pixel that an object covers, and in imaging it is the opacity of the sample.[1] A pixel with an alpha of 0 is fully transparent, and its color does not matter.[1]

Matting assumes that the color of each pixel, `I`, is a blend of a foreground color, `F`, and a background color, `B`, weighted by alpha: `I = alpha × F + (1 - alpha) × B`. A cutout program must find alpha, and ideally `F` too, from `I` alone. That is a badly underconstrained problem, so a good matte needs some input from the user.[2]

### Trimaps and scribbles

The usual input is a trimap, a rough map, often drawn by hand, that splits the picture into certain foreground, certain background, and an unknown band where the method must work out alpha. Anat Levin, Dani Lischinski and Yair Weiss also accepted sparse scribbles, brush strokes that mark some pixels as background and others as foreground. Their 2008 method found the matte in closed form, from a large sparse matrix that they named the matting Laplacian.[2]

## History

A matte was first a separate strip of black and white film, clear in some places and opaque in others, used to combine two pictures. Blue screen matting, in which a subject is filmed in front of an even blue backing, had been used in film and video for many years, and Alvy Ray Smith and James Blinn credit Petro Vlahos with defining the problem and inventing its solutions, first for film and then for video. A known side effect is blue spill, blue light from the screen that reflects onto the subject.[3]

In 1984, Thomas Porter and Tom Duff argued for pictures with four channels, in which a matte channel is computed and stored together with the red, green and blue channels.[4] Their paper appeared in the SIGGRAPH proceedings, *Computer Graphics*, volume 18.[1]

In 1996, Smith and Blinn showed that matting is underspecified even against a single backing color, with infinitely many solutions.[3] The abstract of their paper states that constant-color matting, as generally practiced, cannot be solved.[5] Their triangulation matting removes the ambiguity by filming the same subject in front of two different shades of the backing.[3]

## Deep segmentation models

U2-Net, by Xuebin Qin and colleagues, is a deep network for salient object detection, the task of finding the most noticeable object in a picture. It was published in *Pattern Recognition* in 2020.[6] Its official code is under the Apache 2.0 license, with a full model of 176.3 MB and a small one of 4.7 MB, and the project says that the image editor Pixelmator Pro uses it as one of its background removal models.[7]

In 2022, Qin and colleagues defined dichotomous image segmentation (DIS), the task of cutting out objects from natural photos with very high accuracy. Their DIS5K dataset has 5,470 pictures of 2K, 4K or larger, in 225 categories, and they offered a baseline network, IS-Net, which uses U2-Net as its segmentation part because of its skill with fine structures. U2-Net had been designed for small pictures of 320 by 320 pixels.[8]

BiRefNet, by Peng Zheng and colleagues, is a bilateral reference framework for high-resolution DIS, published in *CAAI Artificial Intelligence Research* in 2024. Its localization module finds the object from the meaning of the whole picture, and its reconstruction module uses the bilateral reference to rebuild the result.[9] Its official code is under the MIT license and offers ONNX files converted from its trained weights, with an input of 1,024 by 1,024 pixels by default.[10] The model card on Hugging Face also gives the MIT license and says that the model was trained on the DIS training set.[11]

BRIA's RMBG-2.0 is built on the BiRefNet design, with BRIA's own dataset and training.[12] Its model card says that it was trained on more than 15,000 high-resolution pictures labeled by hand, and that it is released under CC BY-NC 4.0, for non-commercial use only, with commercial use under an agreement with BRIA.[13]

## Fringes and foreground color

A cutout that keeps the original pixel colors at a soft edge also keeps some of the old background in them, because those pixels are blends of foreground and background.[2] Adobe's Photoshop help calls this a fringe of unwanted color at a soft selection edge. Its Select and Mask workspace has a Refine Edge Brush for soft edges such as hair or fur, and a Decontaminate Colors option with an Amount slider to remove the fringe.[14]

Foreground estimation is the step that finds `F` for each pixel once alpha is known. Germer, Uelwer, Conrad and Harmeling presented a fast multi-level method for it at the International Conference on Pattern Recognition in 2020, which matched the best earlier results with less time and memory.[15]

## Running models on a processor

ONNX (Open Neural Network Exchange) is a format that describes a model as a computation graph with built-in operators, so that models can move between machine learning tools.[16] ONNX Runtime runs such models on many kinds of hardware and operating systems, including models trained in PyTorch, TensorFlow and other tools.[17] It passes work to execution providers for different hardware, and has a default provider for the processor. Providers are tried in order of priority, so a step runs on a graphics card when it can and on the processor otherwise.[18]

## See also

- [[Cutout animation|Background/Cutout animation]]
- [[Picture licenses|Background/Picture licenses]]
- [[Animating a drawn figure by program|Background/Animating a drawn figure by program]]

## References

1. Smith, Alvy Ray (August 15, 1995). ["Image Compositing Fundamentals"](https://www.cs.princeton.edu/courses/archive/spr08/cos426/papers/Smith95a.pdf). *Microsoft Technical Memo 4*. Retrieved December 11, 2026.
2. Levin, A.; Lischinski, D.; Weiss, Y. (2008). ["A Closed-Form Solution to Natural Image Matting"](https://webee.technion.ac.il/people/anat.levin/papers/Matting-Levin-Lischinski-Weiss-PAMI.pdf). *IEEE Transactions on Pattern Analysis and Machine Intelligence*. 30 (2). Retrieved December 11, 2026.
3. Smith, A. R.; Blinn, J. F. (1996). ["Blue Screen Matting"](https://www.alvyray.com/Papers/CG/blusig96.pdf). *SIGGRAPH 96 Conference Proceedings*. 259–268. Retrieved December 11, 2026.
4. ["Compositing digital images"](https://history.siggraph.org/?p=107468). *ACM SIGGRAPH History Archives*. Retrieved December 11, 2026.
5. ["Blue screen matting"](https://history.siggraph.org/?p=117003). *ACM SIGGRAPH History Archives*. Retrieved December 11, 2026.
6. Qin, X.; Zhang, Z.; Huang, C.; et al. (2020). ["U2-Net: Going deeper with nested U-structure for salient object detection"](https://eld.bl.uk/catalog/100103996073_0x000001). *Pattern Recognition*. 106. doi:10.1016/j.patcog.2020.107404. Retrieved December 11, 2026.
7. ["U-2-Net"](https://github.com/xuebinqin/U-2-Net). *GitHub*. Retrieved December 11, 2026.
8. Qin, X.; Dai, H.; Hu, X.; et al. (2022). ["Highly Accurate Dichotomous Image Segmentation"](https://www.ecva.net/papers/eccv_2022/papers_ECCV/papers/136780036.pdf). *European Conference on Computer Vision 2022*. Retrieved December 11, 2026.
9. Zheng, P.; Gao, D.; Fan, D.-P.; et al. (2024). ["Bilateral Reference for High-Resolution Dichotomous Image Segmentation"](https://www.sciopen.com/article/10.26599/AIR.2024.9150038). *CAAI Artificial Intelligence Research*. 3. doi:10.26599/AIR.2024.9150038. Retrieved December 11, 2026.
10. ["BiRefNet"](https://github.com/ZhengPeng7/BiRefNet). *GitHub*. Retrieved December 11, 2026.
11. ["ZhengPeng7/BiRefNet"](https://huggingface.co/ZhengPeng7/BiRefNet). *Hugging Face*. Retrieved December 11, 2026.
12. ["RMBG-2.0"](https://github.com/Bria-AI/RMBG-2.0). *GitHub*. Retrieved December 11, 2026.
13. ["briaai/RMBG-2.0"](https://huggingface.co/briaai/rmbg-2.0). *Hugging Face*. Retrieved December 11, 2026.
14. ["How to make precise selections in Select and Mask"](https://helpx.adobe.com/ph_fil/photoshop/how-to/make-precise-selections-in-select-mask.html). *Adobe Help Center*. Retrieved December 11, 2026.
15. ["Fast Multi-Level Foreground Estimation"](https://dbs.cs.uni-duesseldorf.de/publikationen.php?pubid=386). *Heinrich Heine University Düsseldorf, Database and Information Systems*. Retrieved December 11, 2026.
16. ["About"](https://onnx.ai/about.html). *ONNX*. Retrieved December 11, 2026.
17. ["ONNX Runtime"](https://onnxruntime.ai/docs/). *ONNX Runtime documentation*. Retrieved December 11, 2026.
18. ["ONNX Runtime Execution Providers"](https://onnxruntime.ai/docs/execution-providers/). *ONNX Runtime documentation*. Retrieved December 11, 2026.
