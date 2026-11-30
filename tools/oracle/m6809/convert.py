# Réduit la trace de bus du banc à ce que la carte vérifie : état final, octets écrits, durée en cycles.
import sys
for line in sys.stdin.read().splitlines():
    code, regs, memory, final, writes, trace = line.split("|")
    print("|".join([code, regs, memory, final, writes, str(len(trace.split()))]))
