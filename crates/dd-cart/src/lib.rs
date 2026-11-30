//! dd-cart : romsets, sources de fichiers, régions, configuration.
//! spec: docs/spec/05-romsets.md. Interfaces GELÉES : `romset`, `romsets_data` (généré), `dips`.
//! Les cartes T1xx ajoutent leurs modules ci-dessous.
#![forbid(unsafe_code)]

pub mod config;
pub mod dips;
pub mod error;
pub mod game;
pub mod regions;
pub mod romset;
#[rustfmt::skip]
pub mod romsets_data;
pub mod source;
