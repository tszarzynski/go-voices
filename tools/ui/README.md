# Driving the Mac app

Small command-line helpers for driving Go:Voices from a terminal: for
screenshots for the docs and for checking a change in the running app.
They post mouse and key events and read the app's accessibility tree, so the
terminal needs Accessibility (System Settings › Privacy & Security). They
don't need Automation (AppleScript to System Events).

`just ui-tools` builds them into `target/ui-tools/`.

| Tool | Does |
|---|---|
| `wins` | lists the app's windows: id, layer, title, x, y, width, height |
| `ax list` · `ax tree <title> [depth]` · `ax press <title> <label>` · `ax set <title> <label> <value>` · `ax menu <menu> <item>…` | reads, presses and sets the app's controls; picks menu items. No pointer: use these first |
| `click X Y [2|r]` | (these three take the user's pointer for a moment, then put it back) clicks, double-clicks (2) or right-clicks (r) at screen points |
| `drag X1 Y1 X2 Y2` | drags (a knob, a lane's end) |
| `scroll X Y DY` | scrolls by lines (negative is down) |
| `type "text"` · `type --key N [cmd\|shiftcmd]` | types into the focused field, or presses a key code (37 L, 6 Z, 125 ↓, 53 Esc) |
| `crops.py <dir>` | the docs' close-ups: crops screenshots, dimming round what a page talks about |

Tips:
- `open` the app first so its window is active; otherwise clicks and keys
  go nowhere.
- `screencapture -x -o -l <window id>` captures one window (ids from
  `wins`); it's twice the screen points, so halve to get click positions.
- The first click in a list after focus changes is often swallowed: click
  once to prime it.
