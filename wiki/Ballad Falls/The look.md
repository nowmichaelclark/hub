# The look

**The look** of Ballad Falls is the set of design rules that every screen of the app keeps: one screen with no menus to dig through, nine color themes, calm motion, and controls that a listener can reach by touch, by keys or with a screen reader. Mikey designs with other chatbots, and Painter sessions bring the designs into the app. The rules on this page are the ones that were settled, most of them by 26 November 2026. The repo's `docs/PAINTER.md` lists them for Painter sessions, with what waits for a design.

## One screen

The whole app is one screen in three parts. An info card sits on top, a viewport in the middle switches between views, and a row of mostly icon buttons sits below. Previous, Play and Next are always in the same place. Only two things scroll, both in the middle: the Library's lists and the Advanced page. There are two exceptions, both Mikey's (22 November 2026). A computer zoomed to 400% may scroll down, never across. In a phone's browser tab, the page may scroll the little that the address bar needs, but not when installed or in [[the Android app|Ballad Falls/The Android app]].

There are four settings, and no more: the theme, "Lighter on processor", Mono and the letter keys' switch (Mikey, 23 November 2026, his one exception to three). Anything new is a pick, a sheet or a message, not another setting.

## Calm and plain

The music is cozy, like a nice coffee shop, Animal Crossing or the whimsy of Ocarina of Time, and the look should feel the same (`docs/PAINTER.md`). Some rules follow from that:

- **Plain over metaphor.** Of 20 directions for the next-loop picks, among them a café menu, dice, a radio and magnets, Mikey chose the quietest: one small line on Now Playing that opens a plain list. Themed metaphors read as gimmicks to him (`design/README.md`).
- **No theme on the name.** The look uses no motifs from the app's name, because the name may change, as Driftloom's did (13 October 2026).
- **No decorative art on Now Playing.** A loop's cover lives on the info card. Now Playing stays text and controls.
- **The bottom buttons have no lights or LEDs.** They only change their icon.
- **Plain characters only** in anything shown as a code or a name: letters, digits, `-` and `_`, and no emoji.
- **Exact values beside presets.** People want to pick exactly how many bars, so an exact control sits beside the presets. A label is optional where the value says what it is, such as "16 bars" or "70-85 bpm".

The app must also run smoothly on old Android phones and weak chips ([[Speed on phones|Ballad Falls/Speed on phones]]), so the look adds no heavy effects.

## Themes and type

The app has nine themes: Dawn, Ember, Tidal, Dark, AMOLED, Night Light, Nocturne, Abyss and Olive. Nocturne, a dark violet, is the default (`js/main.js`). The browser's bar and the Android app's system bars take the theme's color. The text is set in Inter, and a few titles in Space Grotesk. Both fonts are bundled with the app (`fonts/`).

## Two layouts

The final accessibility pass, item 114 (builds v196 to v198), settled two layouts. Upright, the card, the panel and the keys stack from top to bottom. On a phone on its side, under 520 px high and at least 480 px wide, the panel sits at the left and the card over the keys at the right. The reading order is the same both ways. The middle panel asks for its own height, 340, 300 or 240 px, and a view closes its gaps to fit instead of scrolling. A design is drawn for both layouts, and at the small phone sizes 360x640 and 320x568.

## Keys

The keys work as music players have them (item 122, build v211). Mikey chose "intuitive over accessible where the two pull apart" (23 November 2026). Space and K play, the arrows go to the next and previous loop (with Shift, a bar), Up and Down set the volume, M mutes, R and 1 to 5 roll the dice, a letter opens a view, Esc goes back, and ? lists them all. The letter keys' switch in Advanced turns off every key that is a lone letter, digit or symbol, as WCAG 2.1.4 asks.

## Accessibility

The app is held to WCAG 2.2 AA, the web's accessibility standard at its middle level, in every theme and in the system's forced-colors mode. `tools/a11y.mjs` holds it in CI: text has a contrast of 4.5:1 (3:1 when large), and marks and focus rings 3:1 ([[Measures and checks|Ballad Falls/Measures and checks]]).

- **State is a shape as well as a color.** Pressed is a ring, muted notes are rings, and off is one dimming to 0.55, never doubled.
- **Focus** is a 2 px ring around the whole control. A view that opens moves the focus to its way out, and a view that closes puts it back on the key that opened it.
- **Targets** are 44 px where there is room, and never under 24 px.
- **Text size** follows the root size, in the browser and in the Android app.
- **Reduced motion.** When the system asks for less motion, nothing in the app moves or fades. The Play key still darkens when pressed (`css/style.css`).

## How a design arrives

Mikey works on a design with other chatbots, and judges it by eye, from screenshots and contact sheets. A Painter session then brings it into the app. Since build v18 the design spec is baked from the app itself, and since 26 November 2026 no baked copy is kept: a session bakes one when it needs it ([[The design spec|Ballad Falls/History/The design spec]]).

Some screens work but are built plain and wait for a design. As of December 2026 they include the tempo, key, style and voices pickers of the New loops panel, the long piece on Now Playing, the Export view and the album from one seed. Not built at all are icons for new instruments, the Android app's splash screen and lock screen artwork, store artwork for Google Play and itch.io, and a name and logo for the engine (`docs/PAINTER.md`).

## Sources

- `docs/PAINTER.md`, `design/README.md`, `js/main.js` and `css/style.css` in the balladfalls repo, at `main` (568fd76, 12 December 2026).
- `docs/DECISIONS.md`: the line of 26 November 2026 on the baked spec.

## Weak spots

- `design/README.md` lists two open questions about the info card: it drops lesser lines when full, and at 130% text size and up it may cut off its last lines. The second was seen before item 119 changed the card and is marked unverified there. This page does not settle either.
- The note in `js/main.js` still calls the theme "one of the three settings". `docs/PAINTER.md` counts four since item 122, and this page follows it.

## See also

- [[The design spec|Ballad Falls/History/The design spec]]
- [[Codes, exports and screens|Ballad Falls/Why it was decided/Codes, exports and screens]]
- [[The Android app|Ballad Falls/The Android app]]
- [[Speed on phones|Ballad Falls/Speed on phones]]
