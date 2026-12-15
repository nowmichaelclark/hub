# Android audio

---

**Android audio** covers how a game or music app on an Android phone gets sound to the speaker or headphones, and how long that takes. Android's native audio API for low latency is AAudio, a C interface that arrived in Android 8.0, and Google's open-source Oboe library wraps AAudio and the older OpenSL ES so that one piece of code can run on almost every Android device. Latency depends heavily on how an app opens its audio stream: Google's own measurements show the round trip from input to output ranging from about 20 milliseconds with every recommended setting to over 200 milliseconds without the low-latency mode.

The fastest path needs a low-latency performance mode, exclusive access to the audio device where the phone allows it, the device's native sample rate and a callback that never blocks. Whether a phone supports the fastest hardware path depends on its maker, so results vary widely between devices. Browser games use the Web Audio API instead, which takes a latency hint but may not honor it.

**Contents**

- 1 Latency
- 2 AAudio
  - 2.1 Sharing and performance modes
  - 2.2 Buffers and bursts
  - 2.3 MMAP
- 3 Oboe
- 4 Settings for low latency
- 5 The data callback
- 6 Audio in the browser
- 7 Audio in Godot
- 8 See also
- 9 References

## Latency

The Android Open Source Project defines audio latency as the time delay as an audio signal passes through a system.[1] Google's game development guide says that low-latency audio makes games feel more realistic and responsive.[6]

## AAudio

AAudio is a C API that came with Android O, version 8.0, and is designed for high-performance audio apps that need low latency. Apps talk to it by reading and writing data to streams. Each stream is attached to one audio device and moves data in one direction.[2]

### Sharing and performance modes

A stream's sharing mode decides whether it has a device to itself. In exclusive mode, no other stream can use the device, and the stream is likely to have lower latency but also more likely to be disconnected, so the documentation advises closing exclusive streams as soon as they are not needed. Shared mode, the default, lets AAudio mix the stream with others.[2]

The performance mode trades latency against power. The default mode balances the two. The low-latency mode uses smaller buffers and an optimized data path, and the power-saving mode uses larger internal buffers and a data path that gives up latency for lower power use. The documentation says that the lowest latency needs both the low-latency mode and a high-priority callback.[2]

### Buffers and bursts

AAudio reads a stream's buffer in discrete chunks called bursts, whose size and rate the system controls. A buffer's capacity is the most it can hold, and its size is how much of that AAudio fills. The documentation says that latency is generally lowest when the buffer size is a whole multiple of the burst size. An app can tune the size by watching its count of underruns, the moments when the buffer ran empty, and adding one burst each time the count rises.[2]

### MMAP

Android 8.1 added an optional path called MMAP, in which an app's audio goes through a memory buffer shared directly with the audio driver. A phone supports it only if its maker's hardware layer and driver do, and on phones without it AAudio falls back to the older AudioFlinger path. In exclusive MMAP mode, the app writes straight into that shared buffer and the data bypasses the system mixer, which makes latency much lower. In shared MMAP mode, a mixer in the audio server still reads the buffer.[3]

## Oboe

Oboe is Google's C++ library for high-performance audio on Android. It chooses an audio API by itself, OpenSL ES on API level 16 and later or AAudio on API level 27 and later, which its README says covers 99% of Android devices. It also tunes latency automatically and works around some known problems on particular devices.[4] Android's own pages recommend Oboe for the lowest possible latency.[5]

## Settings for low latency

Google's game development guide gives a checklist for low-latency audio, with the same settings for Oboe and AAudio:[6]

- **Performance mode:** ask for the low-latency mode, since the default has higher latency.
- **Sharing mode:** ask for exclusive access. The app may not get it, but if it does, it writes to a buffer that the hardware reads directly.
- **Sample rate:** leave it unset to get the device's native rate, almost always 48,000 Hz. Asking for another rate sends the audio down a different path that can add much more latency. If a game must use another rate, Oboe can convert it.
- **Usage:** declare the stream as game audio, which helps the system choose routing and settings, above all with Bluetooth headsets.
- **Callback:** supply audio through a data callback rather than blocking writes.
- **Buffer size:** use two bursts. Oboe does this by itself, but AAudio's default is much higher and must be set by hand.

The guide's table of round-trip latency, measured with Google's OboeTester app, shows what each setting is worth. With every recommendation followed, latency was 20 milliseconds. Without the low-latency mode, it was 205 milliseconds. Asking for 44,100 Hz through AAudio gave 160 milliseconds, but letting Oboe convert the rate gave 23. Shared mode cost only 6 milliseconds, while a buffer set to its maximum size gave 53. The guide notes that results vary significantly between devices.[6]

## The data callback

AAudio runs a stream's data callback on a higher-priority thread, and the callback must not read or write the stream that called it.[2] With a low-latency stream, callbacks can come only a few milliseconds apart, and a callback that blocks lets the buffer run dry, which causes a glitch. Google's guide lists what to avoid in the callback: allocating or freeing memory, file or network input and output, waiting on a lock, sleeping and heavy one-time calculations.[6] The Android Open Source Project's advice is the same in general terms: keep callbacks short, avoid bursts of CPU use and unbounded blocking, and pass data to the rest of the app with non-blocking methods.[5]

## Audio in the browser

A game in Chrome on Android plays sound through the Web Audio API rather than AAudio. When a page creates an AudioContext, it can pass a latency hint. The value "interactive", the default, asks for the lowest latency that does not cause glitches, at the cost of more power. "Balanced" weighs latency against power, and "playback" saves power at the cost of latency, for music that does not respond to the player. The browser may or may not meet the request.[7] The context's baseLatency property reports the processing delay between the end of the audio graph and the system's audio subsystem, so a page can check what it actually got.[8] A newer property, outputLatency, estimates the hardware's own output delay, for example through Bluetooth earbuds.[9]

## Audio in Godot

The Godot engine mixes audio in chunks whose size is set by the project's latency setting. Smaller buffers lower the delay but need more CPU and raise the risk of skipping. To time gameplay to music, Godot's documentation suggests adding the time until the next mix to the reported output latency. It warns that the sound hardware's clock never stays exactly in step with the system clock, so over a long song the timing drifts.[10]

## See also

- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Web Audio API|Background/Web Audio API]]
- [[Audio middleware concepts|Background/Audio middleware concepts]]
- [[Threads on phones|Background/Threads on phones]]

## References

1. ["Audio latency"](https://source.android.com/docs/core/audio/latency). *Android Open Source Project*. Retrieved December 15, 2026.
2. ["AAudio"](https://developer.android.com/ndk/guides/audio/aaudio/aaudio). *Android NDK guides*. Android Developers. Retrieved December 15, 2026.
3. ["AAudio and MMAP"](https://source.android.com/docs/core/audio/aaudio). *Android Open Source Project*. Retrieved December 15, 2026.
4. ["Oboe"](https://github.com/google/oboe). README. GitHub. Retrieved December 15, 2026.
5. ["Audio latency for app developers"](https://source.android.com/devices/audio/latency/app). *Android Open Source Project*. Retrieved December 15, 2026.
6. ["Low latency audio"](https://developer.android.com/games/sdk/oboe/low-latency-audio). *Android game development*. Android Developers. Retrieved December 15, 2026.
7. ["AudioContext() constructor"](https://developer.mozilla.org/en-US/docs/Web/API/AudioContextOptions). *MDN Web Docs*. Retrieved December 15, 2026.
8. ["AudioContext: baseLatency property"](https://developer.mozilla.org/en-US/docs/Web/API/AudioContext/baseLatency). *MDN Web Docs*. Retrieved December 15, 2026.
9. Beaufort, François. ["Audio output latency"](https://web.dev/articles/audio-output-latency). *web.dev*. Retrieved December 15, 2026.
10. ["Sync the gameplay with audio and music"](https://docs.godotengine.org/en/4.4/tutorials/audio/sync_with_audio.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
