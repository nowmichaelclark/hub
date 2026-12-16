# Recording gameplay to video

---

**Recording gameplay to video** is how a game lets players save and share what happened on screen, as a video file or an animated picture. In the browser, a game can turn its canvas into a stream and record it with MediaRecorder, or encode each frame itself with WebCodecs. GIF is the oldest format for short animated clips, but modern video formats are much smaller. A game whose simulation is deterministic has a further choice: it saves only the inputs, and makes the video later by playing the match again.

**Contents**

- 1 Recording a canvas in the browser
- 2 Encoding frame by frame with WebCodecs
- 3 GIF and video formats
- 4 Video from deterministic replays
- 5 See also
- 6 References

## Recording a canvas in the browser

A canvas has a captureStream() method that returns a MediaStream with a video track of the canvas's contents.[1] The method takes an optional frame rate; with a rate of zero, the browser captures a new frame only when the program calls requestFrame(), so the game decides exactly which frames go into the video.[1] Capturing a canvas that is not "origin-clean" throws a SecurityError.[1]

MediaRecorder records a MediaStream into a file in a container format, such as video/webm or video/mp4.[2] Browsers do not all support the same formats, so a program asks MediaRecorder.isTypeSupported() before it starts and reads the mimeType property to learn what it got.[2] The recorded data arrives in Blob chunks through the dataavailable event, once every timeslice milliseconds if the program passes a timeslice.[2]

## Encoding frame by frame with WebCodecs

WebCodecs gives a program direct access to the browser's audio and video encoders and decoders, which can use the hardware.[3] A program makes a VideoFrame from each picture and passes it to a VideoEncoder, which returns EncodedVideoChunk objects.[3] This gives more control than MediaRecorder, but WebCodecs does not put the chunks into a container file; MDN points to a library such as Mediabunny for that step.[3] The W3C specification defines interfaces to existing codecs and does not require any codec, so each browser may support a different set.[4] In November 2026 the specification was still a W3C Working Draft.[4]

## GIF and video formats

CompuServe introduced GIF in 1987, and the 89a version can hold several images in one file, which is how GIF animations work.[5] A GIF frame has at most 256 colors, compressed without loss by LZW.[5][6] web.dev says that GIF is still common for animation, but that modern video formats are "far more efficient—and accessible" for the same job.[6]

## Video from deterministic replays

A replay can store the player's inputs instead of every frame. Patrick Dickinson described this in 2001: the game saves its starting state and the inputs, each tagged with the update in which it happened, and then runs the same updates again.[7] For this to work, the game state must update at a fixed rate, the game must use its own random number generator and save its state, and the arithmetic must give the same results on every machine, which led him to fixed-point numbers.[7] The stored data is much smaller than a recording of positions, and the same inputs can reproduce a rare bug on another machine.[7]

Photon's Quantum engine calls its replays "re-runs of the game simulation".[8] A replay needs the same game build, the same assets and configuration, and the input history; checksums, if recorded, show whether the playback still matches the original.[8] Because a replay runs the game again, the video can be rendered after the match, with a canvas that captures one frame for each update through requestFrame().[1][8]

## See also

- [[Machinima|Background/Machinima]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Fixed-point arithmetic|Background/Fixed-point arithmetic]]
- [[Seeded randomness|Background/Seeded randomness]]

## References

1. ["HTMLCanvasElement: captureStream() method"](https://developer.mozilla.org/en-US/docs/Web/API/HTMLCanvasElement/captureStream). *MDN Web Docs*. Retrieved December 15, 2026.
2. ["MediaRecorder"](https://developer.mozilla.org/en-US/docs/Web/API/MediaRecorder). *MDN Web Docs*. Retrieved December 15, 2026.
3. ["WebCodecs API"](https://developer.mozilla.org/en-US/docs/Web/API/WebCodecs_API). *MDN Web Docs*. Retrieved December 15, 2026.
4. ["WebCodecs"](https://www.w3.org/TR/webcodecs/) (Working Draft, November 19, 2026). *W3C*. Retrieved December 15, 2026.
5. ["GIF Graphics Interchange Format, Version 89a"](https://www.loc.gov/preservation/digital/formats/fdd/fdd000133.shtml). *Sustainability of Digital Formats*. Library of Congress. Retrieved December 15, 2026.
6. ["Image formats: GIF"](https://web.dev/learn/images/gif). *web.dev*. February 1, 2023. Retrieved December 15, 2026.
7. Dickinson, Patrick (July 13, 2001). ["Instant Replay: Building a Game Engine with Reproducible Behavior"](https://www.gamedeveloper.com/design/instant-replay-building-a-game-engine-with-reproducible-behavior). *Game Developer*. Retrieved December 15, 2026.
8. ["Replays"](https://doc.photonengine.com/quantum/current/manual/replay). *Photon Engine*. Retrieved December 15, 2026.
