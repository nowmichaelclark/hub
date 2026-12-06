# Platforms and how the work ran

**Platforms and how the work ran** explains the decisions about devices, the Android app, the new name and the way sessions worked on Ballad Falls before and at 1.0 (25 November 2026). It is a subpage of [[Why it was decided|Ballad Falls/Why it was decided]]. As of 29 November 2026 the repo's `docs/DECISIONS.md` keeps only the lines that still bind. Much of the process below ended with the repo's slim of 26 November, which follows Broken Friends' habits.

## Devices and platforms

- **Platforms, one phase each** (12 October 2026). The native Android app on F-Droid comes first, from the same [[Rust core|Ballad Falls/The core]] with the web screens inside it. [[Google Play|Background/Android changes for game developers]] comes later, and so does an itch.io desktop release for people who run it locally. There is no iOS app for now because of Apple's yearly developer fee, but the core must make iOS and macOS easy if that changes. It was his first multi-platform app, so the brain and hands carried as much of it as they could. The website stays on the same core. Chromium is not a requirement: the page plays in Firefox, and only the test tools use Chromium.
- **The app may pick [[Lite|Ballad Falls/Speed on phones]] on slow devices** (2 November 2026, item 87b). He said yes, as long as the listener can switch it back. His older Lenovo tablet is about the lowest device he expects to support. The Moto G Power at full quality was accepted by the brain the same day: 27.9% of the deadline at worst, on one loop of four. On 3 November 2026 he heard the automatic switch on his devices and said its fade and the loop from the top "doesn't bother" him. The Moto stayed on full and the tablet moved to Lite. A proper crossfade waits for phase 3, which removes the page's note hand-over.
- **Plain lines instead of workarounds** (7, 10, 11 and 22 November 2026). A browser that cannot run the core gets one plain line, rather than a JavaScript synth kept as a fallback. A browser too slow even on Lite gets one too. No workaround is asked of the listener, such as GrapheneOS's JIT toggle, and there is no render-ahead cushion or lower tier (item 100). On 11 November 2026 he shortened both lines, and on 22 November 2026 he kept "Please refresh." as it was.
- **Android's cover and key** (18 and 22 November 2026). He wanted the Now Playing notification to show the loop's cover, not the app's icon (session 28). He installed the APK from #420 (107c) and said "it works perfectly" on the native core. He chose to sign the APK with his own key, with reproducible builds on F-Droid. On 25 November 2026 the key was made on his computer and stored in the repository's secrets, since "I don't want to have to sign releases via my linux machine".
- **Broken Friends, the one proof game** (24 October 2026). He dropped Luanti, OpenRCT2 and Stardew Valley and kept [[his own Godot game|Broken Friends]]. The game's own plans call it "Driftloom's most important proof game" (its decision 0016). On 1 November 2026 he said the game need not update to the new core soon, since it "is already working great". Games that fit are chill ones, such as Animal Crossing, point-and-click and turn-based, where music follows the time of day, weather, place, season or turn.

## The new name and 1.0

- **A surprise at 1.0** (11 November 2026). The name, the domain and the Android release id stayed out of the public repo, so the testers' app did not change its name before 1.0. On 18 November 2026 he bought the domain on Cloudflare and said the name may be in the repo itself.
- **A new repository, the old one frozen** (18 November 2026). There was no GitHub rename. After the go, the old repository was to be frozen with the tag `driftloom-final`, and main with its tags and full history copied into a new public one, with the old one archived (read-only) at 1.0. Sessions 31a and 31 ran there. The domain went on a new Worker built from the new repository.
- **The release set-up** (25 November 2026). The new repository is `nowmichaelclark/balladfalls`, the Worker is `balladfalls`, and the release id is `com.balladfalls.app` (the domain reversed, plus `.app`, proposed by the brain). The old address's Worker is deployed on launch day by Mikey's steps in `docs/notes/for-mikey.md`. His ten minutes on the Moto with the screen off, and the icon on his phone, no longer held session 31.
- **1.0 go** (brain B5, 25 November 2026), at v218: every item's yardsticks met, the nightly green on every target, and item 115 closed by his ears.

## Merging and waiting

- **Long runs never hold a merge** (10 and 25 November 2026). The same rule appears on the parent page. The slow renders ran nightly until 1.0, with a plan to bring them back as merge gates at 1.0. On 25 November 2026 he asked "can we skip any long waits and save those for nightly checks?", and that plan was dropped.
- **The checks come from CI** (17 November 2026, session 10, #405). The gate is the `core` and `docs` workflows green on a PR's last commit. The `longform` workflow runs on a PR that moves what a loop plays, and holds it to main's table: "kept every check main kept". Heavy checks never run side by side on his machine: they need about 7 GB.

## No longer binding

- 12 October 2026: the Rust move of 3 October 2026 had the generator wait for the words. He said "the words will never fully settle", so the port stopped waiting.
- 12 October 2026: "Anything may break". Share codes, saved loops and albums could break while the app was in testing. The frozen codes of 25 November 2026 replaced this.
- 12 October 2026: a new brain chat for the core. Done.
- 13 October 2026: the JavaScript synth retires at the end of phase 3. Done; `js/` has no synth.
- 26 October 2026: phase 2 takes the sequencer, because Broken Friends needs a loop from a seed with no JavaScript. And the port is proven note for note against exact hashes of every decision (item 77). Both done.
- 18 November 2026: the export workflow's `long` job. First "wait, except for small changes", then "I don't think we need to keep waiting", and on 25 November 2026 never. Also on 18 November 2026: "You should be able to merge any once they are green as well, yes?" The merge policy now covers this.
- 17 November 2026: sessions from 17 on ran as four chains (long pieces, export, codes, Android), two hands sessions at a time, each in its own worktree. 24 November 2026: hands sessions ran as threads of the claude.ai Driftloom project, and the next brain ran in Claude Code cloud sessions on his other account while he was low on usage. He asked the brain to oversee the rest, with only the icon for his eyes.
- 8 November 2026: ears sessions that do not measure his records ran in the cloud. 26 November 2026: the Ears role folded into Research.
- 10 November 2026: long runs on Fable 5.2, with a hands session running the road to 1.0 item after item.
