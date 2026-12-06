# Android changes for game developers

---

**Android changes for game developers** are the rules in Android 13 to Android 17 and in the Google Play store that affect small games and other apps. Most of them come into force when an app raises its target API level, the version of Android whose behavior it asks for. Google Play sets a minimum target level each year, so every app that is still updated meets each change sooner or later. As of December 2026, new apps and updates on Google Play must target Android 16 (API level 36), and Android 17 (API level 37) is the newest major version.

The changes touch native code, the screen, navigation, permissions and installation. Apps with native libraries must support a memory page size of 16 KB. Apps draw behind the system bars, the system animates the back gesture, and large screens ignore an app's fixed orientation, with an exemption for games. Background work needs a declared foreground service type, and background audio needs a foreground service. From September 30, 2026, Google's developer verification began to make developers register their apps before certified devices in four countries install them, with a global rollout planned for 2027. F-Droid, a store of free and open-source apps, opposes this program.

| **Android changes for game developers** | *As of December 2026* |
| :--- | :--- |
| **Google Play target level** | Android 16 (API level 36), from August 31, 2026 |
| **Newest Android version** | Android 17 (API level 37), June 16, 2026 |
| **16 KB page size deadline** | February 1, 2027, for updates on Google Play |
| **Edge-to-edge display** | Default at API level 35; no opt-out at API level 36 |
| **Predictive back** | On by default at API level 36 |
| **Developer verification** | From September 30, 2026, in four countries; global in 2027 |

**Contents**

- 1 Target API levels
- 2 The 16 KB page size
- 3 Edge-to-edge display
- 4 Predictive back
- 5 Large screens and orientation
- 6 Background work, audio and permissions
- 7 Developer verification
  - 7.1 Response from F-Droid
- 8 See also
- 9 References

## Target API levels

An Android app declares a target API level, and many changes of behavior apply only to apps that target the release that brings them. Google Play forces apps forward with a yearly rule. From August 31, 2026, Google Play accepts new apps and updates only if they target Android 16 (API level 36). The rule of August 31, 2025 was Android 15 (API level 35). Existing apps that do not target at least API level 35 stop being shown to new users whose devices run a newer Android than the app targets. Developers who needed more time could ask for an extension to November 1, 2026. Other device types have lower targets: API level 35 for Wear OS and Android Automotive OS, and API level 34 for Android TV and Android XR.[1]

Android 17 reached Pixel phones on June 16, 2026, together with the June 2026 Pixel Drop, and its API level is 37.[2] The Google Play page that sets the rule did not name a date for an API level 37 requirement when it was read in December 2026.[1] Changes that apply to apps targeting Android 17 therefore wait until a developer raises the target level.

## The 16 KB page size

Memory is managed in blocks called pages. Android has always used pages of 4 KB, and from Android 15 the Android Open Source Project also supports devices set up with pages of 16 KB. On Google Play, apps that target API level 35 or higher must support 16 KB pages on 64-bit devices. Google says that from February 1, 2027, an app update without this support cannot be released.[3]

The rule affects only apps with native code: C or C++ code built with the Native Development Kit (NDK), and native libraries in `.so` files, including those that come inside a third-party SDK. An app written only in Java or Kotlin, with libraries in the same languages, already works on 16 KB devices. Version r28 of the NDK aligns libraries to 16 KB by default, and older versions need two linker flags that set the page size to 16,384 bytes. The Android Gradle Plugin must be version 8.5.1 or higher to package uncompressed shared libraries correctly. Prebuilt libraries and SDKs must come in versions that support 16 KB pages, and code that assumes a fixed page size must read the size at run time instead. A developer can check an APK with the `zipalign` tool and a test device with `adb shell getconf PAGE_SIZE`, which returns 16384 on a 16 KB device.[3]

Google gives results from its own early tests for the larger page. In those tests, app launches under memory pressure were 3.16% faster on average and up to 30% faster for some apps, and power use during launch fell by 4.56% on average. Google adds that 16 KB devices use slightly more memory, and that results on real devices will likely differ.[3]

## Edge-to-edge display

An edge-to-edge app draws its content across the whole screen, behind the status bar at the top and the navigation bar at the bottom. On a device with Android 15, an app that targets API level 35 is edge-to-edge by default. The status bar and the gesture navigation bar become transparent, and non-floating windows must use the display cutout mode `LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS`.[4]

Android 15 let an app keep the old layout with the attribute `windowOptOutEdgeToEdgeEnforcement`. For apps that target API level 36, Android 16 deprecates and disables this attribute, so the app cannot opt out. An app that targets API level 36 and runs on an Android 15 device can still use the attribute.[5]

## Predictive back

Predictive back is a feature of gesture navigation that shows a preview of the destination while the user swipes back, such as an animation of the home screen behind the app. Apps handle back events with the AndroidX `OnBackPressedCallback`, from version 1.6.0 of the AndroidX Activity library, or with the platform's `OnBackInvokedCallback`. The older method was to intercept the back key, `KeyEvent.KEYCODE_BACK`. The key is not deprecated, but intercepting it to handle back is no longer supported.[6]

For apps that target API level 36 and run on Android 16 or later, the system back animations are on by default. The system no longer calls `onBackPressed` and no longer sends `KEYCODE_BACK` to these apps. An app can set `android:enableOnBackInvokedCallback` to false for the whole app or for one activity, which Android 16 describes as a temporary opt-out.[5] When an app registers its own back callback at default priority, the predictive animation does not run and the app must handle the event itself.[6]

## Large screens and orientation

Many games lock the screen to landscape or portrait, or limit the aspect ratio. For apps that target API level 36, Android 16 ignores these limits on displays whose smallest width is 600 density-independent pixels (dp) or more. The ignored settings include `screenOrientation`, `resizableActivity`, `minAspectRatio`, `maxAspectRatio` and `setRequestedOrientation()`. Games are exempt, and Android recognizes a game by the `android:appCategory` flag in its manifest. Other apps had a temporary opt-out, the property `PROPERTY_COMPAT_ALLOW_RESTRICTED_RESIZABILITY`.[5] For apps that target Android 17 (API level 37), this opt-out is no longer available.[7]

## Background work, audio and permissions

A foreground service is work that continues while the user is not looking at the app, such as music playback, and that shows a notification. Apps that target Android 14 must declare a type for each foreground service. Playback of audio or video in the background uses the type `mediaPlayback` with the permission `FOREGROUND_SERVICE_MEDIA_PLAYBACK`, which the system grants by default.[8] Google Play also asks developers to declare each foreground service type in Play Console, with a description and a video of the feature. Its rule for media playback says that playback must start from an action of the user, and that a soundtrack which plays by itself when the app opens does not qualify.[9]

From Android 13 (API level 33), an app must ask the user for the runtime permission `POST_NOTIFICATIONS` before it shows most notifications. An app does not need this permission to start a foreground service, but the service must still include a notification. If the user refuses, the notice of the service appears in the Task Manager and not in the notification drawer. Notifications tied to a media session are exempt.[10]

Audio rules for [[real-time audio|Background/Real-time audio programming]] in the background became stricter. An app that targets Android 15 can request audio focus only when it is the top app or runs a foreground service.[4] From Android 17, for all apps, the audio framework limits what apps in the background can do with playback, volume and audio focus. Outside a valid state of the app, playback and volume calls fail without an error, and a request for audio focus fails.[11] An app that targets Android 17 must run a foreground service if it plays audio in the background. The service must have while-in-use capabilities, unless the app has the exact alarm permission and plays on alarm streams.[7]

Other permissions became narrower. Since a policy of October 2023, Google Play lets apps that target API level 33 or higher request `READ_MEDIA_IMAGES` and `READ_MEDIA_VIDEO` only when a system picker, such as the Android photo picker, cannot provide the app's core function. Full compliance became mandatory on May 28, 2025.[12] Android 17 makes the local network permission `ACCESS_LOCAL_NETWORK` mandatory for apps that target API level 37.[7]

## Developer verification

Android developer verification is Google's program to link apps on certified Android devices to registered developers. A developer who distributes only outside Google Play registers in the Android Developer Console, and one who also uses Google Play registers in the Play Console.[13] The Android Developer Console API, limited distribution accounts and an advanced install flow for experienced users launched in August 2026. From September 30, 2026, the protections apply to users who install apps from participating stores in Brazil, Indonesia, Singapore and Thailand. Google plans to expand verification to all apps on certified devices around the world in 2027.[14]

The participating stores are Google Play, HONOR App Market, OPPO App Market, Galaxy Store, Palm Store, V-Appstore and GetApps. Google says that 99% of apps on Google Play were registered automatically, and that developers had to register any other Play apps by September 30, 2026, or have them removed from Google Play everywhere.[14] As of December 2026, the verification FAQ says the program applies to certified devices with Android 8 (API level 26) or higher. A full distribution account in the Android Developer Console costs $25. A free limited distribution account, with no identity check, can share an app with up to 50 devices.[15]

Registration covers an app's package name and its signing keys, and a developer who loses a signing key cannot register the package. Apps that are not registered can be installed or updated only through the advanced flow or with Android Debug Bridge (adb). The advanced flow is a one-time setup: the user turns on developer mode, restarts the device, waits one day and confirms with a fingerprint, face or PIN. It can stay on for seven days or indefinitely. Installs with adb need no verification and no wait.[15]

### Response from F-Droid

F-Droid builds each app from its source code and signs the result with its own key. When the build is reproducible, F-Droid can instead publish the app with the original developer's signature. In September 2025, F-Droid wrote that registration would require government identity documents and a list of every app identifier. It said that it cannot make developers register with Google, and that it cannot take over the identifiers of the apps that it distributes. In its view, the program would end F-Droid and other free and open-source app sources in their present form.[16]

On February 24, 2026, F-Droid signed an open letter against developer verification, published at the Keep Android Open website. In its post about the letter, F-Droid advised developers never to sign up, and it named the Electronic Frontier Foundation, Free Software Foundation Europe and the Software Freedom Conservancy among the other signatories.[17] In July 2026, F-Droid called the term "malware" in the Android Developer Console terms undefined. It also listed open questions, such as whether apps installed through F-Droid would be disabled or deleted after the change.[18]

## See also

- [[Rust changes for games and WebAssembly|Background/Rust changes for games and WebAssembly]]
- [[SIMD on ARM and WebAssembly|Background/SIMD on ARM and WebAssembly]]
- [[WebAssembly|Background/WebAssembly]]
- [[Web Audio API|Background/Web Audio API]]

## References

1. ["Target API level requirements for Google Play apps"](https://support.google.com/googleplay/android-developer/answer/11926878). *Play Console Help*. Retrieved December 6, 2026.
2. Siddiqui, Aamir (October 30, 2026). ["Android 17: Official features, leaked features, codename, and everything else we know"](https://www.androidauthority.com/android-17-3561251/). *Android Authority*. Retrieved December 6, 2026.
3. ["Support 16 KB page sizes"](https://developer.android.com/guide/practices/page-sizes). *Android Developers*. Retrieved December 6, 2026.
4. ["Behavior changes: Apps targeting Android 15 or higher"](https://developer.android.com/about/versions/15/behavior-changes-15). *Android Developers*. Retrieved December 6, 2026.
5. ["Behavior changes: Apps targeting Android 16 or higher"](https://developer.android.com/about/versions/16/behavior-changes-16). *Android Developers*. Retrieved December 6, 2026.
6. ["Add support for the predictive back gesture"](https://developer.android.com/guide/navigation/custom-back/predictive-back-gesture). *Android Developers*. Retrieved December 6, 2026.
7. ["Behavior changes: Apps targeting Android 17 or higher"](https://developer.android.com/about/versions/17/behavior-changes-17). *Android Developers*. Retrieved December 6, 2026.
8. ["Foreground service types are required"](https://developer.android.com/about/versions/14/changes/fgs-types-required). *Android Developers*. Retrieved December 6, 2026.
9. ["Understanding foreground service and full-screen intent requirements"](https://support.google.com/googleplay/android-developer/answer/13392821). *Play Console Help*. Retrieved December 6, 2026.
10. ["Notification runtime permission"](https://developer.android.com/develop/ui/views/notifications/notification-permission). *Android Developers*. Retrieved December 6, 2026.
11. ["Behavior changes: all apps"](https://developer.android.com/about/versions/17/behavior-changes-all). *Android Developers*. Retrieved December 6, 2026.
12. ["Understanding Restricted Permissions with minimum scope alternatives"](https://support.google.com/googleplay/android-developer/answer/14115180). *Play Console Help*. Retrieved December 6, 2026.
13. ["Android developer verification"](https://developer.android.com/developer-verification). *Android Developers*. Retrieved December 6, 2026.
14. Forsythe, Matthew (June 18, 2026). ["Android developer verification: Building a safer ecosystem together"](https://android-developers.googleblog.com/2026/06/android-developer-verification.html). *Android Developers Blog*. Retrieved December 6, 2026.
15. ["Frequently asked questions"](https://developer.android.com/developer-verification/guides/faq). *Android developer verification, Android Developers*. Retrieved December 6, 2026.
16. Prud'hommeaux, Marc (September 29, 2025). ["F-Droid and Google's Developer Registration Decree"](https://f-droid.org/en/2025/09/29/google-developer-registration-decree.html). *F-Droid*. Retrieved December 6, 2026.
17. Prud'hommeaux, Marc (February 24, 2026). ["An Open Letter Opposing Android Developer Verification"](https://f-droid.org/en/2026/02/24/open-letter-opposing-developer-verification.html). *F-Droid*. Retrieved December 6, 2026.
18. Prud'hommeaux, Marc (July 1, 2026). ["What We Talk About When We Talk About Malware"](https://f-droid.org/en/2026/07/01/adv-malware.html). *F-Droid*. Retrieved December 6, 2026.
