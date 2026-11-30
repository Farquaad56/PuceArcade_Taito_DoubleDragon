// Instructions HD63701 du coeur MAME : résultat, mémoire et durée (pas de cycles de bus).
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <map>
#include <set>
#include <vector>
using u8 = uint8_t; using u16 = uint16_t; using u32 = uint32_t; using s16 = int16_t;
union PAIR { u32 d; struct { u8 l, h, h2, h3; } b; struct { u16 l, h; } w; };
static u8 mem[0x10000], orig[0x10000];
static std::map<int, int> g_init;
static std::set<int> g_written;
struct Space {
  u8 read_byte(u32 a) { a &= 0xFFFF; if (!g_written.count(a)) g_init.emplace(a, orig[a]); return mem[a]; }
  void write_byte(u32 a, u8 v) { a &= 0xFFFF; if (!g_written.count(a)) g_init.emplace(a, orig[a]); g_written.insert(a); mem[a] = v; }
};
#define logerror(...) ((void)0)
#define LOGIRQ(...)
struct m6800_cpu_device {
  PAIR m_ppc{}, m_pc{}, m_s{}, m_x{}, m_d{}, m_ea{}; u8 m_cc = 0, m_wai_state = 0;
  Space m_program, m_copcodes, m_cprogram;
  static const u8 flags8i[256], flags8d[256];
  enum { M6800_WAI = 8, M6800_SLP = 0x10 };
  u32 RM16(u32 a);
  void WM16(u32 a, PAIR *p);
  void check_irq_lines() {} void eat_cycles() {} void take_trap() {} void execute_one() {}
  typedef void (m6800_cpu_device::*op_func)();
#include "decls.inc"
};
#include "macros.inc"
u32 m6800_cpu_device::RM16(u32 a) { u32 r = RM(a) << 8; return r | RM((a + 1) & 0xffff); }
void m6800_cpu_device::WM16(u32 a, PAIR *p) { WM(a, p->b.h); WM((a + 1) & 0xffff, p->b.l); }
#include "6800ops.hxx"
#include "insn.inc"
#define XX 4
#include "cycles.inc"
static uint64_t seed;
static u32 rnd() { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return u32(seed >> 11); }
#undef A
#undef B
#undef CC
#undef D
#undef X
#undef S
#undef PC
static void regs(const m6800_cpu_device &c) { printf("%02x %02x %02x %04x %04x %04x", c.m_d.b.h, c.m_d.b.l, c.m_cc, c.m_x.w.l, c.m_s.w.l, c.m_pc.w.l); }
#include "defined.inc"
int main() {
  for (int op : DEFINED) {
    seed = 0xC0FFEE1234567ull ^ (uint64_t(op) << 32);
    for (int n = 0; n < 40; ++n) {
      for (auto &m : mem) m = rnd();
      m6800_cpu_device c;
      c.m_d.b.h = rnd(); c.m_d.b.l = rnd(); c.m_cc = 0xC0 | (rnd() & 0x3F);
      c.m_x.d = rnd() & 0xFFFF; c.m_s.d = rnd() & 0xFFFF; c.m_pc.d = 0x1000 + rnd() % 0xD000;
      mem[c.m_pc.w.l] = op; memcpy(orig, mem, sizeof mem);
      g_init.clear(); g_written.clear();
      printf("%02x|", op); regs(c); printf("|");
      m6800_cpu_device before = c;
      u8 code = c.m_program.read_byte(c.m_pc.w.l); c.m_pc.w.l++;
      (c.*hd63701_insn[code])();
      for (auto &kv : g_init) printf("%04x:%02x ", kv.first, kv.second);
      printf("|"); regs(c); printf("|");
      for (int a : g_written) printf("%04x:%02x ", a, mem[a]);
      printf("|%d\n", cycles_63701[op]);
    }
  }
}
