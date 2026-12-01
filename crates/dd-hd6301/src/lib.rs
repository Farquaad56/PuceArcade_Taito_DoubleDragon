//! Hitachi HD63701Y0 (microcontrôleur des sprites).
//! spec: docs/spec/11-hd63701.md. Interfaces GELÉES : `bus`, `regs`, `tables`.
//! Chaque carte T3xx ajoute ses modules ci-dessous.
#![forbid(unsafe_code)]

pub mod addressing;
pub mod alu;
pub mod bus;
pub mod exec;
pub mod flow;
pub mod internal;
pub mod interrupt;
pub mod ops_alu;
pub mod ops_bit;
pub mod ops_inherent;
pub mod ops_load;
pub mod ops_unary;
pub mod regs;
#[rustfmt::skip]
pub mod tables;
mod testutil;
pub mod timer;

pub use bus::{Bus, McuBus};
pub use exec::{fetch16, fetch8, pull16, pull8, push16, push8, read16, reset, step, write16};
pub use regs::{Core, Wait};
