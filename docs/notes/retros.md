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

*None yet: the first is after 1.2.0.*
