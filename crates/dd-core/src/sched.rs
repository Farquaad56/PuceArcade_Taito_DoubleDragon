//! Ordonnanceur des trois CPU. spec: docs/ARCHITECTURE.md §Ordonnanceur
//! Points 1, 3, 4 : choix du CPU et pas, lignes d'interruption, reset/halt MCU.

use dd_bus::{MainBus, SoundBus, SubBus};
use dd_common::clock;
use dd_m6809::set_line as m6809_set_line;
use dd_m6809::Line as M6809Line;

use crate::machine::{Machine, McuView};

impl Machine {
    /// Exécute des étapes CPU jusqu'à ce qu'au moins un CPU actif ait une horloge >= end.
    pub fn run_until(&mut self, end: clock::Tick) {
        loop {
            // 1. t = plus petite horloge des CPU actifs (MCU suspendu ne compte pas)
            let t_main = self.t_main;
            let t_sub = if self.hw.sub_suspended() {
                u64::MAX
            } else {
                self.t_sub
            };
            let t_sound = self.t_sound;

            // 2. Si un événement est à un instant <= end ET <= la plus petite horloge CPU : le traiter
            let next_event = std::cmp::min(self.next_line, self.next_vck);
            if next_event <= end
                && next_event <= std::cmp::min(t_main, std::cmp::min(t_sub, t_sound))
            {
                // Traiter l'événement (ligne avant VCK à instant égal)
                if self.next_line <= self.next_vck {
                    let line = ((self.next_line / clock::LINE) % clock::LINES_PER_FRAME) as u32;
                    self.line_event(line);
                    self.next_line += clock::LINE;
                } else {
                    self.vck_event(self.next_vck);
                    self.next_vck += clock::MSM_VCK;
                }
                continue;
            }

            // 3. Choisir le CPU en retard (égalité : principal, puis MCU, puis son)
            if t_main <= t_sub && t_main <= t_sound {
                // Étape du CPU principal
                let nmi = self.hw.main_nmi;
                let firq = self.hw.main_firq;
                let irq = self.hw.main_irq;

                let mut main_bus = MainBus::new(&mut self.hw, &self.game.maincpu);
                m6809_set_line(&mut self.main, &mut main_bus, M6809Line::Nmi, nmi);
                m6809_set_line(&mut self.main, &mut main_bus, M6809Line::Firq, firq);
                m6809_set_line(&mut self.main, &mut main_bus, M6809Line::Irq, irq);

                let cycles = self.main.step(&mut main_bus);
                self.t_main += (cycles as u64) * clock::MAIN_CYCLE;

                // 4. Après une étape du CPU principal : gestion reset/halt MCU
                if !self.hw.sub_reset && self.prev_sub_reset {
                    let mut sub_bus = SubBus { hw: &mut self.hw };
                    self.mcu.reset_with_bus(&self.game.sub, &mut sub_bus);
                }
                self.prev_sub_reset = self.hw.sub_reset;

                if self.hw.sub_suspended() {
                    self.t_sub = std::cmp::max(self.t_sub, self.t_main);
                }
            } else if t_sub <= t_sound {
                // Étape du MCU
                self.mcu.core.nmi_line = self.hw.sub_nmi;

                let mut sub_bus = SubBus { hw: &mut self.hw };
                let mut view = McuView {
                    io: &mut self.mcu.io,
                    rom: &self.game.sub,
                    ext: &mut sub_bus,
                };
                let cycles = self.mcu.core.step(&mut view);
                self.t_sub += (cycles as u64) * clock::SUB_CYCLE;
            } else {
                // Étape du CPU son
                let ym_clocks = clock::ym_clocks_at(self.t_sound);
                self.snd.ym.advance_to(ym_clocks);
                let samples = self.snd.ym.take_samples();
                for s in samples {
                    // Mixage stéréo -> mono (spec 03 §Mixage)
                    let mixed = ((s[0] as f32 + s[1] as f32) * 0.5) / 32768.0;
                    self.audio.push(mixed);
                }

                let irq = self.hw.sound_pending;
                let firq = self.snd.ym.irq();

                let mut sound_bus = SoundBus::new(&mut self.hw, &mut self.snd, &self.game.soundcpu);
                m6809_set_line(&mut self.sound, &mut sound_bus, M6809Line::Irq, irq);
                m6809_set_line(&mut self.sound, &mut sound_bus, M6809Line::Firq, firq);

                let cycles = self.sound.step(&mut sound_bus);
                self.t_sound += (cycles as u64) * clock::SOUND_CYCLE;
            }

            // Arrêt si tous les CPU actifs ont atteint end ET aucun événement en attente <= end
            let main_done = self.t_main >= end;
            let sub_done = self.hw.sub_suspended() || self.t_sub >= end;
            let sound_done = self.t_sound >= end;
            let no_pending_events = next_event > end;
            if main_done && sub_done && sound_done && no_pending_events {
                break;
            }
        }
    }

    /// Événement VCK des MSM5205 (appelé par run_until). Vide pour l'instant (T703).
    pub(crate) fn vck_event(&mut self, _t: clock::Tick) {}
}
