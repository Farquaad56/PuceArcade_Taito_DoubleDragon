// Trace cycle par cycle du 6809 de MAME.
#include "core.cpp"

struct Cyc { char kind; uint16_t addr; uint8_t data; };
static uint8_t mem[0x10000];
static std::vector<Cyc> bus;

struct Cpu : m6809_base_device {
  struct Mi : memory_interface {
    uint8_t rd(uint16_t a) { bus.push_back({'r', a, mem[a]}); return mem[a]; }
    uint8_t read(uint16_t a) override { return rd(a); }
    uint8_t read_opcode(uint16_t a) override { return rd(a); }
    uint8_t read_opcode_arg(uint16_t a) override { return rd(a); }
    void write(uint16_t a, uint8_t v) override { bus.push_back({'w', a, v}); mem[a] = v; }
  };
  Cpu() { m_mintf = std::make_unique<Mi>(); }
  // avance d'au moins un cycle (dummy_vma(n) en produit n d'un coup ; certains retours n'en produisent aucun)
  void cycle() {
    size_t n = bus.size();
    for (int tries = 0; bus.size() == n; ++tries) {
      if (tries > 16) fatalerror("aucun cycle produit");
      m_icount = 1; execute_one();
      if (bus.size() == n && m_icount <= 0) bus.push_back({'i', 0, 0});
    }
  }
  using m6809_base_device::execute_set_input;
};

struct Regs { unsigned a, b, dp, cc, x, y, u, s, pc; };
static int g_hooks = 0;
static Regs g_snap;
static Regs regs_of(m6809_base_device &c) {
  return { c.m_q.r.a, c.m_q.r.b, c.m_dp, c.m_cc, c.m_x.w, c.m_y.w, c.m_u.w, c.m_s.w, c.m_pc.w };
}
static void hook_boundary(m6809_base_device *c) { ++g_hooks; g_snap = regs_of(*c); }
static void load(Cpu &c, const Regs &r) {
  c.m_q.r.a = r.a; c.m_q.r.b = r.b; c.m_dp = r.dp; c.m_cc = r.cc; c.m_x.w = r.x; c.m_y.w = r.y;
  c.m_u.w = r.u; c.m_s.w = r.s; c.m_pc.w = r.pc;
}
// Exécute une instruction ; rend les cycles de bus (sans la lecture de l'opcode suivant) et les registres finaux.
static bool run_one(Cpu &c, std::vector<Cyc> &out, Regs &final) {
  bus.clear(); g_hooks = 0;
  for (int n = 0; n < 64; ++n) {
    size_t before = bus.size();
    c.cycle();
    if (g_hooks >= 2) { out.assign(bus.begin(), bus.begin() + before); final = g_snap; return true; }
  }
  return false;
}
