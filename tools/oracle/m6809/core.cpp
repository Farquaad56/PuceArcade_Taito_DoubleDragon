#include "shim.h"
#define override
#include "m6809.h"
// services MAME utilisés par le code généré
class m6809_base_device; static void hook_boundary(class m6809_base_device *c);
#define debugger_instruction_hook(pc) hook_boundary(this)
#define debugger_wait_hook()
#define debugger_exception_hook(x)
#define standard_irq_callback(a, b)
#define logerror(...) ((void)0)
#include "m6809inl.h"
#include "mame_core.inc"
