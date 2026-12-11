#!/bin/sh
# Claude Code Stop hook (.claude/settings.json): before an agent hands back,
# the source checks of the invariants pass, and code changed in the working
# tree comes with its notes. Blocks once; a second stop goes through, so it
# never loops.
input=$(cat)
[ "$(printf '%s' "$input" | jq -r '.stop_hook_active // false')" = "true" ] && exit 0
cd "$(git rev-parse --show-toplevel)" || exit 0

block() { jq -n --arg r "$1" '{decision: "block", reason: $r}'; exit 0; }

if ! out=$(just invariants 2>&1); then
  block "just invariants fails: fix it before handing back (docs/notes/invariants.md).
$out"
fi

# The notes' size budgets (CLAUDE.md, "Keep the notes small").
over=""
for budget in CLAUDE.md:150 docs/notes/status.md:200 docs/notes/decisions.md:300; do
  file=${budget%:*}; most=${budget#*:}
  lines=$(wc -l < "$file" | tr -d ' ')
  [ "$lines" -gt "$most" ] && over="$over $file ($lines lines, budget $most)"
done
if [ -n "$over" ]; then
  block "Over the notes' size budget:$over. Move finished items out, archive old decisions or tighten the wording (CLAUDE.md, \"Keep the notes small\")."
fi

changed=$(git status --porcelain | cut -c4-)
code=$(printf '%s\n' "$changed" | grep -E '^(shared|catalogue|looper|apple/GoVoices)/' | head -3)
notes=$(printf '%s\n' "$changed" | grep -E '^(docs/notes/(status|decisions)\.md|CHANGELOG\.md)$')
if [ -n "$code" ] && [ -z "$notes" ]; then
  block "Code changed (e.g. $(printf '%s' "$code" | tr '\n' ' ')) but none of docs/notes/status.md, docs/notes/decisions.md or CHANGELOG.md did. Update whichever the change touches (Definition of done, CLAUDE.md), or say why none applies."
fi
exit 0
