//! The keyboards: their connection, state and Bluetooth.

#[allow(
    clippy::wildcard_imports,
    reason = "the parent's imports and siblings, as one module"
)]
use super::*;

/// The keyboards' connection, for the toolbar: the connected ones by name,
/// or that one is connecting, or that none is.
pub(super) fn connection_view(devices: &[DeviceView]) -> ConnectionView {
    let connected: Vec<&str> = devices
        .iter()
        .filter(|d| d.state == DeviceState::Connected)
        .map(|d| d.name.as_str())
        .collect();
    if !connected.is_empty() {
        return ConnectionView {
            state: DeviceState::Connected,
            label: connected.join(", "),
        };
    }
    if devices.iter().any(|d| d.state == DeviceState::Connecting) {
        return ConnectionView {
            state: DeviceState::Connecting,
            label: "Connecting…".into(),
        };
    }
    ConnectionView {
        state: DeviceState::Disconnected,
        label: "No keyboard".into(),
    }
}

/// The listed devices (and those being connected from a scan), and the
/// other devices a scan found. Not a P-6: it plays the Looper, not the
/// sounds, and has a card of its own.
pub(super) fn device_views(model: &Model) -> (Vec<DeviceView>, Vec<DeviceView>) {
    let midi = &model.midi;
    let listed = |id: &str| midi.devices().iter().any(|d| d.id == id);
    let (connecting_from_scan, found): (Vec<_>, Vec<_>) = midi
        .found()
        .iter()
        .filter(|d| !listed(&d.id))
        .partition(|d| midi.state(&d.id).is_some());
    let devices = midi
        .devices()
        .iter()
        .chain(connecting_from_scan)
        .filter(|d| !is_p6_name(&d.name))
        .map(|d| device_view(model, d))
        .collect();
    let found = found
        .into_iter()
        .filter(|d| !is_p6_name(&d.name))
        .map(|d| device_view(model, d))
        .collect();
    (devices, found)
}

/// The P-6 for its card, with external MIDI on: the one leading, else one
/// that's there.
pub(super) fn p6_view(model: &Model) -> Option<DeviceView> {
    let devices = model.midi.devices();
    devices
        .iter()
        .find(|d| model.p6.as_ref() == Some(&d.id))
        .or_else(|| devices.iter().find(|d| is_p6_name(&d.name)))
        .filter(|_| model.external_midi)
        .map(|d| device_view(model, d))
}

/// A device as listed: its name, how it's linked and whether it's
/// connected.
pub(super) fn device_view(model: &Model, device: &MidiDevice) -> DeviceView {
    let state = match model.midi.state(&device.id) {
        Some(LinkState::Connected) => DeviceState::Connected,
        Some(LinkState::Connecting) => DeviceState::Connecting,
        None => DeviceState::Disconnected,
    };
    DeviceView {
        id: device.id.clone(),
        name: device.name.clone(),
        transport: device.transport,
        state,
    }
}

/// The Bluetooth scan: whether it's running, and what it found.
pub(super) const fn bluetooth_view(model: &Model, found: Vec<DeviceView>) -> BluetoothView {
    BluetoothView {
        scanning: model.midi.scanning(),
        found,
    }
}
