# 01 — CPU principal (HD6309E émulé comme un 6809)
Source : ref/mame/ddragon.cpp lignes 255-345 et 480-515.

| Adresse | Lecture | Écriture |
|---|---|---|
| 0000-0FFF | RAM | RAM |
| 1000-11FF | `palette` | `palette` |
| 1200-13FF | `palette_ext` | `palette_ext` |
| 1400-17FF | non mappé | non mappé |
| 1800-1FFF | `fg_ram` | `fg_ram` |
| 2000-21FF (miroirs 2200, 2400, 2600 : adresse & 0x1FF) | RAM partagée, voir règle | idem |
| 2800-2FFF | `sprite_ram` | `sprite_ram` |
| 3000-37FF | `bg_ram` | `bg_ram` |
| 3800 / 3801 | P1 / P2 (spec 06) | ignoré |
| 3802 | EXTRA (spec 06) | ignoré |
| 3803 / 3804 | DSW0 / DSW1 | ignoré |
| 3805-3807 | non mappé | non mappé |
| 3808 | non mappé | bankswitch |
| 3809 | non mappé | `scroll_x_lo` |
| 380A | non mappé | `scroll_y_lo` |
| 380B-380F | acquittement avec donnée 0xFF, rend 0xFF | acquittement avec la donnée |
| 4000-7FFF | ROM en banque | ignoré |
| 8000-FFFF | `maincpu[0x8000 + (a - 0x8000)]` | ignoré |

Non mappé : lecture 0x00, écriture ignorée.
Banque : `maincpu[0x10000 + rom_bank * 0x4000 + (a - 0x4000)]` (région de 0x30000 octets, banques 0..=7).

## RAM partagée (2000-27FF)
Si le MCU s'exécute (`!hw.sub_suspended()`) : lecture 0xFF, écriture ignorée. Sinon lecture / écriture de `com_ram[a & 0x1FF]`.

## Bankswitch (écriture 3808)
| Bit | Effet |
|---|---|
| 0 | `scroll_x_hi` |
| 1 | `scroll_y_hi` |
| 2 | `flip_screen = (data & 0x04) == 0` (actif à 0) |
| 3 | `sub_reset = (data & 0x08) == 0` (0 = MCU maintenu en reset) |
| 4 | `sub_halt = (data & 0x10) != 0` |
| 5-7 | `rom_bank = data >> 5` |

À la mise sous tension : tout à 0 / false (le MCU tourne tant que 3808 n'a pas été écrit).

## Acquittement (380B-380F), lecture OU écriture
| Adresse | Effet |
|---|---|
| 380B | `main_nmi = false` |
| 380C | `main_firq = false` |
| 380D | `main_irq = false` |
| 380E | `sound_latch = data` ; `sound_pending = true` |
| 380F | `sub_nmi = true` |
