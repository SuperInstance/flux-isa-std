# Changelog

## 0.3.0

- New `envelope::seal` and `envelope::open`: an envelope that says which FLUX version a program is for. A sealed program for another version, or a damaged one, is refused.
- `run`, `validate` and `disassemble` take sealed files as well as bare ones.

## [0.2.1] - 2026-12-25

### Documentation

- README: one install section pointing at the current version, and a version history.

## 0.2.0

- The licence is MIT everywhere. `LICENSE` already said so; `Cargo.toml` and the README said Apache-2.0.

Sonar:

- **Sound absorption is now the Francois-Garrison 1982 formula.** The old one carried that name but was something else, and gave about a sixth of the true value at 50 kHz. If you set a range or a power by it, work it out again.

Constraints and broken sensors:

- **ASSERT and CHECK fail on "not a number".** They used to pass, because NaN != 0.
- Comparisons, `AND`, `OR`, `XOR`, `NOT` and `SHL` give NaN when an input is NaN. Before, `NE` and `AND` could turn NaN into "true".
- A quality gate with a minimum or maximum rejects "NaN".

Errors that used to pass silently:

- A NaN or negative address or jump target is an error. It used to mean 0.
- `PUSH`, `LOADCONST`, `STORE`, `JMP` and `CALL` without an operand are errors. They used to use 0.
- The decoder rejects a wrong instruction count, leftover bytes and version 0.

Limits:

- `step()` obeys `max_instructions`.
- `PRINT` and `EMIT` stop at 65,536 lines. A trace stops growing at a fixed size.
- `load_instructions` resets the VM.

For callers:

- `VMError` has new variants: `StackOverflow`, `InvalidOperand`, `OutputLimit`. An exhaustive `match` needs them. A full stack used to be reported as `StackUnderflow`.
- `encode` panics on more than 255 operands instead of writing a wrong count.
- `compile` warns that it is a stub.

Also: tests for every opcode, tests with random programs, CI, and build outputs are no longer tracked.
