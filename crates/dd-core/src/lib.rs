//! Machine Double Dragon : ordonnanceur, son, états, débogage (cartes T700 à T706).
#![forbid(unsafe_code)]

mod audio;
pub mod machine;
mod sched;
pub mod testutil;
mod video_events;

#[cfg(test)]
mod tests_t700;

#[cfg(test)]
mod tests_t701;

#[cfg(test)]
mod tests_t702;

pub use machine::Machine;
