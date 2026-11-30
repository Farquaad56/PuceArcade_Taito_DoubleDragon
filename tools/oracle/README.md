# Bancs d'essai CPU tirés de MAME (outils amont : le LLM codeur ne les lance pas et ne les modifie pas)
Ils compilent les coeurs CPU de MAME (commit a914b3e285d65bfc84b7530b8917c24efe9dfa08) avec des bouchons minimaux et
produisent `tests-data/`. Les vecteurs sont commités : MAME n'est pas nécessaire pour développer.

## 6809
    python3 -I tools/oracle/m6809/prepare.py <mame> <gen>
    cat tools/oracle/m6809/trace.cpp tools/oracle/m6809/gen.cpp > <gen>/instr.cpp
    g++ -std=c++20 -w -O2 -Itools/oracle/m6809 -I<gen> <gen>/instr.cpp -o <gen>/instr
    <gen>/instr 25 | python3 -I tools/oracle/m6809/convert.py > tests-data/m6809/instr.txt

## HD63701
    python3 -I tools/oracle/hd63701/prepare.py <mame> <gen63>
    g++ -std=c++20 -w -O2 -I<gen63> -Itools/oracle/hd63701 tools/oracle/hd63701/core63.cpp -o <gen63>/gen
    <gen63>/gen > tests-data/hd6301/instr.txt
