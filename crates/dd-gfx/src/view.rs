//! Vue d'une ligne : tranches de mémoire et paramètres passés au rendu.
//! spec: docs/spec/04-video.md, docs/ARCHITECTURE.md §dd-gfx

/// Tranche de données pour le rendu d'une ligne.
pub struct LineView<'a> {
    /// Palette principale (512 entrées).
    pub palette: &'a [u8],
    /// Extension de la palette (512 entrées, composante bleue).
    pub palette_ext: &'a [u8],
    /// RAM du premier plan (caractères 8x8).
    pub fg_ram: &'a [u8],
    /// RAM du fond (tuiles 16x16).
    pub bg_ram: &'a [u8],
    /// RAM des sprites.
    pub sprite_ram: &'a [u8],
    /// Défilement horizontal du fond.
    pub scroll_x: u16,
    /// Défilement vertical du fond.
    pub scroll_y: u16,
    /// Écran retourné (mode cocktail).
    pub flip_screen: bool,
}

/// Masque de couche : fond.
pub const LAYER_BG: u32 = 1;
/// Masque de couche : sprites.
pub const LAYER_SPRITES: u32 = 2;
/// Masque de couche : premier plan.
pub const LAYER_FG: u32 = 4;
/// Toutes les couches.
pub const LAYER_ALL: u32 = 7;
