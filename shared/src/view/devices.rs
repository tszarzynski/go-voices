//! The keyboards: their connection, state and Bluetooth.

#[allow(
    clippy::wildcard_imports,
    reason = "the parent's imports and siblings, as one module"
)]
use super::*;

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
/// other devices a scan found.
pub(super) fn device_views(model: &Model) -> (Vec<DeviceView>, Vec<DeviceView>) {
    let midi = &model.midi;
    let listed = |id: &str| midi.devices().iter().any(|d| d.id == id);
    let connecting_from_scan = midi
        .found()
        .iter()
        .filter(|d| !listed(&d.id) && midi.state(&d.id).is_some());
    let devices = midi
        .devices()
        .iter()
        .chain(connecting_from_scan)
        .map(|d| device_view(model, d))
        .collect();
    let found = midi
        .found()
        .iter()
        .filter(|d| !listed(&d.id) && midi.state(&d.id).is_none())
        .map(|d| device_view(model, d))
        .collect();
    (devices, found)
}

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

pub(super) const fn bluetooth_view(model: &Model, found: Vec<DeviceView>) -> BluetoothView {
    BluetoothView {
        scanning: model.midi.scanning(),
        found,
    }
}
