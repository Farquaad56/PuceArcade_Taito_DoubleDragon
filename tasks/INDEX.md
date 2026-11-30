# Cartes (chaîne linéaire : chaque carte dépend de la précédente)


## P0 Prise en main
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T000](T000.md) | Prise en main : gate verte, configuration, dépôt git | 5 | 21k |

## P1 Cartouche
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T100](T100.md) | dd-cart : sources de fichiers (dossier, zip, chaîne) | 60 | 29k |
| [T101](T101.md) | dd-cart : construction des régions et contrôle CRC | 90 | 29k |
| [T102](T102.md) | dd-cart : dd.toml et chargement d'un jeu complet | 140 | 33k |

## P2 CPU 6809
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T200](T200.md) | m6809 : cœur, reset, immédiat/direct/étendu, LD/ST 8 bits | 200 | 32k |
| [T201](T201.md) | m6809 : adressage indexé complet et LEA | 150 | 34k |
| [T202](T202.md) | m6809 : ALU 8 bits (ADD ADC SUB SBC CMP AND BIT EOR OR) | 150 | 31k |
| [T203](T203.md) | m6809 : lecture-modification-écriture et inhérents 8 bits | 170 | 36k |
| [T204](T204.md) | m6809 : instructions 16 bits (pages 1, 2 et 3) | 170 | 36k |
| [T205](T205.md) | m6809 : branchements courts et longs, JSR, BSR, RTS | 130 | 28k |
| [T206](T206.md) | m6809 : PSHS/PULS/PSHU/PULU, EXG, TFR | 150 | 35k |
| [T207](T207.md) | m6809 : interruptions, SWI, RTI, CWAI, SYNC | 170 | 36k |
| [T208](T208.md) | m6809 : balayage de tous les codes et programmes de contrôle | 140 | 32k |

## P3 CPU HD63701
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T300](T300.md) | hd6301 : cœur, reset, adressage, chargements et rangements | 210 | 33k |
| [T301](T301.md) | hd6301 : ALU 8 et 16 bits | 170 | 34k |
| [T302](T302.md) | hd6301 : opérations unaires, inhérentes et AIM/OIM/EIM/TIM | 210 | 42k |
| [T303](T303.md) | hd6301 : branchements, sauts, pile, interruptions, TRAP | 210 | 40k |
| [T304](T304.md) | hd6301 : balayage de tous les codes | 90 | 28k |
| [T305](T305.md) | hd6301 : mémoire interne, registres, port 6, Mcu | 170 | 33k |
| [T306](T306.md) | hd6301 : timer 1 (compteur, comparaison, interruptions) | 130 | 30k |

## P4 Puces son
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T400](T400.md) | dd-ym2151 : reprise du YM2151 validé du CPS1 | 10 | 19k |
| [T401](T401.md) | dd-msm5205 : décodage ADPCM | 60 | 21k |

## P5 Bus
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T500](T500.md) | dd-bus : bus principal, mémoire (RAM, vidéo, ROM en banque) | 90 | 26k |
| [T501](T501.md) | dd-bus : bus principal, entrées, bankswitch, défilement, acquittements | 110 | 33k |
| [T502](T502.md) | dd-bus : bus du MCU (RAM partagée et port 6) | 40 | 24k |
| [T503](T503.md) | dd-bus : lecteur ADPCM (commandes et événement VCK) | 80 | 28k |
| [T504](T504.md) | dd-bus : bus du CPU son avec YM2151 | 80 | 31k |

## P6 Vidéo
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T600](T600.md) | dd-gfx : décodage des tuiles, caractères et sprites | 90 | 23k |
| [T601](T601.md) | dd-gfx : palette, fond et premier plan (une ligne) | 130 | 32k |
| [T602](T602.md) | dd-gfx : sprites (une ligne) | 130 | 31k |
| [T603](T603.md) | dd-gfx : composition de ligne, masque de couches, écran retourné | 60 | 28k |

## P7 Machine
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T700](T700.md) | dd-core : structure Machine, reset, jeu synthétique | 130 | 33k |
| [T701](T701.md) | dd-core : ordonnanceur des trois CPU | 120 | 34k |
| [T702](T702.md) | dd-core : événements de ligne, interruptions vidéo, run_frame | 90 | 29k |
| [T703](T703.md) | dd-core : son (YM2151, MSM5205, mixage) | 90 | 31k |
| [T704](T704.md) | dd-core : sauvegarde d'état et accès de débogage | 150 | 40k |
| [T705](T705.md) | dd-core : démarrage sur les vraies ROM et journal de diagnostic | 120 | 33k |
| [T706](T706.md) | dd-testkit : comparaison avec les captures MAME | 130 | 31k |

## P8 Frontal
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T800](T800.md) | dd-gui : entrées JAMMA et BoardInfo | 110 | 32k |
| [T801](T801.md) | dd-gui : adaptateur JammaBoard | 100 | 31k |
| [T802](T802.md) | dd-gui : catalogue (BoardDriver) et programme | 150 | 42k |
| [T803](T803.md) | dd-gui : débogueur (BoardDebug) | 200 | 40k |

## P9 Finition
| Carte | Titre | Lignes de code | Session estimée |
|---|---|---|---|
| [T900](T900.md) | Précision : démonstration identique à MAME | 80 | 27k |
| [T901](T901.md) | Performances et contrôle du son | 90 | 27k |
| [T902](T902.md) | Clones et écran retourné | 70 | 26k |

Fin de chaque phase : revue par Claude (docs/REVIEW.md).
