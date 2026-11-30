#include "ops.h"
#include <map>
static uint64_t seed;
static uint32_t rnd() { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return uint32_t(seed >> 11); }
static bool indexed_op(int pre, int op) {
  if (op >= 0x60 && op < 0x70) return pre == 0;
  if (op >= 0x30 && op < 0x34) return pre == 0;
  return op >= 0x80 && (op & 0x30) == 0x20 && !(pre == 0 && op == 0x8D);
}
static uint8_t postbyte() {
  for (;;) {
    uint8_t p = rnd();
    if (!(p & 0x80)) return p;
    int m = p & 15; bool ind = p & 16;
    if (m == 7 || m == 10 || m == 14) continue;
    if (ind && (m == 0 || m == 2)) continue;
    if (m == 15) return 0x9F;
    return p;
  }
}
static uint8_t regpair() {
  if (rnd() & 1) { int a = rnd() % 6, b = rnd() % 6; return a << 4 | b; }
  int a = 8 + rnd() % 4, b = 8 + rnd() % 4; return a << 4 | b;
}
static void print_regs(const Regs &r) { printf("%02x %02x %02x %02x %04x %04x %04x %04x %04x", r.a, r.b, r.dp, r.cc, r.x, r.y, r.u, r.s, r.pc); }

int main(int argc, char **argv) {
  const int per_op = argc > 1 ? atoi(argv[1]) : 20;
  int cases = 0, bad = 0; std::map<int, int> mismatch;
  for (auto &o : OPS) {
    if (o.pre == 0 && (o.op == 0x13 || o.op == 0x3C)) continue;   // SYNC, CWAI : scénarios dédiés
    seed = 0x9E3779B97F4A7C15ull ^ (uint64_t(o.pre) << 40) ^ (uint64_t(o.op) << 24);
    for (int n = 0; n < per_op; ++n) {
      for (auto &m : mem) m = rnd();
      Regs r{ rnd() & 255, rnd() & 255, rnd() & 255, rnd() & 255, rnd() & 0xFFFF, rnd() & 0xFFFF, rnd() & 0xFFFF, rnd() & 0xFFFF, 0x1000 + rnd() % 0xD000 };
      int p = r.pc;
      if (o.pre) mem[p++] = o.pre;
      mem[p++] = o.op;
      if (indexed_op(o.pre, o.op)) mem[p] = postbyte();
      if (o.pre == 0 && (o.op == 0x1E || o.op == 0x1F)) mem[p] = regpair();
      static uint8_t orig[0x10000]; memcpy(orig, mem, sizeof mem);
      Cpu c; load(c, r);
      std::vector<Cyc> t; Regs f;
      if (!run_one(c, t, f)) { fprintf(stderr, "pas de fin : %02x%02x\n", o.pre, o.op); return 1; }
      ++cases;
      // mémoire initiale : octets lus avant toute écriture, hors cycles internes en FFFF
      std::map<int, int> init, fin; std::map<int, bool> written;
      for (auto &k : t) {
        if (k.kind == 'r' && !written[k.addr]) init[k.addr] = orig[k.addr];
        if (k.kind == 'w') { if (!written[k.addr] && !init.count(k.addr)) init[k.addr] = orig[k.addr]; written[k.addr] = true; fin[k.addr] = mem[k.addr]; }
      }
      printf("%02x%02x|", o.pre, o.op); print_regs(r); printf("|");
      for (auto &kv : init) printf("%04x:%02x ", kv.first, kv.second);
      printf("|"); print_regs(f); printf("|");
      for (auto &kv : fin) printf("%04x:%02x ", kv.first, kv.second);
      printf("|");
      for (auto &k : t) { if (k.kind == 'i') printf("i "); else printf("%c%04x:%02x ", k.kind, k.addr, k.data); }
      printf("\n");
      // contrôle croisé de la durée avec nos tables
      int extra = int(t.size()) - o.base;
      bool variable = indexed_op(o.pre, o.op) || (o.pre == 0 && ((o.op >= 0x34 && o.op <= 0x37) || o.op == 0x3B)) || (o.pre == 0x10 && o.op >= 0x21 && o.op <= 0x2F);
      if (variable ? extra < 0 : extra != 0) { ++bad; mismatch[o.pre << 8 | o.op] = extra; }
    }
  }
  fprintf(stderr, "cas=%d durees_incoherentes=%d\n", cases, bad);
  for (auto &kv : mismatch) fprintf(stderr, "  %04x ecart %d\n", kv.first, kv.second);
}
