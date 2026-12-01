import App
import CoreMIDI
import os
#if os(macOS)
import AppKit
#endif

let midiLog = Logger(subsystem: "com.tszarzynski.govoices", category: "midi")

/// The core's effects, over CoreMIDI, timers and `UserDefaults`. Adapted
/// from chord-detector's `MidiShell`; it adds sending, pairing on iOS and
/// settings.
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
/// The generated `Core` dispatches effects on the main actor, and CoreMIDI's
/// callbacks hop there, so all state is main-actor isolated.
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
    /// The core's timers still running, to cancel when cleared.
    private var timers: [TimerId: Task<Void, Never>] = [:]
    private let pairing: Pairing
    private let defaults: UserDefaults

    init(pairing: Pairing, defaults: UserDefaults = .standard) {
        self.pairing = pairing
        self.defaults = defaults
        // Each step's status is logged: if one fails, no keyboard shows,
        // and the log says why.
        let created = MIDIClientCreateWithBlock("GoVoices" as CFString, &client) { @Sendable [weak self] notification in
            guard notification.pointee.messageID == .msgSetupChanged else { return }
            Task { @MainActor in self?.setupChanged() }
        }
        Self.check(created, "MIDI client")
        // What arrives goes to the core as it is: its words. Each source is
        // connected with its unique id as the reference.
        let inputCreated = MIDIInputPortCreateWithProtocol(client, "Input" as CFString, ._1_0, &input) { @Sendable [weak self] list, reference in
            let source = MIDIUniqueID(truncatingIfNeeded: Int(bitPattern: reference))
            var words: [UInt32] = []
            for packet in list.unsafeSequence() {
                let count = Int(packet.pointee.wordCount)
                words += withUnsafeBytes(of: packet.pointee.words) { Array($0.bindMemory(to: UInt32.self).prefix(count)) }
            }
            guard !words.isEmpty else { return }
            DispatchQueue.main.async { MainActor.assumeIsolated { self?.connections[source]?.send(.words(words)) } }
        }
        Self.check(inputCreated, "MIDI input port")
        Self.check(MIDIOutputPortCreate(client, "Output" as CFString, &output), "MIDI output port")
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
        MainActor.assumeIsolated { connect(operation.deviceId, sink) }
    }

    nonisolated func disconnectMidi(_ operation: DisconnectMidi) {
        MainActor.assumeIsolated {
            guard let uid = MIDIUniqueID(operation.deviceId) else { return }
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
        MainActor.assumeIsolated { transmit(operation.data, to: operation.deviceId) }
    }

    // MARK: - EffectHandler: timers

    /// Answers once `duration` has passed (or the timer is cleared).
    nonisolated func notifyAfter(_ operation: NotifyAfter) async -> TimerId {
        let nanoseconds = operation.duration.nanos
        let task = Task { _ = try? await Task.sleep(nanoseconds: nanoseconds) }
        await MainActor.run { timers[operation.id] = task }
        await task.value
        _ = await MainActor.run { timers.removeValue(forKey: operation.id) }
        return operation.id
    }

    nonisolated func clearTimer(_ operation: ClearTimer) async -> TimerId {
        await MainActor.run { timers.removeValue(forKey: operation.id)?.cancel() }
        return operation.id
    }

    // MARK: - EffectHandler: settings

    /// The settings, as the core wrote them (JSON).
    private static let settingsKey = "settings.json"

    nonisolated func loadSettings(_ operation: LoadSettings) async -> StoredSettings {
        await MainActor.run { StoredSettings(value: defaults.string(forKey: Self.settingsKey)) }
    }

    nonisolated func saveSettings(_ operation: SaveSettings) {
        MainActor.assumeIsolated { defaults.set(operation.value, forKey: Self.settingsKey) }
    }

    // MARK: - EffectHandler: texts

    /// The editor's tooltips, sent once at start.
    nonisolated func showTexts(_ operation: ShowTexts) {
        MainActor.assumeIsolated { Texts.shared.take(operation) }
    }

    // MARK: - Private

    private func devices() -> [MidiDevice] {
        sources().map { source in
            MidiDevice(
                id: String(Self.uniqueId(source)),
                name: Self.string(source, kMIDIPropertyDisplayName) ?? "MIDI device",
                transport: Self.transport(source)
            )
        }
    }

    private func connect(_ id: String, _ sink: EffectSink<Connection>) {
        guard let uid = MIDIUniqueID(id), let source = source(uid) else {
            return sink.send(.failed(.notFound))
        }
        guard let destination = destination(for: source) else {
            return sink.send(.failed(.other("This device can't receive sounds")))
        }
        let status = MIDIPortConnectSource(input, source, UnsafeMutableRawPointer(bitPattern: Int(uid)))
        midiLog.debug("connect \(id, privacy: .public) status \(status)")
        guard status == noErr else {
            return sink.send(.failed(.other("Couldn't connect (\(status))")))
        }
        connections[uid] = sink
        destinations[uid] = destination
        sink.send(.connected)
    }

    /// Sends one message the core encoded, now: UMP words as one event
    /// packet to the device's destination.
    private func transmit(_ data: WireData, to id: String) {
        guard let uid = MIDIUniqueID(id), let destination = destinations[uid] else {
            midiLog.error("send to \(id, privacy: .public): not connected")
            return
        }
        guard case var .ump(words) = data, !words.isEmpty else {
            midiLog.error("send to \(id, privacy: .public): not UMP")
            return
        }
        // A list header, then a timestamp, a word count and the words.
        let size = 64 + 16 + 4 * words.count
        let buffer = UnsafeMutableRawPointer.allocate(byteCount: size, alignment: 8)
        defer { buffer.deallocate() }
        let list = buffer.bindMemory(to: MIDIEventList.self, capacity: 1)
        let packet = MIDIEventListInit(list, ._1_0)
        // Nil (the list full) comes back as an unwrapped pointer.
        let added: UnsafeMutablePointer<MIDIEventPacket>? = MIDIEventListAdd(list, size, packet, 0, words.count, &words)
        guard added != nil else {
            midiLog.error("send to \(id, privacy: .public): \(words.count) words didn't fit")
            return
        }
        let status = MIDISendEventList(output, destination, list)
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

    /// Where to send to a device: its entity's first destination, or for a
    /// source without an entity, the destination with the same name.
    private func destination(for source: MIDIEndpointRef) -> MIDIEndpointRef? {
        var entity = MIDIEntityRef()
        if MIDIEndpointGetEntity(source, &entity) == noErr, MIDIEntityGetNumberOfDestinations(entity) > 0 {
            let destination = MIDIEntityGetDestination(entity, 0)
            return destination == 0 ? nil : destination
        }
        let name = Self.string(source, kMIDIPropertyDisplayName)
        return (0..<MIDIGetNumberOfDestinations()).map(MIDIGetDestination)
            .first { $0 != 0 && Self.string($0, kMIDIPropertyDisplayName) == name }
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
        if driver.contains("bluetooth") || driver.contains("ble") { return .bluetooth }
        if driver.contains("usb") { return .usb }
        return .other
    }
}
