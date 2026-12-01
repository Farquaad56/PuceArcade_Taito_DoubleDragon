//! Cartes mémoire des trois processeurs. spec: docs/spec/01..03.
//! Interfaces GELÉES : `hw` (état partagé). Les cartes T500 à T504 ajoutent leurs modules ci-dessous.
#![forbid(unsafe_code)]

pub mod hw;
pub mod main_bus;
pub mod main_io;

pub use hw::{AdpcmChannel, Hw, SoundHw};
pub use main_bus::MainBus;
