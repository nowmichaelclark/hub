# Licenses for open-source games

---

**Licenses for open-source games** set what other people may do with a game's code, art and music. Permissive licenses such as MIT ask only that the notice be kept, while copyleft licenses such as the GPL ask that changed versions be shared under the same license. Creative Commons licenses are meant for art and music, not code. Some licenses can be combined in one project and some cannot, and the GPL has clashed with the terms of Apple's App Store. Google Play puts its own agreement above a developer's license terms and leaves open-source notices to the developer, while F-Droid takes only free software.

**Contents**

- 1 Permissive and copyleft licenses for code
- 2 Licenses for art and music
- 3 Combining licenses
- 4 Godot's license
- 5 App stores and F-Droid
- 6 See also
- 7 References

## Permissive and copyleft licenses for code

The MIT License is short and permissive: it allows commercial use, sharing, changes and private use, on the one condition that the copyright and license notice are kept.[1] The GNU GPL version 3 is a strong copyleft license; it allows the same uses and patent use, but anyone who shares a changed version must make the source available, keep the notices, use the same license and state what they changed.[1] The GNU Project says that the name "MIT License" is misleading and lists this text as the Expat License.[2]

## Licenses for art and music

Creative Commons recommends against its licenses for software, but says that they may be used for separate art in a game, such as game art or music.[3] The GNU Project calls CC BY 4.0 a free license that is good for art and entertainment works, and calls CC BY-SA 4.0 a copyleft free license.[2] It recommends CC0, a public domain dedication, for works that are not software, and advises care with CC0 for software because it grants no patent license.[2] It does not count the NonCommercial licenses as free, because they limit charging money for copies.[2]

## Combining licenses

Two licenses are compatible when code or art under both can go into one combined work. The GNU Project lists the Expat (MIT) License as compatible with the GNU GPL.[2] The Apache License 2.0 is compatible with GPL version 3 but not with version 2, because version 2 lacks Apache's terms on patents and on indemnity.[2] CC BY 4.0 is compatible with all versions of the GPL.[2]

CC BY-SA 4.0 is one-way compatible with GPL version 3: a changed version of a CC BY-SA 4.0 work may be released under GPL version 3, but a GPL work may not be released under CC BY-SA 4.0.[2] Creative Commons says that this is meant for cases where content is built into program code.[3]

## Godot's license

The Godot engine is free and open source under the MIT License.[4] The only condition when it is shared, even as part of a commercial or closed product, is that Godot's copyright notice and license come with it.[4] The license does not cover what people make with Godot, so a game's makers own their game and may license it as they choose.[4] A shipped game holds a copy of the engine, so its documentation must include Godot's notice; the Godot developers say that a link to their license page in the game's documentation or credits is enough.[4] The third-party code inside Godot is under licenses that the project says are all compatible with its MIT License, and the full list is in its COPYRIGHT.txt file.[4]

## App stores and F-Droid

In 2010, VideoLAN developer Rémi Denis-Courmont told Apple that the App Store's usage rules contradicted the GPL that the VLC media player was under.[5] Brett Smith of the Free Software Foundation said that the App Store's bans on commercial use, general distribution and changes were the kind of further restrictions that section 6 of GPL version 2 forbids.[5] By January 2011, Apple had removed VLC from the App Store after that request.[6] A project's copyright holders can release it under a second license that allows App Store sharing, but every person who contributed code must agree, which was close to impossible for VLC.[6]

F-Droid's repository takes only free and open-source software, under licenses that groups such as the FSF and OSI count as free.[7] F-Droid builds each app itself from its published source code, with a toolchain that is all free software, and it forbids tracking and advertising code that is not free.[7] Art and other assets that the code does not run may use less strict licenses, and a NonCommercial license is accepted only if it allows sharing; every asset needs a valid license or must be in the public domain.[7]

Google Play's Developer Distribution Agreement has said since July 2, 2016 that its own terms win over any clashing terms in a developer's end user license agreement.[8] Google's Intellectual Property policy for Play asks developers to hold the licenses or permissions for all content in an app and its store listing, and Google says that it acts on clear notices of copyright infringement.[9] Google's guide for Android developers says that the developer is responsible for showing the notices of the open-source libraries an app uses, as those libraries' licenses require.[10] Google offers a build plugin that collects the license terms of an app's libraries and shows them on a screen inside the app.[10]

In 2018, VideoLAN president Jean-Baptiste Kempf told TorrentFreak that 321 Media Player, a Google Play app built on VLC's GPL code, broke the GPL, because it held a closed-source advertising part and its source was not shared.[11] Kempf said that VideoLAN had reported the app to Google more than three times; a Google spokesperson said that the company removes apps that break its policies, but did not comment on single apps.[11]

## See also

- [[Picture licenses|Background/Picture licenses]]
- [[Engines, frameworks and libraries|Background/Engines, frameworks and libraries]]
- [[Low-end Android as a target|Background/Low-end Android as a target]]
- [[Classic engine source code|Background/Classic engine source code]]

## References

1. ["Licenses"](https://choosealicense.com/licenses/). *Choose a License*. Retrieved December 19, 2026.
2. ["Various Licenses and Comments about Them"](https://www.gnu.org/licenses/license-list.html). *GNU Project*. Free Software Foundation. Retrieved December 19, 2026.
3. ["Frequently Asked Questions"](https://creativecommons.org/faq/). *Creative Commons*. Retrieved December 19, 2026.
4. ["License"](https://godotengine.org/license/). *Godot Engine*. Retrieved December 19, 2026.
5. Vaughan-Nichols, Steven (November 3, 2010). ["GPLv2 blocks VLC from Apple's App Store"](https://www.computerworld.com/article/1347653/gplv2-blocks-vlc-from-apple-s-app-store.html). *Computerworld*. Retrieved December 19, 2026.
6. Gaywood, Richard (January 9, 2011). ["The GPL, the App Store, and you"](https://www.engadget.com/2011-01-09-the-gpl-the-app-store-and-you.html). *Engadget*. Retrieved December 19, 2026.
7. ["Inclusion Policy"](https://f-droid.org/docs/Inclusion_Policy/). *F-Droid*. Retrieved December 19, 2026.
8. ["Summary of Changes: Google Play Developer Distribution Agreement"](https://support.google.com/googleplay/android-developer/answer/6093839). *Play Console Help*. Google. Retrieved December 19, 2026.
9. ["Intellectual Property"](https://support.google.com/googleplay/android-developer/answer/9888072). *Play Console Help*. Google. Retrieved December 19, 2026.
10. ["Include open source notices"](https://developers.google.com/android/guides/opensource). *Google for Developers*. Google. Retrieved December 19, 2026.
11. Maxwell, Andy (February 6, 2018). ["Google Won't Take Down 'Pirate' VLC With Five Million Downloads"](https://torrentfreak.com/google-wont-take-down-pirate-vlc-with-five-million-downloads-180206/). *TorrentFreak*. Retrieved December 19, 2026.
