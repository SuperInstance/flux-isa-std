# flux-isa-std

Standard library FLUX ISA constraint VM for embedded Linux — Raspberry Pi, BeagleBone, NanoPi, Jetson Nano edge nodes.

## Install

```sh
cargo add flux-isa-std
```

or in Cargo.toml:

```toml
[dependencies]
flux-isa-std = "0.3.0"
```

Latest release: **0.3.0** — [docs.rs](https://docs.rs/flux-isa-std) · [source](https://github.com/SuperInstance/flux-isa-std) · [CHANGELOG](CHANGELOG.md)

## Version history

| Version | Released | What changed |
|---|---|---|
| 0.3.0 | see crates.io | An envelope that says which FLUX version a program is for. |
| 0.2.1 | 2026-12-25 | Released 2026-12-25. |
| 0.2.0 | 2026-12-25 | The licence is MIT everywhere. `LICENSE` already said so; `Cargo.toml` and the README said Apache-2.0. Sonar: |
| 0.1.0 | 2026-05-03 | Released 2026-05-03. |



## What It Does

Runs FLUX bytecode, checks constraints and does sonar physics calculations. It is a library and a command line tool. It has no networking and no constraint solver: getting data in from microcontrollers, and results out to PLATO, is up to you.

## Build

```bash
cargo build --release
cargo test
```

## Cross-Compile for ARM

### Raspberry Pi (aarch64)
```bash
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
```

### Raspberry Pi (armv7)
```bash
rustup target add armv7-unknown-linux-gnueabihf
cargo build --release --target armv7-unknown-linux-gnueabihf
```

For actual hardware linking, you may need a cross-linker. See [cross](https://github.com/cross-rs/cross):

```bash
cargo install cross
cross build --release --target aarch64-unknown-linux-gnu
```

## CLI Usage

```bash
# Execute a FLUX bytecode file
flux-isa-std run program.flux

# Execute with tracing
flux-isa-std run program.flux --trace

# Validate bytecode without executing
flux-isa-std validate program.flux

# Disassemble to human-readable form
flux-isa-std disassemble program.flux

# Compile CSP JSON spec to FLUX. This is a stub: it checks that the file is
# JSON and writes a program that checks nothing.
flux-isa-std compile --csp spec.json --output program.flux
```

## Envelope

The five FLUX versions use the same numbers for different things. An envelope says which version a program is for.

```rust
use flux_isa_std::envelope::{open, seal};

let sealed = seal(&bytecode);
let again = open(&sealed)?; // refuses other versions, damage and bare programs
```

`run`, `validate` and `disassemble` take sealed or bare files. The CRC finds accidents, not attackers. [The specification](https://github.com/SuperInstance/flux-isa/blob/main/docs/ENVELOPE.md).

## Architecture

```
┌─────────────┐     ┌──────────────┐     ┌──────────┐
│ Microcontroller│ → │ flux-isa-std │ → │  PLATO   │
│  (flux-isa-    │    │  Edge Node   │    │ Fleet HQ │
│   embedded)    │    │ (RPi/Jetson) │    │          │
└─────────────┘     └──────────────┘     └──────────┘
```

### Components

- **Opcode** — 37 opcodes across 8 groups (Stack, Arithmetic, Logic, Comparison, Control, Memory, Constraint, IO)
- **Bytecode** — Binary format with 0xFLUX magic header, encode/decode, JSON serialization, file persistence
- **VM** — Stack-based constraint VM with fixed-size memory, call stack, execution tracing, and limits on steps, stack and output
- **Quality Gate** — Local validation: reject absolute claims, too-short content, missing fields
- **Sonar Physics** — Mackenzie 1981 sound speed, wavelength, travel time, and Francois-Garrison 1982 absorption (dB/km, pH 8). Checked against a second formula: within 11% from 1 kHz to 1 MHz.
- **Pipeline** — Validate → execute → return the result, with batch processing

## What Fails

A broken sensor gives "not a number" (NaN). No constraint calls that met:

- `ASSERT` and `CHECK` fail on 0 and on NaN.
- Comparisons, `AND`, `OR`, `XOR`, `NOT` and `SHL` give NaN when an input is NaN, so `NOT` cannot turn it into "true".
- A NaN or negative address or jump target is an error. So is a missing operand.
- `DIV` and `MOD` by zero are errors.
- Infinity is a number, not NaN. `ASSERT` passes on it. Check your ranges.

## Example: Sonar Constraint Program

```rust
use flux_isa_std::*;

let instructions = vec![
    FluxInstruction::new(FluxOpCode::Push).with_operand(15.0),  // temp
    FluxInstruction::new(FluxOpCode::Push).with_operand(35.0),  // salinity
    FluxInstruction::new(FluxOpCode::Push).with_operand(100.0), // depth
    // ... compute sound speed constraint ...
    FluxInstruction::new(FluxOpCode::Halt),
];

let bytecode = FluxBytecode::new(instructions);
bytecode.save_to_file("/data/constraints/sonar.flux")?;
```

## Deployment on Raspberry Pi

1. Cross-compile or build natively on the Pi
2. Copy binary to `/usr/local/bin/flux-isa-std`
3. Create a systemd service. A program runs once and exits, with status 1 if a constraint fails:

```ini
[Unit]
Description=FLUX ISA Edge Node
After=network.target

[Service]
Type=oneshot
ExecStart=/usr/local/bin/flux-isa-std run /data/flux/program.flux
User=flux

[Install]
WantedBy=multi-user.target
```

## License

MIT, see [LICENSE](LICENSE). (Version 0.1.0 on crates.io was published under Apache-2.0 and stays so.)
