//! Machine Double Dragon : ordonnanceur, son, états, débogage (cartes T700 à T706).
#![forbid(unsafe_code)]

pub mod machine;
pub mod testutil;

#[cfg(test)]
mod tests_t700;

pub use machine::Machine;
