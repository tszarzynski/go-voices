# How the app is built

Go:Voices is a Rust core with a thin shell on top, one for each platform; today there's the Mac's. The core, built with [Crux](https://github.com/redbadger/crux), makes every decision: what to send to the keyboard and when, what to keep, what Undo puts back, and what the screen shows. The Mac app's shell, in SwiftUI, opens devices, passes MIDI packets through, runs timers and draws what the core hands it.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "architecture.svg"
</div>

## The parts

- **The core** (`shared/`) holds the app's state and its logic: parts, sounds, layers, effects, presets and Undo. It also encodes every MIDI message and paces them (`shared/src/app/outgoing.rs`).
- **The catalogue** (`catalogue/`) is the GO:KEYS's 1,408 sounds and 33 drum kits, their waves and tags, and the search. Like the core, it builds without the standard library.
- **crux-midi** handles MIDI devices: connecting, the queue that sends one message every 10 ms, and putting SysEx replies back together. It's a separate library, shared with other projects.
- **The bridge** (`shared_ffi/`) is generated with BoltFFI. It carries events into the core and effects and the view out, and generates the Swift types the shell uses.
- **The Mac app** (`apple/`) is the SwiftUI shell.

## The shell and the core

The shell tells the core what happened: a knob turned, a reply came from the keyboard, a timer fired. The core updates its state and answers with effects, the things the shell should do: send these MIDI bytes, start a timer, save the settings, draw the screen again. The shell does them and reports what came of them as new events.

<div class="gv-diagram-scroll" markdown="0">
--8<-- "crux-loop.svg"
</div>

Because the decisions are in the core, tests can drive the whole app through a fake shell, against a simulated GO:KEYS (`shared/tests/app/`).

## Another platform

A shell for another platform attaches to the same core, through the same bridge, with types generated for its language. It has the same few things to do:

- find and open MIDI devices, and pass packets both ways;
- run timers;
- limit how often a fast control, such as a knob, reports while it's dragged (the Mac shell's `Throttle`: every 40 ms);
- load and save the settings;
- draw the view the core hands it, and send the core what the user does.

How the core talks to the keyboard is in [The GO:KEYS over MIDI](../go-keys-midi.md#how-the-app-talks-to-the-keyboard).
