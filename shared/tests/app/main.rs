//! The core, driven through `crux_core::Core` by a fake shell that records
//! what it was asked to do.

#![allow(
    clippy::wildcard_imports,
    reason = "the tests share one harness: each module sees it as its own"
)]

mod shell;
mod sim;

mod browse;
mod chain;
mod chorus;
mod classics;
mod compare;
mod consistency;
mod effect_types;
mod effects;
mod formats;
mod keyboard;
mod keys;
mod kit;
mod layers;
mod loops;
mod parts;
mod persistence;
mod presets;
mod reads;
mod red_pad;
mod robustness;
mod routes;
mod sent;
mod solo;
mod sound_settings;
mod tempo;
mod undo;
mod words_shown;
