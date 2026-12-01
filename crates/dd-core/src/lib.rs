//! Machine Double Dragon : ordonnanceur, son, états, débogage (cartes T700 à T706).
#![forbid(unsafe_code)]

mod audio;
pub mod debug;
pub mod machine;
mod sched;
mod state;
pub mod testutil;
mod video_events;

#[cfg(test)]
mod tests_t700;

#[cfg(test)]
mod tests_t701;

#[cfg(test)]
mod tests_t702;

pub use machine::Machine;
