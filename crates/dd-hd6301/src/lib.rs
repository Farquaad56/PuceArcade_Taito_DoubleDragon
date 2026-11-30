//! Hitachi HD63701Y0 (microcontrôleur des sprites).
//! spec: docs/spec/11-hd63701.md. Interfaces GELÉES : `bus`, `regs`, `tables`.
//! Chaque carte T3xx ajoute ses modules ci-dessous.
#![forbid(unsafe_code)]

pub mod bus;
pub mod regs;
#[rustfmt::skip]
pub mod tables;

pub use bus::{Bus, McuBus};
pub use regs::{Core, Wait};
