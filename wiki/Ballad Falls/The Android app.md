# The Android app

**The Android app** of Ballad Falls is the same loop machine as the website, packed as an Android app. It shows the website's own page in a WebView, Android's built-in browser view, and plays the music on the same [[Rust core|Ballad Falls/The core]], compiled natively for Android. So the music goes on with the screen off, and the lock screen and the notification have its controls. The app came with 1.0 on 25 November 2026. As of December 2026 its APK is on the repo's GitHub releases, and it waits for a place on F-Droid, the store of free and open-source Android apps.

## One page, two transports

The app is one activity with one WebView. The page's files are inside the APK, and the app serves them from a local address, `https://appassets.androidplatform.net/`. The listener's saved loops live under that address, so it must never change. The app has no network permission at all: it blocks network loads in the WebView, and a link out of the app opens in the listener's browser.

In a browser the page sends its commands to an [[AudioWorklet|Background/Web Audio API]]. In the app it sends the same messages through a bridge to the native core, and gets the same reports back, batched the same way. The project calls this "one path, two transports" (`js/core.js`, `js/native.js`). The page still reads a loop's record and notes from its own module (`js/gen.js`), which plays no audio. So everything the page draws is the same in both places.

## The native audio

The native core plays through AAudio, Android's native audio interface, and not through Oboe, Google's C++ library on top of it. Oboe needs CMake, a C++ library and Google's prebuilt package or a submodule, which F-Droid does not accept. AAudio is part of the system, and the app uses about two dozen of its calls. So the native side is only Rust and the NDK's linker (`android/README.md`, "Choices").

The stream is float and stereo, at the device's own rate, in the power-saving mode that music players use, with callbacks of 1,024 frames. That is what Chrome opens for the website. The low-latency path, 192 frames a callback on a Moto G, crackled (`docs/notes/115-crackles.md`). As in the browser, nothing allocates memory or takes a lock in the audio callback ([[Real-time audio programming|Background/Real-time audio programming]]). Commands arrive through a lock-free queue of fixed slots, and a test counts allocations in the callback over half a minute.

The app needs Android 8.1 (API 27) or later. AAudio came in Android 8.0, but it is dependable only from 8.1. The app targets API 36.

Since 1.1 the app has its own render ahead. A second core plays a loop's first seconds on a background thread and measures its loudness, so the loop starts at the right level ([[Loudness and level|Ballad Falls/Loudness and level]], #50). [[Speed on phones|Ballad Falls/Speed on phones]] has the figures from Mikey's phones.

## The screen off

A foreground service keeps the music playing with the screen off. It shows the notification and the lock screen controls, with the loop's own cover (Mikey, 18 November 2026). A button there does what the page's own button does. A phone call pauses the music, and it comes back after the call. When the headphones come out, the music pauses.

When paused, the app holds nothing: no wake lock, no audio focus, and the stream closes after an eight-second ring-out. The notification stays with Play for fifteen minutes, then goes. Chromium stops a hidden page's timers for minutes, which once kept the lock screen's buttons from reaching the page. So the app tells the WebView that it is shown while the app plays or saves.

The app asks for five permissions: the foreground service's two (media playback and data sync), the notification, which Android 13 and later asks about once at the first Play, and the wake lock. The music and the lock screen controls work even if the listener refuses the notification.

## Saving files

An [[export|Ballad Falls/How it works]] goes through Android's file picker. The bytes go from the page to the app one megabyte at a time, straight into the file the listener chose. A FLAC file needs its header written again at the end, so a place that can only stream, such as a cloud folder, is refused for lossless with a plain line. Opus is written front to back and goes anywhere. An album goes as one zip, or as one file for each track into a folder.

## Versions and the two ids

A release is `major.minor` or `major.minor.patch`, and its version code is `major * 10000 + minor * 100 + patch`. 1.1 is version code 10100 (`android/gradle.properties`). A tag such as `v1.1` starts the release workflow. It checks the tag and the WebAssembly build, builds the APKs, signs the universal APK with Mikey's own release key (decided 22 November 2026), and attaches it to the tag's release on GitHub.

Test builds and the release have different application ids: the test builds keep the old Driftloom id, and the release is `com.balladfalls.app`. So a test build and the release can be installed side by side. Names inside the code, such as the Kotlin package and `libdriftloom.so`, are identifiers and keep the old name.

## F-Droid

F-Droid builds each app itself from the tagged commit, with its own tools, and refuses anything prebuilt. So its recipe deletes the committed `js/dlplayer.wasm` and builds it again, and the bytes must come out the same. With a reproducible build, F-Droid can publish the APK that Mikey signed instead of its own.

CI tests the whole path in `.github/workflows/fdroid.yml`: the listing's metadata, F-Droid's own lint on the recipe, a build in F-Droid's own build container, that APK played on an emulator, and two builds compared byte for byte. A licence check fails if a library in the APK is missing from `android/LICENSES.md`, or if the APK asks for any permission beyond the five.

The first request to F-Droid was closed on 26 November 2026, because F-Droid wants an app maintained for more than three months first. As of December 2026, a new request is planned for about the end of February 2027 (`android/README.md`, "F-Droid").

## Tests

- **The smoke test** plays the page on the native core on an emulator, and checks that the music plays on while the page's main thread is blocked for 5 seconds.
- **The screen-off test** presses Play after two minutes paused with the screen off, with a stand-in for a phone call (CI's `background` job).
- **The instrumented tests** check the native samples against the golden hashes and the website's WebAssembly, a device change, five minutes of play with no underrun and nothing late, and the render ahead against the readings of the core's test renderer, `dlrender`.
- **The controls** run through `tools/rows.mjs --app`, every row of the controls table that applies in the app.
- A debug build has a second launcher icon, the **Native audio test**, which plays the golden loop and reports underruns and late notes on a real phone.

## Not built yet

As of December 2026, the Android app has no splash screen and no designed artwork for the lock screen and the notification. Both wait for a Painter session ([[The look|Ballad Falls/The look]]). Google Play is a later phase, after F-Droid (decided 12 October 2026). There is no iOS app for now.

## Sources

- `android/README.md`, `android/gradle.properties` and `js/main.js` in the balladfalls repo, at `main` (568fd76, 12 December 2026).
- `docs/DECISIONS.md`: the lines of 12 October, 18 November and 22 November 2026.
- `docs/PAINTER.md`, "Not built yet".
- `CHANGELOG.md` and `README.md`, the 1.0 and 1.1 entries.

## Weak spots

- The "Choices" section of `android/README.md` says that the system bars' color does not follow the page's theme. The code does that now: `js/main.js` passes the theme's color to the app, and `MainActivity.kt` sets the bars' color. This page follows the code.
- The phone figures are on [[Speed on phones|Ballad Falls/Speed on phones]]. This page does not measure them again.

## See also

- [[How it works|Ballad Falls/How it works]]
- [[The core|Ballad Falls/The core]]
- [[Speed on phones|Ballad Falls/Speed on phones]]
- [[Platforms and how the work ran|Ballad Falls/Why it was decided/Platforms and how the work ran]]
- [[Android changes for game developers|Background/Android changes for game developers]]
