# Design system

The one reference for how Go:Voices looks. The code is in
`apple/GoVoices/Design/`; this page says what's there and the rules for
using it. Why each decision was made is in [the visual review](notes/visual-review.md).

**The rule:** a screen uses only what's here. A colour, size, opacity,
line, symbol or word that repeats is a constant here; UI that repeats is a
component here. A value used by one component only is a named constant in
that component, with a line saying what it's for, never a bare number.

## Tokens (`Theme.swift`, `GoKeys`)

### Colour

| Token | Use |
|---|---|
| `background` | The list, the Looper's stage |
| `panel` | The strips above and below it, cards |
| `control`, `controlPressed` | Wells: knob faces, fields, quiet buttons |
| `inset` | A readout or graph set into a card |
| `line` | 1-point borders between controls |
| `text`, `selectedText`, `dim`, `faint` | Text, from loudest to least |
| `accent` | The red: the body, recording, a destructive or warning state |
| `wineRing` | A round button's ring on the page (the Looper's tracks) |
| `green`, `amber`, `red` | LEDs, the favourite star |

Each colour has one meaning:

- **Silver** picks out what's chosen or playing.
- **Lit (orange)** is the one selected thing: the part, the layer, the track.
- **Wine** is the keyboard's own colour for its pads and buttons: effect
  blocks.
- **Red** (`accent`) is recording, or something that warns.

Colours are written only in `Theme.swift` and `Pads.swift`.

### Pads (`Pads.swift`)

`Pad` is a dotted finish: `silver`, `wine`, `lit`, `litDark` (the Dark
look's lit) and `unlit` (a pad not lit, as the Loop Mix pads when dark).
Each finish has its own `base`, `text` and `dim`, so text on a pad is always
`pad.text` or `pad.dim`. `PadFill(pad:)` draws one, and `Pad.picked(_:)`
gives lit when picked and silver when not.

### Spacing

One scale. Every gap and inset is one of these:

| Token | Points | Use |
|---|---|---|
| `joined` | 3 | Pads joined in a group; a line's inset |
| `tight` | 4 | An icon to its text; a heading to its hint |
| `gap` | 8 | Between controls in a row; a heading to its card; inside wells and cards |
| `page` | 12 | Every panel's edge; a lane's text from its end |
| `section` | 24 | Between sections and groups |
| `frame` | 10 | The red between panels |

Sizes: `row` (32), `cell` (70), `target` (24), `lane(selected:)`,
`settingsHeight` (every settings card's minimum, so cards side by side
match). Every size goes through `s(_:)` and every text size through `t(_:)`,
so the Compact and Comfortable text sizes scale everything.

### Corners

- `radius` (4) is used for everything inside a panel.
- `panelRadius` (12) is used for a panel, and for a diagram's rounded passages.

### Opacity

| Token | Value | Use |
|---|---|---|
| `wash` | 0.15 | A tint behind: a graph's fill, a range's lane |
| `faded` | 0.3 | A diagram's rest, so the path picked leads |
| `disabled` | 0.4 | What can't be used yet |
| `off` | 0.55 | What's off but shown whole: an off layer, a muted part, a block that does nothing |
| `pressed` | 0.7 | A button held down |

### Lines

| Token | Use |
|---|---|
| `hairline` (1) | Borders and dividers |
| `ring` (1.5) | Round buttons' rings, dotted lines, curves |

Dotted lines (`Dotted`) are always silver. A diagram highlights by fading
the rest, never by a solid or thicker line.

### Text (`GoKeysText`, `.goKeys(_:color:)`)

| Role | Use |
|---|---|
| `display` | A window's large title |
| `part` | A part's name, large |
| `title` | A sheet's title |
| `heading` | A card's heading |
| `row` | A list row |
| `name` | A name in a lane or card |
| `button` | Button text |
| `label` | An upper-case label |
| `detail` | Small print in words: a category, a state |
| `readout` | Values and numbers, monospaced |
| `tick` | Note names on a drawn keyboard |

Icons use `GoKeysIcon` (`round`, `control`, `inline`, `mark`). Symbols come
from `Symbol` and words from `Wording`, never as inline strings.

### Windows (`WindowSize`, `Cards.swift`)

Every window's size is set in one place.

| Window | Least | Opens at |
|---|---|---|
| Main | the tree, list and Edit panel (`GoKeys.windowMin`) × 600 | 1320 × 880 |
| Effects, Editor (Layers and Kit) | 980 × 520 | 1100 × 780 |
| Looper | 980 × 520 | 1100 × 620, short because its seven tracks are fixed |
| About, Devices, a wave's picker | 400, 520 and 420 wide | |

Tool windows share their sizes: at least 980 × 520, opening at 1100 wide
and 780 tall, so they resize alike. A tool window takes
`.toolWindow(WindowSize.x)` on its view and `.defaultSize(WindowSize.x)` on
its scene.

## Components

| Component | Use |
|---|---|
| `PadButtonStyle` | Whatever changes the sound or the song, or saves it: an action, a choice or a switch (silver while on), as the keyboard's pads. Wine; `pad: .silver` where it heads silver items |
| `QuietButtonStyle` | Getting about, nothing more: tabs, opening a window, About, Done, scanning |
| `RoundButtonStyle` | A round icon button: the selected lane's switches; on the page (`page`) |
| `IconButtonStyle`, `LaneButton` | A bare icon on a lane; round on the selected lane |
| `StarButton`, `LedDot`, `StatusLine` | Favourite, a status LED, a device's state |
| `FlatMenu`, `MenuChoice`, `MenuToggle` | Menus and right-click items |
| `Knob`, `ChoiceCell`, `ControlGrid`, `CellLabel` | Settings controls in a card |
| `PadStepper` | − value + on pads: an octave, the P-6's timing |
| `Card`, `CardRow`, `Well`, `Rows` | Cards and their wells (`minHeight: GoKeys.settingsHeight`) |
| `WindowHeader`, `SheetHeader`, `WindowCard`, `.stage(inset:)` | Every window's header and layout, the same in each but the main one. A header's buttons are all compact, a label `gap` from its pads |
| `PartHeading` | A part's "[n] Sound Category", everywhere a part is named |
| `SearchBox`, `EmptyMessage`, `Note`, `EditedMark` | Search, an empty state, a footnote, an edited value |
| `DottedOutline`, `.settingsRule()` | The dotted outline; the vertical dotted rule beside settings panels |
| `PadFill`, `MiniZones` | A pad's finish; a preset's zones drawn small |
| `.panel()` | A panel's colour and round corners. Round by drawing, never by masking (`clipShape`) something that scrolls: the mask is redone at every frame |
| `KeepKey` | Opens a window the user didn't ask for by name (the Looper, for a preset with loops): the one they're in keeps the keyboard |
| `Scroller` | Every scroll view, so scroll bars change in one place. `fills: true` in the main window: scrolling doesn't have the window measured again. What it holds takes `.scrolledPage()` (or `.listRow`), whose right inset is less where an always-shown scroll bar has room of its own |
| `RowList` | A long list of equal rows (sounds, presets): draws only those in view and reuses them, so fast scrolling stays smooth. Not a `LazyVStack`, which builds each row anew |
| `.goKeysWindow(on:)`, `.panel()` | A window's ground; a panel set into the body |

## Rules

- **Each view reads only what it shows** (invariant 33). A window's root
  reads its fields from `ViewStore` and passes values down; views take
  values and `send`, never the store or the whole model from the app's
  body. Menu items whose titles change are small views reading only that.
  The main window still takes the whole model, for now (`status.md`).

- **Pads change things; quiet buttons get you about.** No popovers and
  no system steppers: settings live in a card, in a window or sheet.
- **One lit thing.** Only the selection is lit (orange). Everything else
  that's on is silver.
- **Part numbers are always `[n]`,** in square brackets, never in rings or
  badges.
- **The Edit panel's headings are words alone,** no icons, Layers and
  Effects too.
- **Settings cards share one minimum height** (`GoKeys.settingsHeight`).
  Cards side by side always match.
- **No borders and no amber in pictures.** Diagrams use fills, and pick out
  with silver.
- **Repeated live information is fine.** A row's own state shown on every
  row isn't noise.
- **Faded on a lit pad is muddy.** Something that's selected stays at full
  strength, even when it's muted.
- **A switch is a label plus one Off/On pad,** silver on On, and only for
  a real on/off. Two or three values are a choice row or a menu; actions
  such as Play stay wine, their state shown in a readout or by something
  that moves (the Looper's beat dots), not both.
- **Diagram lines stay dotted.** A path is picked out by fading the other
  lines, never by a solid or thicker line.
- **Round buttons** follow the keyboard's panel. On the page they're a wine
  ring around a cream symbol, filled cream while on. Record fills red while
  it records. When disabled, only the symbol fades, so a row's rings stay
  even.
