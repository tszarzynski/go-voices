import App
import SwiftUI

/// Devices: in cards, as Help is. The GO:KEYS first: connecting and
/// pairing it, what's played (the channel), its tempo and keys; then the
/// P-6: its connection and timing. The effects have their own sheet.
struct DevicesSheet: View {
    let view: ViewModel
    let send: (Event) -> Void
    let done: () -> Void

    #if os(iOS)
    private enum Page: Identifiable {
        case help, about
        var id: Self { self }
    }

    /// Help or About, over the sheet.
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
                    keyboards
                    playing
                    ControlGrid(groups: view.keyboard ?? [], icon: { group in
                        group.controls.contains { $0.setting == .part(.tempo) } ? Symbol.tempo : Symbol.keyboardEffect
                    }, send: send)
                    p6
                    #if os(iOS)
                    // The Mac has these in its menus.
                    Card(title: Wording.appName, icon: Symbol.about) {
                        Rows {
                            CardRow(title: "How it works") {
                                Button("Help") { showing = .help }.buttonStyle(QuietButtonStyle())
                            }
                            CardRow(title: "Version and credits") {
                                Button("About") { showing = .about }.buttonStyle(QuietButtonStyle())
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
            case .help: HelpView()
            case .about: AboutView()
            }
        }
        #endif
    }

    /// The keyboards listed, then pairing a Bluetooth one (and what a scan
    /// found).
    private var keyboards: some View {
        Card(title: "Keyboards", icon: Symbol.keyboard) {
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
                CardRow(title: "Bluetooth", hint: Wording.bluetoothHint) {
                    Button(Wording.bluetoothAction) {
                        send(view.bluetooth.scanning ? .stopBluetoothScan : .startBluetoothScan)
                    }
                    .buttonStyle(QuietButtonStyle(on: view.bluetooth.scanning))
                }
            }
        }
    }

    /// How sounds are played: the channel; and stopping every sound, for
    /// notes that hang.
    private var playing: some View {
        Card(title: "Playing", icon: Symbol.playing) {
            Rows {
                CardRow(title: "MIDI channel", hint: Wording.channelHint) {
                    ChannelMenu(view: view, send: send).fixedSize()
                }
                CardRow(title: "Stop sound", hint: Wording.stopAllHint) {
                    Button("Stop") { send(.stopAll) }
                        .buttonStyle(PadButtonStyle())
                        .help(tip("\(Wording.Item.stopSound): every note on every part stops now, held or not.", "\(Wording.tap), or press ⌘., when notes hang."))
                }
            }
        }
    }

    /// The P-6: whether it's connected, and its timing with the GO:KEYS
    /// over Bluetooth, each delay set once by ear, as the tempo is.
    private var p6: some View {
        let looper = view.looper
        return Card(title: "P-6", icon: Symbol.p6) {
            Rows {
                HStack(spacing: GoKeys.gap) {
                    LedDot(color: (looper.connected ? DeviceState.connected : .disconnected).led)
                    VStack(alignment: .leading, spacing: 0) {
                        Text("Roland P-6").goKeys(.row).lineLimit(1)
                        Text(looper.connected ? "Connected · leads the Looper's clock" : "Connect it with a USB cable for the Looper.")
                            .goKeys(.detail, color: GoKeys.dim)
                    }
                    Spacer(minLength: 0)
                }
                .padding(.horizontal, GoKeys.page)
                .padding(.vertical, GoKeys.gap)
                .frame(minHeight: GoKeys.row)
                CardRow(title: "Loops play early", hint: "For the Bluetooth delay: raise it if loops lag the P-6, lower it if they rush.") {
                    PadStepper(
                        text: "\(looper.delayMs) ms",
                        down: looper.delayMs > 0 ? { send(.loop(.setDelay(looper.delayMs - 1))) } : nil,
                        up: looper.delayMs < .max ? { send(.loop(.setDelay(looper.delayMs + 1))) } : nil
                    )
                }
                CardRow(title: "Keys record earlier", hint: "How late the GO:KEYS' notes come: raise it if what you record from the keys plays back late, lower it if early.") {
                    PadStepper(
                        text: "\(looper.inputDelayMs) ms",
                        down: looper.inputDelayMs > 0 ? { send(.loop(.setInputDelay(looper.inputDelayMs - 1))) } : nil,
                        up: looper.inputDelayMs < .max ? { send(.loop(.setInputDelay(looper.inputDelayMs + 1))) } : nil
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
        FlatMenu(title: Wording.channel(view.channel), label: "MIDI channel") {
            ForEach(view.channels, id: \.self) { channel in
                MenuChoice(title: Wording.channel(channel), selected: channel == view.channel) { send(.setChannel(channel)) }
            }
        }
    }
}
