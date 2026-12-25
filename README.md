# flux-isa-std

Standard library FLUX ISA constraint VM for embedded Linux — Raspberry Pi, BeagleBone, NanoPi, Jetson Nano edge nodes.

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
- **Sonar Physics** — Mackenzie 1981 sound speed, wavelength, travel time, and a rough absorption estimate. The absorption function is **not** the Francois-Garrison model: at 50 kHz, 15 °C, 35 PSU and 0 m it gives 2.5 dB/km where the full 1982 formula gives about 14. Do not rely on it.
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

Apache-2.0
