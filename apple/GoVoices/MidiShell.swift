import App
import CoreMIDI
import os
#if os(macOS)
import AppKit
#endif

extension Logger {
    /// The app's log, in one of its categories.
    init(goVoices category: String) {
        self.init(subsystem: "com.tszarzynski.govoices", category: category)
    }
}

let midiLog = Logger(goVoices: "midi")

/// The core's effects, over CoreMIDI, timers and `UserDefaults`: sending,
/// pairing on iOS and settings among them.
///
/// It only moves packets: what arrives goes to the core as raw Universal
/// MIDI Packet words, and what the core transmits is UMP words already,
/// sent as they are. Framing, reassembly, merging and pacing are the
/// core's (crux-midi), paced with the timers here.
///
/// USB and Bluetooth LE keyboards are both ordinary CoreMIDI devices once
/// paired (macOS: Audio MIDI Setup; iOS: the system sheet `Pairing`
/// presents). Device ids given to the core are the CoreMIDI unique ids of
/// their sources, as strings; sounds go to the destination of the same
/// entity.
///
/// The generated `Core` dispatches effects on the main actor (timers from
/// tasks of their own, which hop there), and CoreMIDI's callbacks hop
/// there too, so all state is main-actor isolated.
@MainActor
final class MidiShell: EffectHandler {
    private var client = MIDIClientRef()
    private var input = MIDIPortRef()
    private var output = MIDIPortRef()
    private var devicesSink: EffectSink<MidiDevices>?
    /// Open connections, each with the stream the core reads it from.
    private var connections: [MIDIUniqueID: EffectSink<Connection>] = [:]
    /// Where each connection sends to, found once when it connects.
    private var destinations: [MIDIUniqueID: MIDIEndpointRef] = [:]
    /// The core's timers still running, by id, to cancel when cleared.
    private var timers: [UInt64: Task<Void, Never>] = [:]
    /// Timers cleared before they started: the core's two requests reach
    /// the main actor in either order. One cleared after it fired stays
    /// here, a few bytes, as ids aren't used again.
    private var cleared: Set<UInt64> = []
    private let pairing: Pairing

    init(pairing: Pairing) {
        self.pairing = pairing
        // Each step's status is logged: if one fails, no keyboard shows,
        // and the log says why.
        let created = MIDIClientCreateWithBlock("GoVoices" as CFString, &client) { @Sendable [weak self] notification in
            guard notification.pointee.messageID == .msgSetupChanged else { return }
            Task { @MainActor in self?.setupChanged() }
        }
        Self.check(created, "MIDI client")
        // What arrives goes to the core as it is: its words, each packet
        // with when it arrived, for the looper. Each source is connected
        // with its unique id as the reference.
        let inputCreated = MIDIInputPortCreateWithProtocol(client, "Input" as CFString, ._1_0, &input) { @Sendable [weak self] list, reference in
            let source = MIDIUniqueID(truncatingIfNeeded: Int(bitPattern: reference))
            var packets: [Connection] = []
            for packet in list.unsafeSequence() {
                let count = Int(packet.pointee.wordCount)
                let words = withUnsafeBytes(of: packet.pointee.words) { Array($0.bindMemory(to: UInt32.self).prefix(count)) }
                guard !words.isEmpty else { continue }
                let stamp = packet.pointee.timeStamp == 0 ? mach_absolute_time() : packet.pointee.timeStamp
                packets.append(.stamped(atUs: Self.micros(stamp), data: .ump(words)))
            }
            guard !packets.isEmpty else { return }
            DispatchQueue.main.async {
                MainActor.assumeIsolated { packets.forEach { self?.connections[source]?.send($0) } }
            }
        }
        Self.check(inputCreated, "MIDI input port")
        Self.check(MIDIOutputPortCreate(client, "Output" as CFString, &output), "MIDI output port")
    }

    /// The host clock's ticks to nanoseconds, as a fraction.
    private nonisolated static let timebase: mach_timebase_info_data_t = {
        var timebase = mach_timebase_info_data_t()
        mach_timebase_info(&timebase)
        return timebase
    }()

    /// Now, in microseconds on the clock the core's times are on: for a
    /// screen counting on from the looper's `ClockView`.
    nonisolated static func nowMicros() -> UInt64 { micros(mach_absolute_time()) }

    /// Host time as microseconds: the clock the core's times are on.
    private nonisolated static func micros(_ hostTime: UInt64) -> UInt64 {
        hostTime * UInt64(timebase.numer) / UInt64(timebase.denom) / 1000
    }

    /// Microseconds as host time, for CoreMIDI to send at (and the
    /// looper's click to play at).
    nonisolated static func hostTime(_ micros: UInt64) -> UInt64 {
        micros * 1000 * UInt64(timebase.denom) / UInt64(timebase.numer)
    }

    /// Logs a CoreMIDI step that failed.
    private static func check(_ status: OSStatus, _ what: String) {
        guard status != noErr else { return }
        midiLog.error("\(what, privacy: .public) not created: \(status)")
    }

    // MARK: - EffectHandler: MIDI

    nonisolated func watchDevices(_ operation: WatchDevices, into sink: EffectSink<MidiDevices>) {
        MainActor.assumeIsolated {
            devicesSink = sink
            sink.send(MidiDevices(value: devices()))
        }
    }

    nonisolated func connectMidi(_ operation: ConnectMidi, into sink: EffectSink<Connection>) {
        let id = operation.deviceId
        MainActor.assumeIsolated { connect(id, sink) }
    }

    nonisolated func disconnectMidi(_ operation: DisconnectMidi) {
        guard let uid = MIDIUniqueID(operation.deviceId) else { return }
        MainActor.assumeIsolated {
            connections.removeValue(forKey: uid)
            destinations.removeValue(forKey: uid)
            if let source = source(uid) {
                MIDIPortDisconnectSource(input, source)
            }
        }
    }

    /// Pairings are kept by the system, not the app.
    nonisolated func forgetDevice(_ operation: ForgetDevice) {}

    /// Not requested: Apple platforms start the core without scanning.
    nonisolated func scanBluetooth(_ operation: ScanBluetooth, into sink: EffectSink<ScanEvent>) {
        sink.send(.failed(.unsupported))
    }

    nonisolated func stopBluetoothScan(_ operation: StopBluetoothScan) {}

    nonisolated func openBluetoothSettings(_ operation: OpenBluetoothSettings) {
        MainActor.assumeIsolated {
            #if os(macOS)
            let url = URL(fileURLWithPath: "/System/Applications/Utilities/Audio MIDI Setup.app")
            NSWorkspace.shared.openApplication(at: url, configuration: .init())
            #else
            pairing.isPresented = true
            #endif
        }
    }

    nonisolated func transmitMidi(_ operation: TransmitMidi) {
        let id = operation.deviceId
        guard case let .ump(words) = operation.data, !words.isEmpty else {
            midiLog.error("send to \(id, privacy: .public): not UMP")
            return
        }
        // A timed message (the looper's) is left to CoreMIDI to send then.
        let at = operation.atUs.map(Self.hostTime) ?? 0
        MainActor.assumeIsolated { transmit(words, to: id, at: at) }
    }

    // MARK: - EffectHandler: timers

    /// Answers once `duration` has passed, or at once if it was cleared.
    nonisolated func notifyAfter(_ operation: NotifyAfter) async -> TimerId {
        await sleep(operation.id.value, for: .nanoseconds(operation.duration.nanos))
        return operation.id
    }

    nonisolated func clearTimer(_ operation: ClearTimer) async -> TimerId {
        await clear(operation.id.value)
        return operation.id
    }

    /// Runs timer `id` out, unless it's cleared: before it starts, too.
    private func sleep(_ id: UInt64, for duration: Swift.Duration) async {
        guard cleared.remove(id) == nil else { return }
        let task = Task { _ = try? await Task.sleep(for: duration) }
        timers[id] = task
        await task.value
        timers[id] = nil
    }

    private func clear(_ id: UInt64) {
        if let task = timers.removeValue(forKey: id) {
            task.cancel()
        } else {
            cleared.insert(id)
        }
    }

    // MARK: - EffectHandler: the looper's own clock

    /// Now, on the clock the stamps and timed sends are on: for the
    /// looper's own clock, with no P-6.
    nonisolated func askNow(_ operation: AskNow) async -> Micros {
        Micros(value: Self.nowMicros())
    }

    /// The looper's click, on the Mac, at its beat.
    nonisolated func playClick(_ operation: PlayClick) {
        ClickPlayer.shared.play(atMicros: operation.atUs, accent: operation.accent)
    }

    /// The clicks still to come, dropped.
    nonisolated func dropClicks(_ operation: DropClicks) {
        ClickPlayer.shared.drop()
    }

    /// Kept from napping while the looper's own clock runs, so its timers
    /// come on time with the window hidden.
    nonisolated func stayAwake(_ operation: StayAwake) {
        Awake.shared.set(operation.value)
    }

    // MARK: - EffectHandler: settings

    // Kept in UserDefaults under the key the core names: it decides where
    // settings live, which format they're in and when an older copy is kept.

    nonisolated func loadSettings(_ operation: LoadSettings) async -> StoredSettings {
        StoredSettings(value: UserDefaults.standard.string(forKey: operation.key))
    }

    nonisolated func saveSettings(_ operation: SaveSettings) {
        UserDefaults.standard.set(operation.value, forKey: operation.key)
    }

    nonisolated func forgetSettings(_ operation: ForgetSettings) {
        UserDefaults.standard.removeObject(forKey: operation.key)
    }

    // MARK: - EffectHandler: texts

    /// The editor's tooltips, sent once at start.
    nonisolated func showTexts(_ operation: ShowTexts) {
        // Dispatched from the main actor, and not kept by the caller.
        nonisolated(unsafe) let texts = operation
        MainActor.assumeIsolated { Texts.shared.take(texts) }
    }

    // MARK: - Private

    /// The devices the app can talk to: a source with somewhere to reply
    /// (another app's virtual port has none, so it isn't listed).
    private func devices() -> [MidiDevice] {
        sources().filter { destination(for: $0) != nil }.map { source in
            MidiDevice(
                id: String(Self.uniqueId(source)),
                name: Self.string(source, kMIDIPropertyDisplayName) ?? Wording.Midi.device,
                transport: Self.transport(source)
            )
        }
    }

    private func connect(_ id: String, _ sink: EffectSink<Connection>) {
        guard let uid = MIDIUniqueID(id), let source = source(uid) else {
            return sink.send(.failed(.notFound))
        }
        guard let destination = destination(for: source) else {
            return sink.send(.failed(.other(Wording.Midi.cantReceive)))
        }
        let status = MIDIPortConnectSource(input, source, UnsafeMutableRawPointer(bitPattern: Int(uid)))
        midiLog.debug("connect \(id, privacy: .public) status \(status)")
        guard status == noErr else {
            return sink.send(.failed(.other(Wording.Midi.couldntConnect(status))))
        }
        connections[uid] = sink
        destinations[uid] = destination
        sink.send(.connected)
    }

    /// Sends one message the core encoded, now or at host time `at`: UMP
    /// words as one event packet to the device's destination.
    private func transmit(_ words: [UInt32], to id: String, at: MIDITimeStamp = 0) {
        guard let uid = MIDIUniqueID(id), let destination = destinations[uid] else {
            midiLog.error("send to \(id, privacy: .public): not connected")
            return
        }
        // Room for the list's header and the words, however many.
        let list = MIDIEventList.Builder(inProtocol: ._1_0, wordSize: MemoryLayout<MIDIEventList>.size / 4 + words.count)
        guard list.append(timestamp: at, words: words) != nil else {
            midiLog.error("send to \(id, privacy: .public): \(words.count) words didn't fit")
            return
        }
        let status = list.withUnsafePointer { MIDISendEventList(output, destination, $0) }
        midiLog.debug("sent \(words.count) words to \(id, privacy: .public) status \(status)")
    }

    /// A device was added or removed. The new list goes first: the core ends
    /// a connection whose device has gone, rather than reconnecting it.
    private func setupChanged() {
        let devices = devices()
        devicesSink?.send(MidiDevices(value: devices))
        let present = Set(devices.compactMap { MIDIUniqueID($0.id) })
        for (uid, sink) in connections where !present.contains(uid) {
            connections.removeValue(forKey: uid)
            destinations.removeValue(forKey: uid)
            sink.send(.lost)
        }
    }

    private func sources() -> [MIDIEndpointRef] {
        (0..<MIDIGetNumberOfSources()).map(MIDIGetSource).filter { $0 != 0 }
    }

    private func source(_ uid: MIDIUniqueID) -> MIDIEndpointRef? {
        sources().first { Self.uniqueId($0) == uid }
    }

    /// Where to send to a device: its entity's first destination. A source
    /// without an entity (another app's virtual port) has none: nothing
    /// links it to a destination but a name, and two ports can share one,
    /// so it isn't guessed.
    private func destination(for source: MIDIEndpointRef) -> MIDIEndpointRef? {
        var entity = MIDIEntityRef()
        guard MIDIEndpointGetEntity(source, &entity) == noErr, MIDIEntityGetNumberOfDestinations(entity) > 0 else {
            return nil
        }
        let destination = MIDIEntityGetDestination(entity, 0)
        return destination == 0 ? nil : destination
    }

    private static func uniqueId(_ object: MIDIObjectRef) -> MIDIUniqueID {
        var uid: MIDIUniqueID = 0
        MIDIObjectGetIntegerProperty(object, kMIDIPropertyUniqueID, &uid)
        return uid
    }

    private static func string(_ object: MIDIObjectRef, _ property: CFString) -> String? {
        var value: Unmanaged<CFString>?
        guard MIDIObjectGetStringProperty(object, property, &value) == noErr else { return nil }
        return value?.takeRetainedValue() as String?
    }

    private static func transport(_ source: MIDIEndpointRef) -> Transport {
        var entity = MIDIEntityRef()
        var device = MIDIDeviceRef()
        guard MIDIEndpointGetEntity(source, &entity) == noErr,
              MIDIEntityGetDevice(entity, &device) == noErr else {
            return .virtual // sources without an entity are created by apps
        }
        let driver = (string(device, kMIDIPropertyDriverOwner) ?? "").lowercased()
        // Apple's is com.apple.AppleMIDIBluetoothDriver.
        if driver.contains("bluetooth") { return .bluetooth }
        if driver.contains("usb") { return .usb }
        return .other
    }
}
