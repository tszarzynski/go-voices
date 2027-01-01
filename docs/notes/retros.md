# Retros and corrections

Notes for the retro after each release (CLAUDE.md). Two parts: the
corrections log, filled in as we go, and one short entry per retro.

## Corrections log

Every correction the user gives the agent, added when it happens: the date,
what was corrected, and what changed because of it (a rule, a check, a
skill, or nothing yet). A correction that comes back a second time becomes
a check or an invariant (CLAUDE.md). The first retro counts these for
"corrections repeated".

| Date | Correction | Repeat? | What changed |
|---|---|---|---|
| 2026-12-10 | Be quick with the screenshots | | Nothing yet |
| 2026-12-10 | Drive the app yourself, you have the permissions to click | yes (twice) | `restart-app-myself` memory; `/ui-shot` skill; `tools/ui/` |
| 2026-12-10 | Use the helper we already have, don't write a new one | | Helpers committed to `tools/ui/` |
| 2026-12-10 | Why a Mac build? Skip it when it can't matter | yes (twice) | Rule in CLAUDE.md, "Mac build only when it can matter" |
| 2026-12-10 | Work on a separate branch, commit and continue | | Git rule in CLAUDE.md |
| 2026-12-10 | Don't track typing as an Undo step (it left Undo on with nothing to undo) | | Field Undo done the macOS way (first responder) |
| 2026-12-11 | Recording a loop needs the clock playing: my steps said only "click ●" (which arms) | | `/device-check`: steps for the Looper written there |
| 2026-12-11 | Leave the preset (don't undo the test setup after a check) | | `/device-check`: ask before putting the setup back |
| 2026-12-11 | A question needs the context to decide it, not only technical details (asked whether to remove `tools/loop-test` by explaining ALSA and midir, not what the tool was for) | | CLAUDE.md, "Asking": why it exists, what it's used for, what each answer leads to |
| 2026-12-11 | Ask what behaviour the user wants before building a to-do: I took "go ahead" on the knob-drag Undo item as settling which drags end a step, though that's something the user sees | | CLAUDE.md "Asking", "Questions first" |
| 2026-12-11 | The question about drags was unclear: a human has limited memory and needs context; describe the current and the new flow, with pros and cons | yes (twice, with 10 Dec's "context to decide") | CLAUDE.md "Asking": the flow now and each option's, pros and cons, user's words |
| 2026-12-11 | Always ask questions first: I started building option A while the user's own question (throttling) was still open | yes (twice, with "ask what behaviour" above) | CLAUDE.md "Asking": every open question answered before any code. A rule, not a check: no hook can tell a question was due; the next retro looks at the count of questions per feature instead |
| 2026-12-11 | Never take over the laptop (pointer, keys, the app in front) without warning the user and getting their yes; I dragged a knob unasked | | CLAUDE.md rule; `/ui-shot` step 4; `restart-app-myself` memory |
| 2026-12-11 | "The LFO is not connected to anything": my check step set an LFO to Step without a depth, so nothing could be heard | yes (twice, with the Looper's "click ●" steps) | `/device-check` step 3: trace the sound path before writing the steps |
| 2026-12-11 | Text users read (docs, READMEs, Help) always goes through the humaniser; I ran it only when asked | | CLAUDE.md, Definition of done item 4; `/feature` and `/release` name it |
| 2026-12-11 | Presets kept an effect's type by its place in the app's list, guarded only by a code comment: reorder the list and every saved preset plays another effect ("extremely bad programming") | | Presets keep Roland's type number (D-53); a review of the app for other saved positions |
| 2026-12-11 | My fix plan's step 3 (serde renames on the app's own types) was "a workaround, not a solution": guards and pinned names are a second line; fix the design, look for how Rust does it and for crates first | yes (the same day: guards in place of design) | The saved format kept apart from the app's types (D-54); a type for 7-bit bytes and the core refusing writes (D-55); declared cases, not catch-alls (D-56); a process proposal to the user |
| 2026-12-11 | The process proposal "feels a little bit weak as it depends on you following the rules": habits and checklists offered where a check that runs without me was possible | yes (third that day: guards, workarounds, now habits, in place of mechanisms) | D-57: snapshots of what's kept and sent, a commit-msg hook and CI step refusing changes to either without a reason, mutation tests over the settings code; habits only as a third line |
| 2026-12-11 | (Found by the review, not the user) I "verified" the catch-all lint check by its message, not its exit status: it printed the error and passed; three more of my new checks were vacuous in CI or brittle | | A check is verified by its exit status, failing and passing, locally and as CI runs it; fixed (the review's findings 1, 3, 4, 5) |
| 2026-12-11 | (Found by the review, not the user) I "verified" the catch-all lint check by its message, not its exit status: it printed the error and passed; three more of my new checks were vacuous in CI or brittle | | A check is verified by its exit status, failing and passing, locally and as CI runs it (CLAUDE.md, Definition of done 1, from 16 Dec); fixed (the review's findings 1, 3, 4, 5) |
| 2026-12-12 | "I do not care about this. Right now we are not adding new effects yet. Right now we are making sure you do not fuck up again": I raised a question about the next feature (older builds and new effect types) while the work was the safety net, and asked it abstractly | | Questions only about the work in hand; one about later work waits for it, in `status.md` |
| 2026-12-12 | "I do not care about this. Right now we are not adding new effects yet. Right now we are making sure you do not fuck up again": I raised a question about the next feature (older builds and new effect types) while the work was the safety net, and asked it abstractly | | Questions only about the work in hand; one about later work waits for it, in `status.md` (CLAUDE.md, "Asking", from 16 Dec) |
| 2026-12-14 | "when i play filler that has one part while playing 3 part scene i would expect it to come back and play all 3 parts": the Fill scene stopped the bass and chords. I took "a track with no clip in a scene keeps playing" from a summary, never checked it (every scene has a slot on every track, and an empty one stops its track), and no test launched the Fill scene over a playing band | | A preset's scenes played through the Looper in a test before saying they work |
| 2026-12-15 | "do not put behaviour in name. things like \"backing\" should be an attribute and no need to take ids from other things really": my preset-groups spec worked a preset's group out from its id ("backing-" prefix) and kept a link to the app preset it came from | | What a thing is, or how it behaves, is an attribute of its own, never read from its name or id |
| 2026-12-15 | "too many simple red pad sounds … loads of sounds with simple effect applied. you could go more creative than this"; Jazz Split like the keyboard's own Lounge kit, Glass Rhodes like the Air sounds, Funk Clav "very silent kinda useless": I filled a gap list with one sound and one effect each, checked them only against the presets, not the keyboard's own sounds, and left an auto wah closed | | A new preset has an idea of its own beyond a sound and an effect (parts that play together, effects in a row, a layer edit), differs from the keyboard's own sounds and the presets kept, and has every effect open enough to be heard without the pad |
| 2026-12-15 | "dubstep sounds nothing like it, no wobble just overdrive": the effect defaults were Roland's raw bytes, not the app's slots, so a rate or time set as a note went nowhere (the wobble, Talking Lead's sync, Gated Saw Pad's gate, Reggae's echoes) | | The generator refuses a slot an effect type lacks; a test checks each built-in preset's effect slots |
| 2026-12-15 | "not sure that bpm actually controls it": I said the keyboard's tempo would move the wobble; its panel tempo is Loop Mix's, not the performance tempo synced rates follow (go-keys-midi.md, Tempo). Read the notes before telling the user how the keyboard behaves | | Nothing yet |
| 2026-12-15 | "How come you wrote UI in such a lame way?": the app's body and the menus read the whole view model, so every render (each Looper bar) rebuilt the menu bar and the Window menu jumped. Written so from the first commit; the menus came to depend on it 6–10 Dec; no check looked at what a render redraws | | D-63; invariant 33 (`just invariants`, `ViewStoreTests`) |
| 2026-12-15 | "Always separate please if we have multiple sessions running": I'd edited a note in the folder another session was working in | | CLAUDE.md, "Another session in the repo: always a worktree of your own" |
| 2026-12-16 | "all sound roughly the same", then "still a bit samey": the three grooves. Every part was chopped short and all shared one drum build; my first pass changed only the patterns | No | A genre's identity is texture first (held or chopped, dry or roomy, each its own drums), then rhythm: change those first |
| 2026-12-16 | "why did you build all from single groove Electrodisco? we have more available": I built every groove on one template for convenience, flattening real instrument sounds to one wave each; it made them samey and, rewriting every layer, sent enough to hang the keyboard | Yes (samey) | Start from the real sound closest to the part and add only what it lacks; read the sound first |
| 2026-12-16 | "lacks a kick" (dub techno), "lacks drums" (trip-hop): I kept Roland's drum layers as made, but their kicks sat two octaves down or swept down an octave on every full step, under the sub; I hadn't read what each layer's LFO2 did to pitch and filter | No | A layer's every modulation is read before it's reused, and a kick sits above the sub |
| 2026-12-16 | "Rebuild": asked to rebuild from `main`, I skipped it as notes-only, citing the skip-the-build rule | related to 10 Dec's "Why a Mac build?", the other way round | CLAUDE.md, "Mac build only when it can matter": one the user asks for is always done |
| 2026-12-16 | "what do you mean. ther is alwasy an echo": in a by-ear probe I changed a hidden setting and asked whether echoes "come back", a change the user couldn't hear or place | No | By-ear probe steps flip A and B every few seconds, each named, and ask only "does it change" (`tools/probes/mfx_tempo.py ab`) |
| 2026-12-16 | "for fucks sake, how many times do we have to fix it really?": the sidebar lost Sound Presets, Backing Tracks and Drafts again. `main`'s build shares the settings, doesn't know the factory mark and drops it when it saves; the 1.2.0 conversion only covered format 1, and I'd asked a question instead of fixing the cause I'd found | No | Replaced on 18 Dec: each mark carries the preset's id and is matched by it alone (`classics::follow`, tested); a library saved by `main`'s build before the merge is a two-copies risk on the user's Mac only, accepted ("is that a real bug?"). When a fix keeps coming undone, find what undoes it before asking |
| 2026-12-16 | "why the fuck the library only knows the name when we have fucking IDS for everything?": the app's presets in a library carried kind and draft but not their id (my reading of D-69's "no link", meant for copies saved as new), so every fix since matched by name and broke on renames | Yes (the marks, earlier today) | The app's presets carry their id in their mark; matching is by id only. Anything that recognises a record keeps its id, never its name |
| 2026-12-18 | "what the fuck tou ar etalking about?": the review's findings explained in code terms (format numbers, invariant 6, v2/v3) | Yes ("explain in normal human language", same day) | Explain what the user would see happen, with the two app copies named as they know them; code terms only if asked |
| 2026-12-16 | (Found by an audit of the notes, at the user's word) Parallel branches took the same numbers: `presets` had its own D-58 to D-63 and invariant 32, all used on `main` for other things; status.md had gone stale in places (commit counts, a done item, a finished section) | | `presets` renumbered (D-64 to D-69, invariant 34) on `presets-renumber`; `tools/checks/numbers.sh` in `just` fails a branch whose numbers mean something else on `main`; status.md tidied, mutation testing's history in `plans/` |
| 2026-12-29 | "maybe think a little bit harder", then "you are wrong again": the app's Tempo didn't move a groove. I gave a held note as the cause without checking it; the P-6 was connected, and while it's connected its tempo leads and the app's Tempo is set aside (D-71). The user found it. I hadn't asked what was connected | Yes (15 Dec: read the notes before telling the user how the keyboard behaves) | Given twice, so due a check, to agree at the retro: before an answer about tempo or sound, ask or read what's connected (P-6, Looper) and search `go-keys-midi.md` and `hardware.md`; say a cause is a guess until it's checked |
| 2026-12-29 | "another very bad bug on your side": the renames (D-75) renamed the app's presets by their earlier name at every launch and at the Looper switched on, not once, so a person's own choice of an earlier name was overwritten, mid-session with no Undo step (invariant 8). Found by the code review, not by me or my tests: I tested one launch, never a second, nor a rename back | Yes (16 Dec: the sidebar's groups lost again; settings changed at launch without a test of the launch after) | Anything done to the person's data at launch is done once and remembered in the settings; its test launches twice and renames between. To agree at the retro: a check for it |
| 2026-12-29 | "as i already said we do not care about migrations at all. so keep it simple": told "i do not really care about migration logic", I still put two migration rules in the spec (unchanged copies dropped, then 1.2.0 name matching), each asked about in turn | Yes (same conversation, twice) | When the user rules a kind of work out, the spec leaves out every piece of it; say once what that costs, don't offer it back piece by piece |
| 2026-12-16 | "Remove that looper help button": I added a Looper Help menu item, a thing the user sees, and reported it as decided without them | | Nothing yet: CLAUDE.md already puts what the user sees in their column; proposing it first was the rule |
| 2026-12-29 | "for fuck's sake. stop over complicating things when i do not ask you for. ask questions intead. there is no fucking liunk betewen demo pressets and my prests": the app presets copied into the settings by earlier builds turned up in Yours, as I'd read every kept copy as the person's; asked why, I proposed a new rule (drop the unchanged copies) with options, instead of asking what they meant | Yes (third time today: complexity added unasked) | An app preset is never the person's, a kept copy included. When the right behaviour isn't clear, ask one short question; never answer a "why" with a new mechanism |
| 2026-12-29 | "the fuck you are talking about? plain english please?": a question about the copies in Yours given in file formats, marks and lists 1.2.0 kept | Yes (plain English asked for earlier today) | A question to the user names only what they see in the app and what would change there; no formats, ids or file details |
| 2026-12-29 | "i still see 117": the build I opened for review (b0387c9) read the app's marked copies as the person's and saved them back without marks, so the fix after it found nothing to ignore; I'd checked the older 1.2.0 settings, not the newest the app reads | No | Before opening a build that changes what's kept on the user's own settings, back them up; check a fix against what the app actually reads (the newest key) |
| 2026-12-29 | "plese remember in the future not to reimpllent things that can be used": I hand-wrote UUID formatting, parsing and a SplitMix64 generator for preset ids instead of using the `uuid` and `rand_chacha` crates | No | A general-purpose mechanism (ids, randomness, parsing, encoding) comes from a standard library or crate, proposed as a dependency, never hand-rolled |
| 2026-12-29 | (found by the review, not the user) the cleanup of the user's settings removed their four demo songs, which D-64 had made theirs on 16 Dec ("my own presets"); restored from the backup | No | Before removing anything from the user's data, check decisions.md for what's theirs; a back-up first, every time |
| 2026-12-29 | "when i say keep it simple i mean keep the code simple and clear, not ignore the review findings": I skipped three review findings (7, 10, 13) as "keeping it simple" | No | "Keep it simple" is about the code; a review finding is fixed or answered with a reason, never dropped for scope |
| 2026-12-29 | "you already messed up a couple of times in that regard. i do not want to have the same problem again when we may break user data and have to introduce migrations": the saved presets' ids (numbers, then UUIDs) and the app's marked copies each changed what was kept, and needed conversions or broke the user's library | Yes (16 and 29 Dec: kept data changed without a plan for what was already kept) | With no conversions any more, a change to what's saved is designed so every later build reads it; a review of the saved types for that before 1.3.0 ships format 2, its rules into invariant 30 and checks |
| 2026-12-29 | "the text was supposed to say what filter does from juno documentation. what did you put in?": asked for the filter types' descriptions "in documentation", I didn't find them in the repo and wrote my own from the app's tooltip, saying only that I'd shortened it | Yes (the second time today for not asking when the source wasn't there: the cause of the tempo bug) | When a source the user names can't be found, say so and ask for it before writing anything; text said to come from Roland's manuals is quoted from them, with its page |
| 2026-12-29 | "i asked for a simple effect description under Type dropdown. that is all. nothing more": "all filters should have descriptions … next to the dropdown" meant the effect types (the user's "filters"), and I built lines under every filter-type menu, in three places, without asking which dropdown | Yes (the third time today for not asking when the request was open to two readings) | When a request names a thing two parts of the app could be ("filter", "type"), ask which, with a picture or the screen's words, before building; build only what was asked |
| 2026-12-29 | "please do not build the app as i am working on other branch and need previews, just ask first": I ran `just apple run` after each change, replacing the copy the user was using for another branch's previews | No | Ask before `just apple build`, `just apple run` or `just apple test` whenever the user may be using the app; CLAUDE.md's "quit and reopen the app yourself" waits for a yes |
| 2026-12-29 | "you can really try harder please", "why are we using hiphop kit?": Jungle's bass and kit picked by name, unheard; Jungle Bass (a wave with an 808 kick on it, so a long note dies) twice made louder before its waves were read, then swapped for a saw that didn't fit | Yes (the same day, sounds picked by name for the backing tracks) | Before a sound goes in a track, read its waves (`sound-waves.tsv`) and use what's been heard in the notes; a kit made for the style first; say which picks are unheard guesses |
| 2026-12-29 | "you keep repeating yourself. not very original. first please really learn how proper jungle drums work. you keep using the same pattern all the time": every jungle and drum and bass version reused one Amen and one two-step loop | Yes (the same day, a second correction on these tracks) | A new drum part starts from how the style is played (research first: edits, rushes, displacement, bar-by-bar variation), never from a loop already in `songs.py`; say what was learned and what's a guess |
| 2026-12-29 | "the drum lines are getting better but they have bugs": the fills struck a drum a 32nd after a held sixteenth of it, two lines struck Hard Bop's kick at once, and Trap's hat rolls did the same; nothing checked the written notes, only that each drum sounds on its kit. Also "liquid and jungle sound very similar": two tracks of one genre built from the same kit, chord colour and lineup. | The song tool tidies every clip (one strike at a time, each note ended before its drum is struck again) and refuses a drum struck again while held; tracks of one genre differ in kit, key, chord colour, bass and lineup before they reach the user. |
| 2026-12-29 | "jungle roni size style does not work like this. the bass line works with the kick… the drums sound like garage band… the drums are very basic and mechanical. maybe learn to work with velocities or do more research": a bass riff written apart from the kick, and drums at four fixed loudnesses dead on the grid, written from memory of the style rather than from how it is played. | Research how the style is played (velocities, timing, how bass and kick lock) before writing a track; the song tool to write drums with accents, ghost-note shapes and timing, not a few fixed levels. |
| 2026-12-29 | "the bass and kick should work together not against each other": I read "works with the kick" as the bass on every kick, so they struck together and fought; the style has them answer each other. | Asked what a style term means in sound when it can be read two ways; the song tool refuses a Jungle bass note with a kick (but the one) or a snare. |
| 2026-12-29 | "ah you simply do not get it i am afraid": round after round of Jungle guessed from words and averages, with no reference of the sound, never converging. | When a sound isn't converging after two rounds, stop guessing: get a reference to measure, or offer versions to pick between by ear (as with the RipGroove bass, 5 Dec). |
| 2026-12-29 | "also you can simply ask more questions": I guessed at the sound round after round instead of asking what the user hears and wants. | Ask: when a sound isn\'t landing, ask one specific question at a time about what they hear (which part, too much or too little of what) before changing it. |
| 2026-12-30 | "i think you also got it wrong from the clip. should be multiple kicks not snares": measuring by frequency band took a kick's click for a snare, and I wrote what the numbers said without saying how sure they were. | When measuring a mix, say which readings are uncertain (kick and snare share the click range) and ask before writing them as fact. |
| 2026-12-30 | "did i ask for full checks?": I took "sounds good" on one change as the track finished and started the full checks and a commit, which cost the user time while tuning. | While tuning by ear, the full checks and the commit wait until the user says the track is done. |
| 2026-12-30 | The review found Liquid Funk's Rhodes silent in three scenes: "same" after an empty slot had copied the silence, the slip made twice (Drum and Bass's pad that morning), and five more lanes in Trance and Synthwave. | "same" now means the last clip written in its lane; the tool refuses a "same" with nothing before it. |
| 2026-12-30 | (found by me, not the user) asked to merge `backing-round-1`, I ran `git merge --ff-only` in the shared `~/Sites/go-voices` folder; another session had switched it to its new branch `tidy-gapped-kits` after my check, so its branch moved, not main, and I reported main merged. Fixed by moving main by name; the other session's edits untouched | No | Fast-forward main by name (`git merge-base --is-ancestor main X && git branch -f main X`), never `git merge` in the shared folder; check main is where it should be before saying it's merged |
| 2026-12-30 | "Something looks odd": the Looper's rows with no part had lost their buttons but not their names, so the grid looked broken off | | Name and buttons go together: such a row shows its slots alone |
| 2026-12-30 | "That is not what i meant": I took "hide the names but keep the grid" as hiding only the words, built it and reopened the app, when it meant the name blocks and buttons gone and the slots kept | | Nothing yet (CLAUDE.md "Asking" already says to ask when a request can be read two ways) |
| 2026-12-30 | "This does not need a test": I gave ↑ ↓ passing over the Looper's blank rows its own type and test file, and broke it on purpose to prove the test | | Test and type out, the logic two lines in the window; no rule changed yet |
| 2026-12-30 | "Please think instead of asking random questions": full screen scrolling was sluggish; I shipped three guesses as fixes and asked mouse or trackpad, when the recording already showed 60 frames a second with the app idle | | The cause was the search field's blinking cursor, which holds a full screen window to 10 frames a second (`SteadyCursor`); asking for the full rate did nothing and is out. Found once I measured what the user described (window against full screen, frames on the screen and not callbacks) and changed one thing at a time. Do that first: reproduce it, then fix, and the fix measured the same way before "try it" |
| 2026-12-30 | "Maybe we should use an existing list component": I wrote `RowList` before timing Apple's | yes (memory: use libraries) | Both of Apple's timed, neither better; ours kept |
| 2026-12-31 | "we do not have icons in panel (layers, effects) we keep this heading simple": my review of the panel's spacing hadn't noticed that two of its headings had icons and the rest none | | Icons out; design system, Rules |
| 2026-12-31 | "the P6 is large and does not mean much … simply say that the playback is controlled by external device": asked whether GO:KEYS in the Looper's header was useful, I took that name out and argued for keeping the other, just as unexplained | | A line saying what it means, small, in its place |
| 2026-12-31 | "i do not understand the question": I asked whether to remove "fix 2" in code terms (a cache, text splicing, a scanner) with a table of milliseconds, never saying in plain words what a save does or what the fix changed | | Asked again from what the user sees: what a save is, what each fix does, why one no longer earns its code. CLAUDE.md "Asking" already says words the user sees, not code |
| 2026-12-31 | "why all this takes so long?": during the GO:KEYS checks I ran `just` and `just check-nostd` and committed after every result, and looked up controls before each step, so the user waited minutes between 20-second steps | | Results noted as they come, one commit with the checks at the end; controls looked up for the whole round before the first step |
| 2026-12-31 | "there is no temperament setting and no arabic value": I named a control (Temperament) and a value (Arabic) from memory of Roland's manuals, not from the app | | Every control and value named in a step is the app's own word, read from `words.rs`, `part.rs` or the guide first |
| 2026-12-31 | "why every tie you update a markdown file it takes so much time?" (second time today, after "why all this takes so long?"): I ran the full `just` and then `check-nostd` again (which `just` already runs) for every notes-only commit | | CLAUDE.md: notes-only commits run `just check` (seconds); `just` before a push or tag |

## Retros

One entry per release, newest first. Measures from the corrections log, the
changelog and git:

- **Corrections repeated:** rows marked as repeats since the last retro.
- **Bugs found after merge:** fixes to work already in `main`.
- **Questions asked per feature,** and how many were real decisions (the
  user's column in "Who decides what").
- **Time to release:** from the last release's tag to this one's.

Then: what slowed us, what went wrong, what to change. Each change is a
rule, a check or a skill added, or one removed that isn't earning its cost.

### Next retro: agenda

(none yet)

### 1.3.0 (31 December 2026; retro 1 January 2027)

- **Corrections repeated:** 68 logged since 1.2.0; four came back three or
  more times: questions in code terms, not plain words (about 6); building
  more than asked (about 5); full checks and builds nobody asked for
  (about 4); guessing at sounds instead of asking (about 5).
- **Bugs found after merge:** about 4 in `main` (the renamed presets, the
  sidebar's groups lost again, "i still see 117", the Looper's blank
  rows). Not exact: no commit said it fixed `main`, as 1.2.0's retro asked.
- **Questions per feature:** never counted; dropped as a measure.
- **Time to release:** 20 days (11 to 31 Dec), 367 commits.

What slowed us, in the user's words: "we spent loads of time because of
your shortcuts and bad design decisions. last release i feel was mostly
about fixing things and refactoring more than adding new features" (effects
by list position, D-59; presets by name, then the renames bug; the whole
view model read, D-63; UUIDs and a list written by hand; the saved format
redone). The agenda's topic, making shortcuts, is the same one. What went
wrong: "slow iterations, too many full checks in places that weren't
necessary and made me wait a lot. w want good quality and safety but time
is precious too".

Changed ("adopt all four"): checks by stage in CLAUDE.md (iterating, only
the tests of what changed; a merge, `just` once; a push or tag, `just` and
the Mac build); a design check, reviewed fresh before code, for anything
kept, identifying or copied (CLAUDE.md and `/feature`); every commit says
`Fixes-main: none` or the commit it fixes, checked by the commit-msg hook
(`tools/checks/says-why.sh`), so bugs after merge are counted from git;
"questions per feature" dropped.

### 1.2.0 (11 December 2026)

- **Corrections repeated:** 2 of 8 (drive the app yourself; skip the Mac
  build when it can't matter), both already rules.
- **Bugs found after merge:** about 3 in `main` (parts not silenced, ⌘Z
  taken by fields, overlay scroll bars reverted); most fixes came from
  reviews before merge. Not counted exactly: from now on, a fix to work
  in `main` says so in its commit.
- **Questions per feature:** not recorded; counted from now on.
- **Time to release:** 3 days (8 to 11 Dec), 171 commits.

What slowed us, in the user's words: "the ui driving slowed us the most,
you move the cursor very slowly and it is blocking me from using my
laptop"; also "unnecessary builds and slow pipeline", mostly addressed
already (Mac build only when it can matter, faster tests, dependency
opt-level). What went wrong: "nothing went wrong". "Who decides what":
no change.

Changed: `/ui-shot` acts through AX first (`ax press`, the new `ax set`,
`ax menu`), which leaves the pointer alone; the pointer helpers put the
user's pointer back; state is read with `ax tree`, screenshots only for
what needs eyes.
