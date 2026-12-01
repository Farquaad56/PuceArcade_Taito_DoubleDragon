//! Décodage graphique et rendu ligne par ligne (cartes T600 à T603). spec: docs/spec/04-video.md
#![forbid(unsafe_code)]

pub mod decode;
pub mod line;
pub mod palette;
pub mod sprites;
pub mod tilemap;
pub mod view;
