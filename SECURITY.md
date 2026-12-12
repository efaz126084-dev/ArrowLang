# Security Policy

## Reporting a vulnerability

Do not open a public issue for security bugs. Email the maintainers at
security@arrowlang.dev with:

- a minimal `.arw` reproducer,
- the `arrow` version (`arrow --version`),
- the host OS, target triple, and backend (`--native` or `--turbo`),
- the observed behavior and expected behavior.

Patches for confirmed issues are released as point releases. Credit is
given in `CHANGELOG.md` unless you ask otherwise.

## Scope

In scope:

- compiler crashes, hangs, or incorrect code generation on valid input,
- the compiler accepting a program it promises to reject (pure-effect,
  unit, budget, contract, determinism, or taint checks),
- runtime header faults on adversarial handle, length, or shape inputs,
- package manager writing outside the project directory.

Out of scope:

- programs that invoke `asm!`/`asm_nop` or raw MMIO by design,
- denial of service via extremely large source files handled by the
  documented lexer and parser limits.

## Supported versions

Only the latest 1.x release receives security fixes.
