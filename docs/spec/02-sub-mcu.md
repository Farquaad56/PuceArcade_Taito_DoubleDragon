# 02 — Carte du MCU sprites (HD63701Y0)
Source : ref/mame/ddragon.cpp (`ddragon_sub_map`, `sub_port6_w`, `subcpu_bus_free_r`).

## Mémoire (via `dd_hd6301::McuBus`)
Registres, RAM interne et ROM interne sont gérés par `dd-hd6301` (spec 11). La carte ne voit que `ext_read` / `ext_write` :
- 8000-81FF : `com_ram[a - 0x8000]` ;
- tout autre adresse externe : lecture 0x00, écriture ignorée.

## Port 6 (`port6_out(pins)`)
Dans cet ordre :
1. si `pins & 0x01 == 0` : `hw.sub_nmi = false` ;
2. si l'ancienne valeur `hw.sub_port6 & 0x02 == 0` et `pins & 0x02 != 0` : `hw.main_irq = true` ;
3. `hw.sub_port6 = pins`.

## NMI
`hw.sub_nmi` est le niveau de la broche NMI du MCU (posé par le CPU principal en 380F, effacé par le port 6).
Le MCU la sert sur front montant.

## Reset et halt (pilotés par la machine, spec 01 §Bankswitch)
- `sub_reset` vrai : le MCU ne s'exécute pas ; au passage vrai -> faux, appeler `Mcu::reset`.
- `sub_halt` vrai : le MCU ne s'exécute pas ; son état est conservé.
