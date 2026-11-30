# Extrait de MAME ce qu'il faut pour exécuter les instructions HD63701 hors de MAME.
import pathlib, re, sys
src = pathlib.Path(sys.argv[1]) / "src/devices/cpu/m6800"
out = pathlib.Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
cpp = (src / "m6800.cpp").read_text()
i = cpp.index("#define pPPC"); j = cpp.index('#include "6800ops.hxx"')
(out / "macros.inc").write_text(cpp[i:j])
(out / "6800ops.hxx").write_text((src / "6800ops.hxx").read_text())
names = sorted(set(re.findall(r"^OP_HANDLER\( *(\w+) *\)", (out / "6800ops.hxx").read_text(), re.M)))
(out / "decls.inc").write_text("".join(f"void {n}();\n" for n in names))
c1 = (src / "m6801.cpp").read_text()
i = c1.index("const m6800_cpu_device::op_func m6801_cpu_device::hd63701_insn")
t = c1[i:c1.index("};", i) + 2]
t = t.replace("m6800_cpu_device::op_func m6801_cpu_device::hd63701_insn", "m6800_cpu_device::op_func hd63701_insn")
(out / "insn.inc").write_text(t.replace("&m6801_cpu_device::", "&m6800_cpu_device::"))
i = c1.index("const u8 m6801_cpu_device::cycles_63701"); t = c1[i:c1.index("};", i) + 2]
(out / "cycles.inc").write_text(t.replace("m6801_cpu_device::", ""))
