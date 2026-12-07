# Architecture decision records

Each decision, what forced it, and what it costs. The design ([`../DESIGN.md`](../DESIGN.md)) says how the pieces fit;
these say why each is the way it is.

| ADR | decides |
|---|---|
| [ADR-CountsNeverTime](ADR-CountsNeverTime.md) | instructions executed are the figure; time appears nowhere |
| [ADR-CallgrindIsTheCounter](ADR-CallgrindIsTheCounter.md) | Valgrind's Callgrind counts them, its `Ir` event |
| [ADR-ScopesAreTrampolines](ADR-ScopesAreTrampolines.md) | a scope's body runs in a never-inlined trampoline, its slot read from the v0 symbol |
| [ADR-BudgetKeyedByTripleAndCpuClass](ADR-BudgetKeyedByTripleAndCpuClass.md) | the budget's key, and a toolchain that moved |
| [ADR-FirstRunRunsTwice](ADR-FirstRunRunsTwice.md) | a new profile is measured twice and must agree |
| [ADR-ProfileTargetIsStaticMusl](ADR-ProfileTargetIsStaticMusl.md) | the profile target is built static, for the host's linux-musl twin, so no host's libc is counted |
| [ADR-FromStingy4rust](ADR-FromStingy4rust.md) | the decisions taken as stingy4rust took them |
