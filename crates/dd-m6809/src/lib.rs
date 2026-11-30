//! Motorola 6809 (CPU principal HD6309 en mode émulation, et CPU son).
//! spec: docs/spec/10-m6809.md. Interfaces GELÉES : `bus`, `regs`, `tables`.
//! Chaque carte T2xx ajoute ses modules ci-dessous.
#![forbid(unsafe_code)]

pub mod bus;
pub mod regs;
#[rustfmt::skip]
pub mod tables;

mod addressing;
mod alu;
mod exec;
mod ops16;
mod ops8;
mod rmw;

#[cfg(test)]
pub mod testutil;

pub use bus::{Bus, Line};
pub use regs::{Illegal, Wait, M6809};
