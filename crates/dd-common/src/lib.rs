//! Interfaces GELÉES du projet (écrites en amont ; toute modification = ADR dans docs/adr/).
#![forbid(unsafe_code)]

pub mod clock;
pub mod crc;
pub mod input;
pub mod video;

pub use input::{Dips, InputPorts};
pub use video::Framebuffer;
