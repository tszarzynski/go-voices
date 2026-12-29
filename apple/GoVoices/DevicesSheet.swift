import App
import SwiftUI

/// Devices: in cards. The GO:KEYS first: connecting and
/// pairing it, what's played (the channel), its tempo and keys; then the
/// P-6: its connection and timing. The effects have their own sheet.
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
                    // The Looper's, only while it's switched on.
                    if view.looper.on { p6 }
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
            case .about: AboutView(looperOn: view.looper.on, send: send)
            }
        }
        #endif
    }

    /// The GO:KEYS: the keyboards listed, pairing a Bluetooth one (and
    /// what a scan found), the channel it plays on, and stopping every
    /// sound, for notes that hang.
    private var goKeys: some View {
        Card(title: Wording.goKeys, icon: Symbol.keyboard) {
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
                CardRow(title: Wording.DevicesSheet.stopSound, hint: Wording.stopAllHint) {
                    Button(Wording.DevicesSheet.stop) { send(.stopAll) }
                        .buttonStyle(PadButtonStyle())
                        .help(Wording.DevicesSheet.stopTip)
                }
            }
        }
    }

    /// The P-6: whether it's connected, and its timing with the GO:KEYS
    /// over Bluetooth, each delay set once by ear, as the tempo is.
    private var p6: some View {
        let looper = view.looper
        return Card(title: Wording.p6, icon: Symbol.p6) {
            Rows {
                HStack(spacing: GoKeys.gap) {
                    LedDot(color: (looper.connected ? DeviceState.connected : .disconnected).led)
                    VStack(alignment: .leading, spacing: 0) {
                        Text(Wording.DevicesSheet.p6).goKeys(.row).lineLimit(1)
                        Text(Wording.DevicesSheet.p6State(connected: looper.connected))
                            .goKeys(.detail, color: GoKeys.dim)
                    }
                    Spacer(minLength: 0)
                }
                .padding(.horizontal, GoKeys.page)
                .padding(.vertical, GoKeys.gap)
                .frame(minHeight: GoKeys.row)
                CardRow(title: Wording.DevicesSheet.loopsEarly, hint: Wording.DevicesSheet.loopsEarlyHint) {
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
            }
        }
    }

}

/// One keyboard: its LED, name and state, and what tapping does.
private struct DeviceRow: View {
    let device: DeviceView
    let toggle: () -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            LedDot(color: device.state.led)
            VStack(alignment: .leading, spacing: 0) {
                Text(device.name).goKeys(.row).lineLimit(1)
                Text(device.detail).goKeys(.detail, color: GoKeys.dim)
            }
            Spacer(minLength: GoKeys.gap)
            Button(device.action, action: toggle)
                .buttonStyle(PadButtonStyle())
        }
        .padding(.horizontal, GoKeys.page)
        .padding(.vertical, GoKeys.gap)
        .frame(minHeight: GoKeys.row)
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
