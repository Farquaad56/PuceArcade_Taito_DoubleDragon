# 00 — Horloges et trame
Source : ref/mame/ddragon.cpp (configuration `ddragon`, callback `scanline` lignes 90-117).

## Matériel
| Composant | Fréquence | Un cycle en ticks |
|---|---|---|
| Base de temps (quartz 12 MHz) | 12 MHz | 1 |
| HD6309E principal | E = 3 MHz | 4 (`MAIN_CYCLE`) |
| HD63701Y0 (MCU sprites) | E = 1,5 MHz (6 MHz / 4) | 8 (`SUB_CYCLE`) |
| MC6809 son | E = 1,5 MHz (6 MHz / 4) | 8 (`SOUND_CYCLE`) |
| MSM5205 x 2 | 375 kHz, mode S48 : VCK = 7812,5 Hz | 1536 (`MSM_VCK`) |
| YM2151 | 3,579545 MHz (non entier) | `ym_clocks_at(t)` |
| Écran | pixel 6 MHz, 384 x 272, visible 256 x 240, 57,4449 Hz | ligne 768 (`LINE`) |

Toutes les constantes sont dans `dd_common::clock`. Ne jamais les recopier ailleurs.

## Événements de ligne (au DÉBUT de la ligne L, L = 0..271, instant = n x LINE)
Dans cet ordre :
1. Si 1 <= L <= 240 : rendre la ligne d'image L-1 avec l'état vidéo courant (le jeu change le défilement en cours de trame).
2. L = 240 : `hw.vblank = true`. L = 0 : `hw.vblank = false`.
3. L = 240 : `hw.main_nmi = true` (compteur vertical = 0xF8).
4. L dans {16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 264} : `hw.main_firq = true`.
Les lignes de la liste 4 sont les fronts montants du bit 3 du compteur vertical : v = L+8, puis (v-0x18)|0x100 si v >= 0x100.
NMI, FIRQ et IRQ restent actives jusqu'à l'acquittement par le CPU principal (spec 01).

## Trame
`run_frame` se termine juste après les événements de la ligne 240 (image complète). La première trame commence à l'instant 0, ligne 0.
`frame_count` est le nombre de lignes 240 traitées.

## MSM5205
Un événement VCK à chaque multiple de `MSM_VCK` (premier à t = 1536). Voir spec 03.
MAME applique un court « délai de capture » après le front de VCK : il est ignoré ici (décision).
