//! Événements de ligne vidéo : rendu, VBLANK, NMI, FIRQ. spec: docs/spec/00-clock-timing.md

use dd_common::clock;
use dd_gfx::{line::render_line, view::LineView};

use crate::machine::Machine;

/// Lignes où le front montant du bit 3 du compteur vertical déclenche une FIRQ.
const FIRQ_LINES: [u32; 16] = [
    16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 264,
];

impl Machine {
    /// Événement de ligne L (L = 0..271). Ordre : rendu, VBLANK/NMI/FIRQ.
    pub(crate) fn line_event(&mut self, line: u32) {
        // 1. Rendu : si 1 <= L <= 240, rendre la ligne d'image L-1
        if (1..=240).contains(&line) {
            let img_line = (line - 1) as usize;
            self.render_image_line(img_line);
        }

        // 2. VBLANK : L=240 -> true, L=0 -> false
        if line == 240 {
            self.hw.vblank = true;
        } else if line == 0 {
            self.hw.vblank = false;
        }

        // 3. NMI : L=240 (compteur vertical = 0xF8)
        if line == 240 {
            self.hw.main_nmi = true;
        }

        // 4. FIRQ : fronts montants du bit 3 du compteur vertical
        if FIRQ_LINES.contains(&line) {
            self.hw.main_firq = true;
        }
    }

    /// Rend une ligne d'image complète (256 pixels).
    fn render_image_line(&mut self, y: usize) {
        let v = LineView {
            palette: &self.hw.palette,
            palette_ext: &self.hw.palette_ext,
            fg_ram: &self.hw.fg_ram,
            bg_ram: &self.hw.bg_ram,
            sprite_ram: &self.hw.sprite_ram,
            scroll_x: ((self.hw.scroll_x_hi as u16) << 8) | (self.hw.scroll_x_lo as u16),
            scroll_y: ((self.hw.scroll_y_hi as u16) << 8) | (self.hw.scroll_y_lo as u16),
            flip_screen: self.hw.flip_screen,
        };

        let mut row = [0u32; 256];
        render_line(&self.gfx, &v, y, self.layer_mask, &mut row);

        // Copier dans la framebuffer (256x240) via row_mut
        let fb_row = self.fb.row_mut(y);
        fb_row.copy_from_slice(&row);
    }

    /// Exécute une frame complète jusqu'à l'événement de la ligne 240.
    pub fn run_frame(&mut self) {
        // Ligne 240 du frame courant : (frames * LINES_PER_FRAME + 240) * LINE
        let end_tick = (self.frames * clock::LINES_PER_FRAME + 240) * clock::LINE;

        // Exécuter jusqu'à ce que la ligne 240 soit traitée
        self.run_until(end_tick);

        // Rattraper le son à la fin de la frame pour les intervalles entre VCK et fin de frame
        self.sound_catch_up(end_tick);

        // Incrémenter le compteur de frames
        self.frames += 1;
    }
}
