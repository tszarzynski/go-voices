import App
import SwiftUI
#if os(macOS)
import AppKit
#endif

#if os(macOS)
/// The Kit window: the part being edited's drum kit, beside the main
/// window to keep open while you play. The core builds its view only while
/// it's open.
struct KitWindow: View {
    let view: ViewModel
    let send: (Event) -> Void

    static let id = "kit"

    var body: some View {
        Group {
            if let window = view.kitWindow {
                KitWindowContent(window: window, waves: view.waves, send: send)
            } else {
                GoKeys.panel
            }
        }
        .frame(minWidth: 820, minHeight: 520)
        .onAppear { send(.showKitWindow(true)) }
        .onDisappear { send(.showKitWindow(false)) }
    }
}

private struct KitWindowContent: View {
    let window: KitWindowView
    /// The wave picker, while it chooses a key's wave.
    let waves: WavePickerView?
    let send: (Event) -> Void

    var body: some View {
        VStack(spacing: 0) {
            header
            if let kit = window.kit {
                KitEditor(kit: kit, send: send)
            } else {
                EmptyMessage(text: message)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .background(GoKeys.panel)
        .tint(GoKeys.accent)
        .sheet(isPresented: Binding(get: { waves?.kit ?? false }, set: { if !$0 { send(.searchWaves(nil)) } })) {
            if let waves { WavePicker(picker: waves, send: send) }
        }
    }

    private var message: String {
        if let status = window.status { return status.message }
        return "\(window.title) isn't a drum kit. Pick a kit for this part to edit its drums here."
    }

    /// The part and kit, then Compare and Reset Kit, as the Edit panel's.
    private var header: some View {
        HStack(spacing: GoKeys.gap) {
            Text(window.title).goKeys(.title).lineLimit(1)
            Spacer(minLength: GoKeys.gap)
            if window.kit != nil {
                Button("Follow Keys") { send(.followKeys(!window.follow)) }
                    .buttonStyle(EditPadStyle(on: window.follow))
                    .help(tip(window.follow ? "Follow Keys: on, a key hit on the keyboard is shown." : "Follow Keys: off, the key shown stays while you play.", window.follow ? "Click to keep the key shown." : "Click to show each key you hit."))
            }
            Button("Compare") {}
                .buttonStyle(ComparePadStyle(on: window.comparing) { send(.compare($0)) })
                .help(tip("Compare: hear the kit as it was made.", "Hold to hear it without your changes; let go to hear them again."))
                .disabled(!window.compare)
                .inactive(!window.compare)
            Button("Reset Drum Kit") { send(.resetKit) }
                .buttonStyle(EditPadStyle())
                .help(tip("Puts every key back as the kit had it.", "Click to reset them."))
                .disabled(!window.edited)
                .inactive(!window.edited)
        }
        .padding(GoKeys.page)
    }
}
#endif

/// A kit: its keys across the top, as the keyboard's, each with its drum;
/// beneath, the key shown's waves and settings.
struct KitEditor: View {
    let kit: KitView
    let send: (Event) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            KeyboardPads(pads: kit.pads, whole: kit.whole, copied: kit.copied, send: send)
            ScrollView {
                KeySettings(kit: kit, send: send)
                    .padding(GoKeys.page)
            }
            .frame(maxWidth: .infinity)
        }
    }
}

/// The key shown: its name and Reset, its four waves in a grid of cards,
/// then its own settings two to a row, the envelopes among them.
struct KeySettings: View {
    let kit: KitView
    let send: (Event) -> Void

    private var shown: KeyPadView? { kit.pads.first(where: \.selected) }
    /// The width the settings have, to lay the waves out in.
    @State private var width: CGFloat = 0

    /// The four waves in one row where each gets its room, else two by
    /// two: never three and one left over.
    private var columns: [GridItem] {
        let room = 4 * GoKeys.s(440) + 3 * GoKeys.page
        let count = width >= room ? 4 : 2
        return Array(repeating: GridItem(.flexible(), spacing: GoKeys.page, alignment: .top), count: count)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.section) {
            HStack {
                Text(kit.title).goKeys(.title)
                Spacer(minLength: GoKeys.gap)
                if let shown {
                    Button("Copy \(shown.note)") { send(.copyKey(shown.key)) }
                        .buttonStyle(EditPadStyle())
                        .help(tip("Copies this key whole: its waves, envelopes, filter and name.", "Click to copy it, then paste it on another key, in this kit or another."))
                        .disabled(kit.groups.isEmpty)
                    Button(kit.copied.isEmpty ? "Paste" : "Paste \(kit.copied)") { send(.pasteKey(shown.key)) }
                        .buttonStyle(EditPadStyle())
                        .help(tip(kit.copied.isEmpty ? "Copy a key first." : "Makes this key \(kit.copied), as copied. Reset puts it back.", "Click to paste it here."))
                        .disabled(kit.copied.isEmpty || kit.groups.isEmpty)
                        .inactive(kit.copied.isEmpty)
                    Button("Reset \(shown.note)") { send(.resetKey(shown.key)) }
                        .buttonStyle(EditPadStyle())
                        .help(tip("Puts this key back as the kit had it.", "Click to reset it."))
                        .disabled(!shown.edited)
                        .inactive(!shown.edited)
                }
            }
            LazyVGrid(columns: columns, alignment: .leading, spacing: GoKeys.section) {
                ForEach(kit.waves, id: \.wave) { wave in
                    WaveCard(wave: wave, send: send)
                }
            }
            .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { width = $0 }
            // Two to a row, in order: an envelope pairs as any card does.
            ForEach(Array(stride(from: 0, to: kit.groups.count, by: 2)), id: \.self) { first in
                HStack(alignment: .top, spacing: GoKeys.page) {
                    ForEach(kit.groups[first ..< min(first + 2, kit.groups.count)], id: \.title) { group in
                        ControlGrid(groups: [group], send: send)
                            .frame(maxWidth: .infinity, alignment: .top)
                    }
                    if first + 1 == kit.groups.count {
                        Color.clear.frame(maxWidth: .infinity, maxHeight: 0)
                    }
                }
            }
        }
    }
}

/// One of a key's waves: on or off, the wave stepped or chosen, then its
/// level, tune and pan. Faded while it's off.
private struct WaveCard: View {
    let wave: KeyWaveView
    let send: (Event) -> Void

    /// Its switch, then its knobs.
    private var power: ControlView? { wave.group.controls.first }
    private var knobs: ArraySlice<ControlView> { wave.group.controls.dropFirst() }

    var body: some View {
        Card(title: wave.edited ? "\(wave.title) · edited" : wave.title) {
            VStack(alignment: .leading, spacing: GoKeys.page) {
                HStack(spacing: GoKeys.gap) {
                    if let power {
                        ChoiceCell(control: power, labelled: false) { send(power.set($0)) }
                            .fixedSize()
                    }
                    ToggleGroup {
                        Button { send(.stepKeyWave(wave: wave.wave, forward: false)) } label: { Image(systemName: "chevron.left") }
                            .buttonStyle(EditPadStyle(icon: true))
                            .help(tip("The wave before, in the list.", "Click to use it."))
                            .accessibilityLabel("Previous wave")
                        Button { send(.stepKeyWave(wave: wave.wave, forward: true)) } label: { Image(systemName: "chevron.right") }
                            .buttonStyle(EditPadStyle(icon: true))
                            .help(tip("The next wave, in the list.", "Click to use it."))
                            .accessibilityLabel("Next wave")
                    }
                    .fixedSize()
                    .inactive(!wave.on)
                    VStack(alignment: .leading, spacing: 0) {
                        Text(wave.name).goKeys(.row).lineLimit(1)
                        Text(wave.detail).goKeys(.readout, color: GoKeys.dim).lineLimit(1)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .inactive(!wave.on)
                    Button("Choose…") { send(.chooseKeyWave(wave.wave)) }
                        .buttonStyle(EditPadStyle())
                        .help(tip("Every wave the keyboard has.", "Click to search them by name and choose one."))
                        .fixedSize()
                }
                // As a card's settings: a cell each, the standard gap.
                HStack(alignment: .top, spacing: GoKeys.page) {
                    ForEach(Array(knobs), id: \.setting) { control in
                        Knob(control: control) { send(control.set($0)) } reset: { send(control.reset) }
                            .frame(width: GoKeys.s(70))
                    }
                    Spacer(minLength: 0)
                }
                .inactive(!wave.on)
            }
            .padding(GoKeys.page)
        }
        .contextMenu {
            Button("Reset \(wave.title)'s Wave") {
                send(.resetKeyControl(wave: wave.wave, control: .wave))
            }
            .disabled(!wave.edited)
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(wave.title)
    }
}

/// The kit's keys laid out as the keyboard's, whole octaves from the
/// lowest drum to the highest, scrolling across (the mouse wheel too):
/// each key its note, and its drum written down it; silver white keys and
/// dark black ones, the one shown lit, those with no drum dimmed. Hitting
/// a key on the keyboard shows it here, scrolled to.
private struct KeyboardPads: View {
    let pads: [KeyPadView]
    let whole: Bool
    let copied: String
    let send: (Event) -> Void

    static var white: CGFloat { GoKeys.s(52) }
    static var whiteHeight: CGFloat { GoKeys.s(176) }
    static var black: CGFloat { GoKeys.s(30) }
    static var blackHeight: CGFloat { GoKeys.s(104) }
    static var gap: CGFloat { GoKeys.s(3) }

    private var whites: [KeyPadView] { pads.filter { !$0.black } }
    private var blacks: [KeyPadView] { pads.filter(\.black) }
    private var shown: UInt8? { pads.first(where: \.selected)?.key }

    /// A black key's left edge: centred on the gap after the white keys
    /// before it.
    private func left(_ pad: KeyPadView) -> CGFloat {
        let before = CGFloat(whites.filter { $0.key < pad.key }.count)
        return before * (Self.white + Self.gap) - Self.gap / 2 - Self.black / 2
    }

    @State private var position = ScrollPosition()
    /// What of the strip is in view, and how wide it all is.
    @State private var visible: CGRect = .zero
    @State private var contentWidth: CGFloat = 0

    /// Key `key`'s left and right edges along the strip.
    private func span(_ key: UInt8) -> (CGFloat, CGFloat)? {
        if let black = blacks.first(where: { $0.key == key }) {
            let x = GoKeys.page + left(black)
            return (x, x + Self.black)
        }
        guard let index = whites.firstIndex(where: { $0.key == key }) else { return nil }
        let x = GoKeys.page + CGFloat(index) * (Self.white + Self.gap)
        return (x, x + Self.white)
    }

    /// Scrolls key `key` into view with two white keys' room beyond it, as
    /// little as that takes: not at all if it's already so; centred when
    /// `centre`.
    private func reveal(_ key: UInt8, centre: Bool = false) {
        guard let (low, high) = span(key), visible.width > 0 else { return }
        let room = 2 * (Self.white + Self.gap)
        var x = visible.minX
        if centre {
            x = (low + high) / 2 - visible.width / 2
        } else if low - room < visible.minX {
            x = low - room
        } else if high + room > visible.maxX {
            x = high + room - visible.width
        } else {
            return
        }
        x = min(max(0, x), max(0, contentWidth - visible.width))
        guard abs(x - visible.minX) > 0.5 else { return }
        if centre {
            position.scrollTo(x: x)
        } else {
            withAnimation { position.scrollTo(x: x) }
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            ScrollView(.horizontal) {
                ZStack(alignment: .topLeading) {
                    HStack(alignment: .top, spacing: Self.gap) {
                        ForEach(whites, id: \.key) { pad in
                            KeyboardKey(pad: pad, copied: copied, send: send)
                                .frame(width: Self.white, height: Self.whiteHeight)
                        }
                    }
                    ForEach(blacks, id: \.key) { pad in
                        KeyboardKey(pad: pad, copied: copied, send: send)
                            .frame(width: Self.black, height: Self.blackHeight)
                            .offset(x: left(pad))
                    }
                }
                .padding(.horizontal, GoKeys.page)
                .padding(.bottom, GoKeys.gap)
            }
            .scrollPosition($position)
            .onScrollGeometryChange(for: [CGFloat].self) { geometry in
                [geometry.visibleRect.minX, geometry.visibleRect.width, geometry.contentSize.width]
            } action: { old, now in
                visible = CGRect(x: now[0], y: 0, width: now[1], height: 1)
                contentWidth = now[2]
                // First laid out: the key shown in the middle.
                if old[1] == 0, now[1] > 0, let shown { reveal(shown, centre: true) }
            }
            #if os(macOS)
            .modifier(WheelScrollsAcross())
            #endif
            .onChange(of: shown) { _, key in
                if let key { reveal(key) }
            }
            if !whole {
                Text("Reading the rest of the kit…")
                    .goKeys(.detail, color: GoKeys.dim)
                    .padding(.horizontal, GoKeys.page)
            }
        }
        .padding(.top, GoKeys.page)
        .padding(.bottom, GoKeys.gap)
        .background(GoKeys.background)
    }
}

/// One key: its drum written down it, in the part a black key leaves
/// clear on a white one, its note at the bottom.
private struct KeyboardKey: View {
    let pad: KeyPadView
    let copied: String
    let send: (Event) -> Void

    private var lit: Pad { Pad.picked(true) }

    private var fill: Color {
        if pad.selected { return lit.base }
        if pad.black { return pad.drum ? GoKeys.control : GoKeys.panel }
        return pad.drum ? Pad.silver.base : GoKeys.keys
    }

    private var text: Color {
        if pad.selected { return lit.text }
        return pad.black ? GoKeys.text : Pad.silver.text
    }

    private var dim: Color {
        if pad.selected { return lit.dim }
        return pad.black ? GoKeys.dim : Pad.silver.dim
    }

    private var summary: String {
        guard pad.drum else { return "\(pad.note): no drum." }
        let choke = pad.choke > 0 ? " Choke group \(pad.choke)." : ""
        return "\(pad.note): \(pad.name).\(choke)"
    }

    /// On a white key, the room left of and right of the black keys beside
    /// it, where its name goes.
    private var clear: (leading: CGFloat, trailing: CGFloat) {
        guard !pad.black else { return (0, 0) }
        let covered = KeyboardPads.black / 2 - KeyboardPads.gap / 2
        let note = pad.key % 12
        let blackBefore = [2, 4, 7, 9, 11].contains(note)
        let blackAfter = [0, 2, 5, 7, 9].contains(note)
        return (blackBefore ? covered : 0, blackAfter ? covered : 0)
    }

    var body: some View {
        VStack(spacing: 2) {
            if pad.drum {
                Sideways() {
                    Text(pad.name)
                        .goKeys(.detail, color: text)
                        .fontWeight(.semibold)
                        .lineLimit(1)
                        .minimumScaleFactor(0.7)
                        .rotationEffect(.degrees(90))
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
                .padding(.leading, clear.leading)
                .padding(.trailing, clear.trailing)
            } else {
                Spacer(minLength: 0)
            }
            if pad.choke > 0 {
                // Its choke group: the keys sharing a number cut each other off.
                Text("\(pad.choke)")
                    .goKeys(.readout, color: text)
                    .lineLimit(1)
                    .padding(.horizontal, 4)
                    .background(pad.selected ? lit.dim.opacity(0.3) : GoKeys.panel.opacity(0.6), in: Capsule())
            }
            Text(pad.edited ? "\(pad.note)·" : pad.note)
                .goKeys(.readout, color: dim)
                .lineLimit(1)
                .minimumScaleFactor(0.6)
        }
        .padding(.vertical, GoKeys.tight + 2)
        .padding(.horizontal, 2)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(fill, in: RoundedRectangle(cornerRadius: GoKeys.radius))
        .contentShape(Rectangle())
        .onTapGesture { send(.selectKey(pad.key)) }
        .help(tip(summary, "Click to show it, or hit it on the keyboard. Right-click to copy, paste or reset it."))
        .contextMenu { KeyMenu(pad: pad, copied: copied, send: send) }
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(pad.selected ? [.isButton, .isSelected] : .isButton)
        .accessibilityAction { send(.selectKey(pad.key)) }
    }
}

/// Its content turned a quarter clockwise, to read top to bottom: laid out
/// as if the room it's given were turned too.
private struct Sideways: SwiftUI.Layout {
    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) -> CGSize {
        guard let content = subviews.first else { return .zero }
        let size = content.sizeThatFits(ProposedViewSize(width: proposal.height, height: proposal.width))
        return CGSize(width: size.height, height: size.width)
    }

    func placeSubviews(in bounds: CGRect, proposal _: ProposedViewSize, subviews: Subviews, cache _: inout ()) {
        guard let content = subviews.first else { return }
        let turned = ProposedViewSize(width: bounds.height, height: bounds.width)
        let size = content.sizeThatFits(turned)
        // Its top (once turned, its start) at the bounds' top.
        content.place(
            at: CGPoint(x: bounds.midX, y: bounds.minY + size.width / 2),
            anchor: .center,
            proposal: turned
        )
    }
}

#if os(macOS)
/// Over a view that scrolls across, a mouse wheel turned up or down
/// scrolls it across.
private struct WheelScrollsAcross: ViewModifier {
    @State private var over = Over()

    /// Whether the pointer is over it, read by the wheel's monitor.
    private final class Over {
        var inside = false
        var monitor: Any?
    }

    func body(content: Content) -> some View {
        content
            .onHover { over.inside = $0 }
            .onAppear {
                let over = over
                over.monitor = NSEvent.addLocalMonitorForEvents(matching: .scrollWheel) { event in
                    guard over.inside, abs(event.scrollingDeltaY) > abs(event.scrollingDeltaX),
                          let turned = event.cgEvent?.copy() else { return event }
                    let pairs: [(CGEventField, CGEventField)] = [
                        (.scrollWheelEventDeltaAxis1, .scrollWheelEventDeltaAxis2),
                        (.scrollWheelEventPointDeltaAxis1, .scrollWheelEventPointDeltaAxis2),
                    ]
                    for (down, across) in pairs {
                        turned.setIntegerValueField(across, value: turned.getIntegerValueField(down))
                        turned.setIntegerValueField(down, value: 0)
                    }
                    turned.setDoubleValueField(
                        .scrollWheelEventFixedPtDeltaAxis2,
                        value: turned.getDoubleValueField(.scrollWheelEventFixedPtDeltaAxis1)
                    )
                    turned.setDoubleValueField(.scrollWheelEventFixedPtDeltaAxis1, value: 0)
                    return NSEvent(cgEvent: turned) ?? event
                }
            }
            .onDisappear {
                if let monitor = over.monitor { NSEvent.removeMonitor(monitor) }
                over.monitor = nil
            }
    }
}
#endif

/// The kit's keys with a drum, as pads in rows: each its note and drum,
/// silver, lit when shown. Click one to show it; right-click to put it
/// back as the kit had it.
struct KeyPads: View {
    let pads: [KeyPadView]
    let copied: String
    /// The whole kit is back: else more pads are still coming.
    let whole: Bool
    /// As many to a row; else as many as fit.
    var columns: Int?
    let send: (Event) -> Void

    private var grid: [GridItem] {
        if let columns {
            return Array(repeating: GridItem(.flexible(), spacing: GoKeys.tight), count: columns)
        }
        return [GridItem(.adaptive(minimum: GoKeys.s(104)), spacing: GoKeys.tight)]
    }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            LazyVGrid(columns: grid, alignment: .leading, spacing: GoKeys.tight) {
                ForEach(pads.filter { $0.drum || $0.selected }, id: \.key) { pad in
                    KeyPad(pad: pad, copied: copied, send: send)
                }
            }
            if !whole {
                Text("Reading the rest of the kit…").goKeys(.detail, color: GoKeys.dim)
            }
        }
    }
}

private struct KeyPad: View {
    let pad: KeyPadView
    let copied: String
    let send: (Event) -> Void

    private var finish: Pad { Pad.picked(pad.selected) }

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(pad.edited ? "\(pad.note) · edited" : pad.note).goKeys(.readout, color: finish.dim)
            Text(pad.name)
                .goKeys(.row, color: finish.text)
                .lineLimit(1)
                .minimumScaleFactor(0.7)
        }
        .padding(GoKeys.gap)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(finish.base, in: RoundedRectangle(cornerRadius: GoKeys.radius))
        .contentShape(Rectangle())
        .onTapGesture { send(.selectKey(pad.key)) }
        .help(tip("\(pad.note): \(pad.name).", "Click to show it, or hit it on the keyboard. Right-click to copy, paste or reset it."))
        .contextMenu { KeyMenu(pad: pad, copied: copied, send: send) }
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(pad.selected ? [.isButton, .isSelected] : .isButton)
        .accessibilityAction { send(.selectKey(pad.key)) }
    }
}

/// A key's right-click menu: copy, paste, reset.
private struct KeyMenu: View {
    let pad: KeyPadView
    let copied: String
    let send: (Event) -> Void

    var body: some View {
        Button("Copy \(pad.note)") { send(.copyKey(pad.key)) }
        Button(copied.isEmpty ? "Paste" : "Paste \(copied) on \(pad.note)") { send(.pasteKey(pad.key)) }
            .disabled(copied.isEmpty)
        Divider()
        Button("Reset \(pad.note)") { send(.resetKey(pad.key)) }
            .disabled(!pad.edited)
    }
}

