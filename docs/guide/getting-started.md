# Getting started

## Download

Each version is on the [Releases](https://github.com/tszarzynski/go-voices/releases) page. It runs on Macs with Apple silicon or Intel and macOS 15 or later. The iPhone and iPad versions are on hold for now. A version for another platform, such as Windows, Linux or Android, can be built on request: [open an issue](https://github.com/tszarzynski/go-voices/issues) to ask.

## Open it the first time

The app isn't notarised by Apple, so macOS blocks it the first time you open it. To open it anyway:

1. Unzip it and move **GoVoices** to Applications.
2. Open it once. macOS won't let it run.
3. In System Settings › Privacy & Security, click **Open Anyway**.

Or run this in Terminal instead:

```sh
xattr -dr com.apple.quarantine /Applications/GoVoices.app
```

## Pair the keyboard

Pair the GO:KEYS in Audio MIDI Setup: choose Window › Show MIDI Studio, then Configure Bluetooth. After that, the app connects to it on its own, and connects again whenever the keyboard comes back.

The Devices button, top right, shows the connection: its light is green once the keyboard's connected, amber while it connects and red when it isn't, and its tooltip names it. Click it for the Devices sheet, where **Open MIDI Setup** takes you straight to Audio MIDI Setup.

![The Devices sheet's GO:KEYS card: the keyboard connected over Bluetooth, with Disconnect; Bluetooth, with Open MIDI Setup](../images/crops/keyboard-bluetooth.png)

## Play your first sound

Click any sound in the list. The keyboard switches to it straight away: the app sends a bank select (CC 0 and CC 32) and a program change on the chosen channel, which is channel 1 unless you change it.

Notes you're holding keep their old sound until you let go, so you can change sounds mid-phrase. The app turns on the keyboard's own Patch Remain setting for this.

Everything you set up is remembered between launches, and sent to the keyboard again when it connects.

!!! tip
    Hover over a tab or a knob in the app to see what it changes. **Help › Go:Voices Help** (⌘?) opens this guide.

## Make it yours

Two choices in the View menu change how the app looks, and it keeps them between launches:

- **Theme:** Red, like the keyboard's body, or Dark. Only the frame around the panels changes. In Dark, the selected part's amber is turned down a little so it doesn't glare.
- **Text Size:** Comfortable, or Compact to fit more on a smaller screen. ⌘− makes it smaller and ⌘= bigger (⌘+ works too).

![The same preset in both themes: on the left the Red theme, with a red frame around the lanes, the sidebar and the presets; on the right the Dark theme, with a dark frame and the selected part a slightly softer amber](../images/crops/themes.png)
