# New browser features for games

Browsers have added several features in recent years that matter to games on the web. WebGPU is a newer interface to the graphics processor. WebCodecs gives direct access to the browser's own video and audio encoders and decoders. Three changes to WebAssembly widen what compiled code can do: garbage collection support for languages that need it, a way for code that expects to wait for a result to use the web's asynchronous interfaces, and 64-bit memory for programs that need more than 4 GB. The Compression Streams API compresses and decompresses data without a library of the game's own. On Android, each feature reaches a phone only with a browser that supports it, and Chrome stops updating on old versions of Android, so the oldest phones do not get the newest features.

**Contents**
- 1 WebGPU
- 2 WebCodecs
- 3 WebAssembly garbage collection
- 4 JavaScript Promise Integration
- 5 Memory64
- 6 Compression Streams
- 7 Old phones
- 8 See also
- 9 References

## WebGPU

Chrome 121 turned WebGPU on by default on Android phones that run Android 12 or later and have Qualcomm or Arm graphics processors. The Chrome team wrote that support would slowly grow to more Android devices, including ones that run Android 11, after more testing and optimization.[1] As of December 2026, the Can I use site lists WebGPU as supported in Chrome on desktops from version 113, in Samsung Internet from version 24 and in Safari on iOS from version 26. It lists WebGPU as turned off by default in Firefox for Android.[2]

## WebCodecs

The WebCodecs API lets web developers encode and decode video and audio in the browser with hardware acceleration and with control over each frame. It gives interfaces for raw and encoded video frames and for raw and encoded audio, and `VideoDecoder` and `VideoEncoder` turn encoded chunks into frames and back. Mozilla's documentation names video and audio editing in the browser, live streaming and video conferencing as uses, and notes that the API is available in dedicated web workers.[3]

## WebAssembly garbage collection

WebAssembly garbage collection, or WasmGC, adds struct and array types to WebAssembly, so that a compiled language can use the garbage collector of the browser's engine instead of shipping its own. Chrome turned it on by default in version 119. Kotlin was one of the first languages ported to WebAssembly with it, and Google's Dart and Flutter teams were preparing support. A program that uses it can be smaller because it does not need its own memory management code: in Chrome's example, a small Java benchmark compiled to about 2.3 KB, against 6.1 KB to 9.6 KB for the same program in C and Rust.[4]

## JavaScript Promise Integration

JavaScript Promise Integration (JSPI) connects programs written for synchronous input and output with the web's asynchronous interfaces. When a WebAssembly module calls an asynchronous browser function, JSPI pauses the module and starts it again when the result is ready. The V8 team wrote that this matters most for existing programs that would be expensive to rewrite, because browsers do not let a program block the main thread.[5]

## Memory64

The Memory64 proposal adds 64-bit pointers to WebAssembly, so that a module can address more than 4 GB of memory, though the JavaScript interface limits a memory to 16 GB. It shipped in Firefox 134 and Chrome 133. Ben Visness, writing on the blog of Firefox's SpiderMonkey engine, says that it is usually slower than 32-bit WebAssembly, by 10 percent to more than 100 percent, because the browser has to check the bounds of every memory access. He advises using it only when a program actually needs more than 4 GB.[6] Can I use lists no version of Safari or Safari on iOS that supports it.[7]

## Compression Streams

The Compression Streams API compresses and decompresses data in the gzip, deflate and deflate-raw formats. Because it is built into the browser, a JavaScript program does not need to include a compression library, which makes its download smaller. With Firefox 113 and Safari 16.4 it became available in all three main browser engines.[8]

## Old phones

A web game gets these features from the browser, not from the phone's operating system, but a browser stops updating when the operating system gets too old. Chrome 138 is the last version of Chrome that supports Android 8 and Android 9, and Chrome 139 needs Android 10 or later.[9] A phone on Android 8 or 9 therefore gets no feature that Chrome adds after version 138. WebGPU in Chrome also has limits of its own on Android: the Android version and the maker of the graphics processor.[1]

## See also

- [[WebAssembly|Background/WebAssembly]]
- [[Web Audio API|Background/Web Audio API]]
- [[Low-end Android as a target|Background/Low-end Android as a target]]
- [[A 2D renderer from scratch|Background/A 2D renderer from scratch]]

## References

1. Beaufort, François. ["Support WebGPU on Android"](https://developer.chrome.com/blog/new-in-webgpu-121) (What's New in WebGPU, Chrome 121). *Chrome for Developers*. Updated January 18, 2024. Retrieved December 18, 2026.
2. ["WebGPU"](https://caniuse.com/webgpu). *Can I use*. Retrieved December 18, 2026.
3. ["WebCodecs API"](https://developer.mozilla.org/docs/Web/API/WebCodecs_API). *MDN Web Docs*. Mozilla. Retrieved December 18, 2026.
4. Steiner, Thomas. ["WebAssembly Garbage Collection (WasmGC) now enabled by default in Chrome"](https://developer.chrome.com/blog/wasmgc). *Chrome for Developers*. Updated October 31, 2023. Retrieved December 18, 2026.
5. McCabe, Francis; Michaud, Thibaud; Rezvov, Ilya; Dahl, Brendan (July 1, 2024). ["Introducing the WebAssembly JavaScript Promise Integration API"](https://v8.dev/blog/jspi). *V8*. Retrieved December 18, 2026.
6. Visness, Ben (January 15, 2025). ["Is Memory64 actually worth using?"](https://spidermonkey.dev/blog/2025/01/15/is-memory64-actually-worth-using.html). *SpiderMonkey*. Retrieved December 18, 2026.
7. ["Memory64 (WebAssembly)"](https://caniuse.com/wf-wasm-memory64). *Can I use*. Retrieved December 18, 2026.
8. ["Compression Streams are now supported on all browsers"](https://web.dev/blog/compressionstreams). *web.dev*. Updated November 2, 2023. Retrieved December 18, 2026.
9. Nyquist, Tommy (June 19, 2025). ["PSA: Android 8 Oreo and 9 Pie are deprecated in the Chromium code base"](https://groups.google.com/a/chromium.org/g/chromium-dev/c/vEZz0721rUY). *chromium-dev*. Google Groups. Retrieved December 18, 2026.
