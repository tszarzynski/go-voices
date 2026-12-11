---
name: ui-shot
description: Drive the running Go:Voices Mac app (click, type, drag, menus) and take screenshots or crops, using tools/ui. Use to check a UI change yourself, to set up state for a device check, or to make docs images.
---

# Drive the app and take screenshots

1. `just ui-tools` (builds `tools/ui/` into `target/ui-tools/`). The terminal
   has Accessibility; AppleScript to System Events is refused, so don't use
   it.
2. `just apple run` if code changed; otherwise `open` the built app
   (`apple/build/DerivedData/Build/Products/Debug/GoVoices.app`) so its
   window is active. Keys and clicks to an inactive window go nowhere.
3. `target/ui-tools/wins` gives each window's id and frame (screen points).
   `screencapture -x -o -l <id> out.png` captures one window at twice the
   points; scale coordinates back before clicking.
4. **Leave the user their laptop.** Never take it unasked: before
   anything that moves the pointer, types, or brings the app to the front
   (`click`, `drag`, `scroll`, `type`, `open`, `just apple run`), say what
   and for how long, and wait for the user's yes, each time. The pointer is theirs: act with
   `ax press`, `ax set` and `ax menu` first, which don't touch it; `click`,
   `drag`, `scroll` and `type` only for what AX can't reach (they borrow the
   pointer or the keyboard focus, then put the pointer back). Read state
   with `ax tree` rather than a screenshot after every step; screenshot
   only what needs eyes. Chain steps in one command. Prime a list with one
   click before the click that matters. Usage: `tools/ui/README.md`.
5. Docs images: crop with `sips` or `tools/ui/crops.py`. Images follow the
   docs rules: no Looper or P-6 on published pages while it's behind its
   switch; menus are see-through, so take them over a plain background.
6. Put screenshots in the session scratchpad; only finished docs images go
   in `docs/images/`.
