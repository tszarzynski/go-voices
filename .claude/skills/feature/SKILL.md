---
name: feature
description: Write a one-page spec for Go:Voices work over about an hour (a feature, a redesign, a cross-cutting change) and get the user's approval before building. Use when the user asks for something non-trivial, or says "plan", "spec", or "how would you do X".
---

# A one-page spec, approved before building

For work over about an hour. Small fixes skip it (CLAUDE.md, Definition of
done).

1. Read `docs/notes/status.md`, `docs/notes/decisions.md` and
   `docs/notes/invariants.md` for what bears on the work; read the code it
   touches. For anything the user hears, follow the note through
   `docs/guide/how-sound-is-made.md` first. Don't build anything yet.
2. Write the spec in the reply (not a file), at most a page:
   - **Outcome:** what the user will be able to do, in their words.
   - **Acceptance checks:** how we'll know, each a test, a check, or a step
     on the keyboard.
   - **Out of scope:** what this won't do.
   - **Approach:** the shape of it, the files it touches, what's reused.
   - **Invariants and decisions it touches:** by number (invariants 1–34,
     D-n); say if any would have to change.
   - **Design check:** for anything kept, identifying or copied across the
     app: what it's kept by (an id, never a name or a place); what a rename,
     a reorder or an older build does to it; which library or Apple part
     already does it. A fresh-context review of this before any code.
   - **Saved data:** what it changes in what's kept or sent, and what it
     does to settings and presets kept before it (none, or how they're
     converted, once); the snapshots it changes (D-57).
   - **Needs you:** each decision the user has to make (CLAUDE.md, "Who
     decides what"), with a recommendation and a default.
   - **Risks** and **size** (rough).
3. Wait for approval. Once approved, build without coming back unless
   something from the user's column comes up. Record new decisions in
   `decisions.md` (next free D-n) as they're made. Any text users read
   (docs, READMEs, Help) goes through the humaniser (`humanizer:humanizer`)
   before it's shown or committed.
