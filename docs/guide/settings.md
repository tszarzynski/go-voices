# Keyboard and app settings

## The Devices sheet

The Devices button opens a sheet with settings for the GO:KEYS as a whole:

![The Devices sheet: GO:KEYS, connected, with Disconnect, how to pair over Bluetooth, Open MIDI Setup, the MIDI channel and Stop sound; Tempo, at 120 BPM; and Keys, with velocity, its curve, master tune and transpose](../images/crops/keyboard-sheet.png)


- **GO:KEYS:** the MIDI keyboards the app can see and which are connected, Bluetooth pairing, the MIDI channel sounds are picked on (channel 1 unless you change it), the [Looper's timing](looper.md#timing-over-bluetooth) over Bluetooth, and **Stop Sound**, for notes that keep sounding: every note on every part stops at once, held ones too, and bend, modulation and the sustain pedal are let go. An effect's echoes may still fade out.
- **Tempo:** the BPM that synced LFO rates, layer delays and effects set to note values follow. Changing it, or recalling a preset, also sets the tempo on the GO:KEYS's display. The app does this by pressing the keyboard's tempo buttons for you, one BPM at a time, so a big change takes a second or two. On its own, the GO:KEYS plays an effect's note values at 120 whatever its tempo, so the app sends each one as the time or rate it works out to at this tempo (a delay at 1/4 is 500 ms at 120). Most delays can't go past 1.3 seconds, so a long note value at a slow tempo is cut there. Loop Mix plays at this tempo too.
- **Keys:** velocity (Real or Fixed), its curve, master tune and transpose. They're read from the keyboard and changed on it directly. They belong to the keyboard, so [presets](presets.md) don't keep them.

- **P-6:** there only while the Looper can be controlled by an [external MIDI device](looper.md#external-midi-device): whether the P-6 is connected, with a button to disconnect it or connect it again.

## The app

- **Text size:** View › Text Size, Comfortable or Compact (⌘− and ⌘=, or ⌘+).
- **Theme:** View › Theme, Red (like the keyboard's body) or Dark. See [Make it yours](getting-started.md#make-it-yours).
- **Help** (⌘?) opens this guide in your browser; **About** is in the app menu. Its Experimental section switches on control of the [Looper](looper.md#external-midi-device) from an external MIDI device.
