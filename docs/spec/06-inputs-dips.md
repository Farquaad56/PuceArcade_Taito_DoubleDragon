# 06 — Entrées et DIP
Tout est actif à l'état BAS sauf le bit VBLANK. Types : `dd_common::{InputPorts, Dips}`.

| Port | b0 | b1 | b2 | b3 | b4 | b5 | b6 | b7 |
|---|---|---|---|---|---|---|---|---|
| P1 (3800) | droite | gauche | haut | bas | bouton 1 | bouton 2 | start 1 | start 2 |
| P2 (3801) | droite | gauche | haut | bas | bouton 1 | bouton 2 | pièce 1 | pièce 2 |
| EXTRA (3802) | service 1 | bouton 3 J1 | bouton 3 J2 | VBLANK (actif HAUT) | 0 si MCU suspendu, 1 sinon | 0 | 0 | 0 |

Lecture d'EXTRA : `(inputs.extra & 0x07) | (vblank as u8) << 3 | (if hw.sub_suspended() { 0 } else { 0x10 })`.
Au repos, MCU actif, hors VBLANK : 0x17. MCU suspendu, en VBLANK : 0x0F.

DIP : `dd_cart::dips::DIP_SWITCHES` (déjà écrit). DSW0 (3803) et DSW1 (3804), défaut 0xFF.
Boutons de la borne : 1 = coup de poing, 2 = coup de pied, 3 = saut (rôles à confirmer en jeu).
