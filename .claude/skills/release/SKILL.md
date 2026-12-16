---
name: release
description: Prepare and publish a Go:Voices release, at the user's word - changelog to release notes, checks, merge state, push and tag. Use when the user says to release, tag, or push a version.
---

# Release, at the user's word

Pushing and tagging are the user's decisions (CLAUDE.md); the settings make
Claude Code ask before `git push` and `git tag`.

1. **Ready?** `docs/notes/status.md`, "Next release": every item done, or
   the user drops it. Say plainly what's still open.
2. **Notes:** turn `CHANGELOG.md`'s Unreleased section into
   `docs/releases/vX.Y.Z.md` in the style of the earlier ones (a one-line
   summary, New / Changed / Fixed, plain words, a link to the previous
   release). Leave out what's behind the Experimental switch. Move those
   lines under a new `## X.Y.Z (date)` heading in `CHANGELOG.md` and start
   an empty Unreleased. Run the humaniser (`humanizer:humanizer`) on the
   notes before showing them.
3. **Version,** as 1.1.0 did (`git show --stat f0368ed`): `version` in
   `shared`, `catalogue` and `shared_ffi`'s `Cargo.toml` (then `Cargo.lock`
   follows), `MARKETING_VERSION` in `apple/project.yml`, and the "Release
   notes" link in `mkdocs.yml`'s nav to the new file.
4. **Checks:** `just`, `just check-nostd`, `just apple build`. All must pass.
   Then `just mutants` (about 40 minutes): each change it lists in
   `target/mutants/mutants.out/missed.txt` gets a test, or is one known not
   to change behaviour (`docs/notes/plans/mutation-testing.md`). It covers
   Undo, its history, what's sent and the settings' format only; the rest
   of the core is `status.md`'s open question, "Mutation testing".
   Keep a file this release writes: the formats snapshot's JSON as
   `shared/tests/fixtures/settings-format-N-from-X.Y.Z.json`, with a test
   in `formats.rs` that loads it and finds every value (as the 1.2.0 ones
   do). `just invariants` refuses a tag without one.
5. **Show the user** the notes and the commits since the last tag, and
   the presets: those published since the last tag (the diff of
   `app__classics__the_published_presets_are_as_snapshotted.snap`) and the
   drafts left out (`"published"` missing in `shared/data/classics.json`,
   invariant 34); wait for their word.
6. **Push and tag:** `git push origin main`, then `git tag vX.Y.Z` and
   `git push origin vX.Y.Z` (the Mac app workflow builds the release from
   the tag and the notes).
7. **After:** tick the release in `status.md`; ask for the five-minute retro
   (CLAUDE.md) and record what comes of it.
