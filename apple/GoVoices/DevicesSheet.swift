import App
import SwiftUI

/// Devices: in cards. The GO:KEYS first: connecting and
/// pairing it, what's played (the channel), its tempo and keys; then the
/// P-6: its connection. The effects have their own sheet.
struct DevicesSheet: View {
    let view: ViewModel
    let send: (Event) -> Void
    let done: () -> Void

    #if os(iOS)
    private enum Page: Identifiable {
        case about
        var id: Self { self }
    }

    /// About, over the sheet.
    @State private var showing: Page?
    #endif

    var body: some View {
        VStack(spacing: 0) {
            SheetHeader(title: Wording.devices, done: done)
            Scroller {
                VStack(alignment: .leading, spacing: GoKeys.section) {
                    if let status = view.status {
                        StatusLine(status: status.message) { send(.dismissStatus) }
                    }
                    goKeys
                    ControlGrid(groups: view.keyboard ?? [], icon: { group in
                        switch group.icon {
                        case .tempo: Symbol.tempo
                        case .keys, .none: Symbol.keyboardEffect
                        }
                    }, send: send)
                    // Only while a MIDI device may lead the Looper (About).
                    if view.looper.external { p6 }
                    #if os(iOS)
                    // The Mac has these in its menus.
                    Card(title: Wording.appName, icon: Symbol.about) {
                        Rows {
                            CardRow(title: Wording.DevicesSheet.howItWorks) {
                                if let guide = URL(string: Wording.guide) {
                                    Link(Wording.DevicesSheet.help, destination: guide).buttonStyle(QuietButtonStyle())
                                }
                            }
                            CardRow(title: Wording.DevicesSheet.versionAndCredits) {
                                Button(Wording.DevicesSheet.about) { showing = .about }.buttonStyle(QuietButtonStyle())
                            }
                        }
                    }
                    #endif
                }
                .padding([.horizontal, .bottom], GoKeys.page)
            }
        }
        .goKeysWindow()
        #if os(macOS)
        // As tall as what it holds.
        .frame(width: WindowSize.devices)
        .fixedSize(horizontal: false, vertical: true)
        #else
        .sheet(item: $showing) { page in
            switch page {
            case .about: AboutView(externalMidi: view.looper.external, send: send)
            }
        }
        #endif
    }

    /// The GO:KEYS: the keyboards listed, pairing a Bluetooth one (and
    /// what a scan found), the channel it plays on, the Looper's timing with
    /// it, and stopping every sound, for notes that hang.
    private var goKeys: some View {
        let looper = view.looper
        return Card(title: Wording.goKeys, icon: Symbol.keyboard) {
            Rows {
                if view.devices.isEmpty {
                    Text(Wording.devicesHint)
                        .goKeys(.row, color: GoKeys.dim)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(GoKeys.page)
                }
                ForEach(view.devices, id: \.id) { device in
                    DeviceRow(device: device) { send(.toggleDevice(deviceId: device.id)) }
                }
                ForEach(view.bluetooth.found, id: \.id) { device in
                    DeviceRow(device: device) { send(.toggleDevice(deviceId: device.id)) }
                }
                CardRow(title: Wording.DevicesSheet.bluetooth, hint: Wording.bluetoothHint) {
                    Button(Wording.bluetoothAction) {
                        send(view.bluetooth.scanning ? .stopBluetoothScan : .startBluetoothScan)
                    }
                    .buttonStyle(QuietButtonStyle(on: view.bluetooth.scanning))
                }
                CardRow(title: Wording.DevicesSheet.midiChannel, hint: Wording.channelHint) {
                    ChannelMenu(view: view, send: send).fixedSize()
                }
                // The Looper's timing over Bluetooth, each set once by ear: with a
                // P-6 or without.
                CardRow(title: Wording.DevicesSheet.loopsEarly, hint: Wording.DevicesSheet.loopsEarlyHint(p6: looper.connected)) {
                    PadStepper(
                        text: Wording.DevicesSheet.ms(looper.delayMs),
                        down: looper.delayMs > 0 ? { send(.loop(.setDelay(looper.delayMs - 1))) } : nil,
                        up: looper.delayMs < looper.mostDelayMs ? { send(.loop(.setDelay(looper.delayMs + 1))) } : nil
                    )
                }
                CardRow(title: Wording.DevicesSheet.keysEarlier, hint: Wording.DevicesSheet.keysEarlierHint) {
                    PadStepper(
                        text: Wording.DevicesSheet.ms(looper.inputDelayMs),
                        down: looper.inputDelayMs > 0 ? { send(.loop(.setInputDelay(looper.inputDelayMs - 1))) } : nil,
                        up: looper.inputDelayMs < looper.mostDelayMs ? { send(.loop(.setInputDelay(looper.inputDelayMs + 1))) } : nil
                    )
                }
                CardRow(title: Wording.DevicesSheet.stopSound, hint: Wording.stopAllHint) {
                    Button(Wording.DevicesSheet.stop) { send(.stopAll) }
                        .buttonStyle(PadButtonStyle())
                        .help(Wording.DevicesSheet.stopTip)
                }
            }
        }
    }

    /// The P-6: connecting it, as a keyboard, or that none is plugged in.
    private var p6: some View {
        Card(title: Wording.p6, icon: Symbol.p6) {
            Rows {
                DeviceRow(
                    led: (view.p6?.state ?? .disconnected).led,
                    name: Wording.DevicesSheet.p6,
                    detail: Wording.DevicesSheet.p6State(view.p6),
                    action: view.p6?.action,
                    toggle: { if let id = view.p6?.id { send(.toggleDevice(deviceId: id)) } }
                )
            }
        }
    }
}

/// One device: its LED, name and state, and what tapping does, if
/// anything (with no P-6 plugged in, its row has no button).
private struct DeviceRow: View {
    let led: Color
    let name: String
    let detail: String
    var action: String?
    var toggle: () -> Void = {}

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            LedDot(color: led)
            VStack(alignment: .leading, spacing: 0) {
                Text(name).goKeys(.row).lineLimit(1)
                Text(detail).goKeys(.detail, color: GoKeys.dim)
            }
            Spacer(minLength: action == nil ? 0 : GoKeys.gap)
            if let action {
                Button(action, action: toggle)
                    .buttonStyle(PadButtonStyle())
            }
        }
        .rowInset()
    }
}

extension DeviceRow {
    /// A keyboard's row.
    init(device: DeviceView, toggle: @escaping () -> Void) {
        self.init(led: device.state.led, name: device.name, detail: device.detail,
                  action: device.action, toggle: toggle)
    }
}

/// The MIDI channel sounds are sent on.
private struct ChannelMenu: View {
    let view: ViewModel
    let send: (Event) -> Void

    var body: some View {
        FlatMenu(title: Wording.channel(view.channel), label: Wording.DevicesSheet.midiChannel) {
            ForEach(view.channels, id: \.self) { channel in
                MenuChoice(title: Wording.channel(channel), selected: channel == view.channel) { send(.setChannel(channel)) }
            }
        }
    }
}
