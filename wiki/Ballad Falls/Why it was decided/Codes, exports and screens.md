# Codes, exports and screens

**Codes, exports and screens** explains why a Ballad Falls code, an export and the app's screens work as they do. It is a subpage of [[Why it was decided|Ballad Falls/Why it was decided]]. The repo's `docs/DECISIONS.md` keeps each rule as one dated line. The reasons for the first codes are on the parent page; this page adds what came after, mostly in November 2026.

## Codes after the first design

- **A renamed loop's name travels with its code** (17 November 2026, #425). Mikey's answer was "yes, a loops name should travel with its code", for loops and albums both. Then he chose "all characters and emojis", so Thai, other scripts and emoji are allowed. Renaming is limited to what can be shared. This replaced version 2's "no custom name in a code" (#412), and it is the one exception to the plain-ASCII rule of 12 October 2026.
- **An album's code carries how each track plays** (18 November 2026, session 24b). #427 had asked a question: version 2 left the length slider out. His answer: "an album's code should carry track lengths and all necessary info." On 18 November 2026 he also heard the link with track lengths set working on his device (#438, v189).
- **One code version a release** (18 November 2026, session 24c). He accepted that "those codes aren't exact": a code made between releases may move when another addition joins before the release.
- **Old codes keep their draws** (22 November 2026, #450). The app records a code's version before any member joins `data/codes.txt`, so a new member never changes what an old code draws. This does not wait for 1.0 (`docs/notes/105e-page.md`).
- **Codes are frozen at 1.0** (25 November 2026, session 31). Version 2 is 1.0's, with `released = 2`. `core/golden/frozen-codes.txt` holds 561 loops and 11 albums made on 1.0's build, with what each decodes to. `test/frozen-codes.test.mjs` fails if any decodes differently. This ended the testing phase's "old codes may change" and "no compatibility bloat" lines.
- **Short codes over sounding the same forever** (17 November 2026, after #412). In his words: "It's okay for the song attached to a code to change; especially when it's an improvement." So nothing joins a code only to keep an old sound.

## Exports

- **Safe first** (13 October 2026). An export must never crash or break anything on the user's end, whatever the hardware, old Android and weak chips included. He had suggested a "fast" or "lossless" toggle in settings. The brain proposed another path (charter phase 7), and he decided on it: the format is chosen per export, and the speed comes from the existing "[[Lite|Ballad Falls/Speed on phones]]" setting, so there is no new setting.
- **Whole albums, as the listener chooses** (23 November 2026, item 121). In his words, "let the user choose": one zip, or a file a track. Each file is tagged with title, album, track number and total, its code and its cover. A seed album can be saved too ("Add 'save'"), from a key on its sheet.
- **The ending and the fades** (17 and 22 November 2026, #416, item 111). After the track's end, what is sounding rings out until quiet, at most 12 seconds, with the last 2 faded. The track's own fades are 3 seconds in and 8 out: "the fades are fine".
- **The sheet's words** (17 November 2026, #416). `WORDS` in `js/export.js` stand as #416 wrote them. One line changed: "Closing Driftloom stops it" became "Closing the app stops it", because "the export screen doesn't need to show the name of the app". A loop with no name saves as `Ballad Falls.flac`.

## Screens and words

- **Fewer words** (22 November 2026, #449). In his words: "Usually I'm going to lean towards removing words and explainer text when just one word or a symbol will do. Even some cases where there is an unnecessary 'the' can be removed." The rule covers popups. Item 113's picks followed: symbols (a die, ∞, +, arrows), "bar 812/3,072 · peak" for a long piece, the time left with a minus, "Lite" for "lighter on processor", and the export keys flac, opus and midi (`docs/notes/113-fewer-words.md`). The earlier export key names of 18 November 2026 were replaced.
- **The long pieces' words** (18 November 2026, #419). He approved `ROLE_WORDS` in `js/piece.js` ("The screen words are okay") and doubted "arc": "I don't know how a user would read 'arc' when selected." Later the same day, to brain B-parallel 2, he said "keep arc". Item 113 changed some screen words in part.
- **The app's description** (22 November 2026). He wrote "Infinitally procedurally generated music that can be shared with friends or something like that". The brain's edit is "Infinite, procedurally generated music to share with friends." He also said the plain line "Please refresh." can stay.
- **Letter keys** (23 November 2026, item 122). Keys follow music players: Space, the arrows for next and previous, L for Layers. Where intuitive and accessible pull apart, intuitive wins; elsewhere accessible wins. A switch in Advanced turns letter keys off, as WCAG 2.1.4 asks. That is a fourth setting, his exception to the Painter's three, and it replaced the 22 November rule "no bare letters".
- **The playhead is the bead** (24 November 2026, #468). He chose design B of four: a filled dot a size up, a thin gap ring and a soft shadow, with no sparkle. Then he chose the LED take "B3 diffused".
- **The icon is drawn, not a painting** (23 November 2026, item 120). He asked about a public-domain painting of the new name's scene. The brain advised against it: the picture turns to mush at 48 pixels, it has no foreground or one-color layer for Android, and a museum's photo can carry rights of its own. His answer: "we could just go with a nice SVG". He chose round 20's c on 25 November 2026 (draft #465).
- **At 400% zoom the page may scroll** (22 November 2026): "only those who have accessibility issues would zoom in that much I think."

## No longer binding

- 18 November 2026: the three files that named the new name (an export line, `docs/sessions/21-export-small.md`, `test/ogg.test.mjs`) could stay as they were, because "it's okay if it's in the repo itself". The rename has since happened.
- 22 November 2026: "Yes, blocker" for the crackles heard in v195's Android app (item 115, session 30g). Closed by his ears before 1.0.
- 18 November 2026: seven more items (109 to 114, sessions 30a to 30f) joined 1.0 before the polish. Done.
