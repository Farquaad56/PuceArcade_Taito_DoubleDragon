// Bouchons minimaux pour compiler le coeur 6809 de MAME hors de MAME (outil de test).
#pragma once
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <memory>
#include <string>
#include <utility>
#include <vector>
#include <cassert>
#define LSB_FIRST 1
#define ATTR_COLD
#define ATTR_FORCE_INLINE
#define UNEXPECTED(x) (x)
#define DECLARE_DEVICE_TYPE(a, b)
#define LOGMASKED(...)
union PAIR16 { uint16_t w; struct { uint8_t l, h; } b; };
template<class T> constexpr int BIT(T v, int n) { return (v >> n) & 1; }
struct device_t {}; struct machine_config {}; struct device_type_s {}; using device_type = const device_type_s &;
struct devcb_write_line { devcb_write_line &bind() { return *this; } void operator()(int) {} };
struct devcb_read8 { devcb_read8 &bind() { return *this; } bool isunset() const { return true; } uint8_t operator()(int) { return 0; } };
constexpr int ENDIANNESS_BIG = 1;
template<int A, int B, int C, int D> struct memory_access {
  struct cache { uint8_t read_byte(uint16_t) { return 0; } };
  struct specific { uint8_t read_byte(uint16_t) { return 0; } void write_byte(uint16_t, uint8_t) {} };
};
struct address_space_config {}; using space_config_vector = int;
namespace util { struct disasm_interface {}; }
struct device_state_entry {};
constexpr int STATE_GENPC = -1, INPUT_LINE_NMI = 100, CLEAR_LINE = 0, ASSERT_LINE = 1;
struct cpu_device {};
[[noreturn]] inline void fatalerror(const char *m) { std::fprintf(stderr, "fatal: %s\n", m); std::exit(2); }
