# Prépare le coeur 6809 de MAME pour une compilation hors de MAME.
# Usage : python -I prepare.py <depot_mame> <dossier_de_sortie_vide>
import pathlib, shutil, subprocess, sys
src = pathlib.Path(sys.argv[1]).resolve() / "src/devices/cpu/m6809"
out = pathlib.Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
with open(out / "m6809.hxx", "wb") as f:
    subprocess.run([sys.executable, "-I", str(src / "m6809make.py"), str(src / "m6809.lst")], stdout=f, check=True, cwd=out)
shutil.copy(src / "m6809inl.h", out / "m6809inl.h")

cpp = (src / "m6809.cpp").read_text().split("\n")
def func(signature):
    i = next(k for k, line in enumerate(cpp) if line.startswith(signature))
    j = next(k for k in range(i, len(cpp)) if cpp[k] == "}")
    return "\n".join(cpp[i : j + 1])
parts = [func(s) for s in [
    "void m6809_base_device::execute_set_input",
    "uint16_t m6809_base_device::read_tfr_exg_816_register",
    "uint16_t m6809_base_device::read_exg_168_register",
    "void m6809_base_device::write_exgtfr_register",
    "void m6809_base_device::log_illegal",
    "void m6809_base_device::execute_one",
]]
(out / "mame_core.inc").write_text("\n\n".join(parts).replace('"cpu/m6809/m6809.hxx"', '"m6809.hxx"') + "\n")

h = (src / "m6809.h").read_text()
def replace(text, old, new):
    assert old in text, old
    return text.replace(old, new)
h = replace(h, "protected:\n\t// construction", "public:\n\t// construction")
h = replace(h, "private:\n\t// address spaces", "public:\n\t// address spaces")
h = replace(h, "m6809_base_device(const machine_config &mconfig, const char *tag, device_t *owner, uint32_t clock, const device_type type, int divider);",
    "m6809_base_device() : m_pc(), m_ppc(), m_q(), m_x(), m_y(), m_u(), m_s(), m_dp(0), m_cc(0), m_temp(), m_opcode(0), m_reg8(nullptr), m_reg16(nullptr), m_reg(0), m_nmi_line(false), m_nmi_asserted(false), m_firq_line(false), m_irq_line(false), m_lds_encountered(false), m_icount(0), m_addressing_mode(0), m_ea(), m_program_config(), m_sprogram_config(), m_state(0), m_cond(false), m_free_run(false), m_clock_divider(1) {}")
i, j = h.index("// ======================> mc6809_device"), h.index("enum\n{\n\tM6809_PC")
h = h[:i] + h[j:]
i, j = h.index("\tclass mi_default"), h.index("\t// device-level overrides")
h = h[:i] + h[j:]
lines = []
for line in h.split("\n"):
    if line.startswith("\tvirtual ") and " override" in line:
        if "execute_set_input" in line:
            lines.append("\tvoid execute_set_input(int inputnum, int state);")
        continue
    lines.append(line)
(out / "m6809.h").write_text("\n".join(lines))
