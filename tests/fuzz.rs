//! Random programs and random bytes through the decoder and the VM. Nothing
//! may panic, and a run can never pass its step or stack limit.
//! The generator is seeded, so a failure repeats.

use flux_isa_std::bytecode::{FluxBytecode, FLUX_MAGIC};
use flux_isa_std::vm::{FluxVM, VMConfig};
use flux_isa_std::{FluxInstruction, FluxOpCode};

const PROGRAMS: u32 = 300_000;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> usize {
        (self.next() % n) as usize
    }

    fn operand(&mut self) -> f64 {
        const SPECIAL: [f64; 9] = [
            0.0,
            -0.0,
            1.0,
            -1.0,
            f64::MAX,
            f64::MIN_POSITIVE,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        match self.below(3) {
            0 => f64::from_bits(self.next()),
            1 => SPECIAL[self.below(SPECIAL.len() as u64)],
            _ => self.below(20) as f64 - 5.0,
        }
    }

    fn opcode(&mut self) -> FluxOpCode {
        // Push often, or most programs underflow on the first instruction.
        if self.below(5) < 2 {
            return FluxOpCode::Push;
        }
        loop {
            if let Some(op) = FluxOpCode::from_byte(self.next() as u8) {
                return op;
            }
        }
    }

    /// A wire-format program, sometimes damaged.
    fn program(&mut self) -> Vec<u8> {
        let count = if self.below(20) == 0 {
            self.below(200)
        } else {
            self.below(16)
        };
        let instructions = (0..count)
            .map(|_| {
                let op = self.opcode();
                let mut i = FluxInstruction::new(op);
                // Now and then the wrong number of operands.
                let n = match self.below(20) {
                    0 => self.below(4),
                    _ => op.operand_count(),
                };
                for _ in 0..n {
                    i = i.with_operand(self.operand());
                }
                i
            })
            .collect();
        let mut buf = FluxBytecode::new(instructions).encode();
        if self.below(5) == 0 {
            for _ in 0..=self.below(4) {
                let at = self.below(buf.len() as u64);
                buf[at] = self.next() as u8;
            }
            if self.below(2) == 0 {
                buf.truncate(self.below(buf.len() as u64 + 1));
            }
        }
        buf
    }
}

fn config() -> VMConfig {
    VMConfig {
        max_stack_size: 64,
        max_call_depth: 8,
        memory_size: 16,
        max_instructions: 500,
        ..VMConfig::default()
    }
}

#[test]
fn random_programs_never_panic() {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let mut vm = FluxVM::new(config());
    let (mut decoded, mut finished) = (0, 0);

    for n in 0..PROGRAMS {
        let buf = rng.program();
        let Ok(bytecode) = FluxBytecode::decode(&buf) else {
            continue;
        };
        decoded += 1;
        let _ = bytecode.validate();
        if n % 1000 == 0 {
            let _ = bytecode.disassemble();
        }
        if vm.execute_bytecode(&bytecode).is_ok() {
            finished += 1;
        }
        assert!(vm.stack().len() <= 64);

        // The same program one step at a time must also stop.
        if rng.below(10) == 0 {
            vm.load_instructions(bytecode.instructions);
            let mut steps = 0;
            while let Ok(true) = vm.step() {
                steps += 1;
                assert!(steps <= 500);
            }
        }
    }

    println!("programs={PROGRAMS} decoded={decoded} ran_to_end={finished}");
    assert!(decoded > PROGRAMS / 2 && finished > PROGRAMS / 20);
}

#[test]
fn random_noise_never_panics() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut vm = FluxVM::new(config());
    let mut decoded = 0;
    for _ in 0..PROGRAMS {
        let mut buf = Vec::new();
        // Half start with a good header, to get past it.
        if rng.below(2) == 0 {
            buf.extend_from_slice(&FLUX_MAGIC);
            buf.extend_from_slice(&1u16.to_le_bytes());
            let count = match rng.below(4) {
                0 => rng.next() as u32,
                _ => rng.below(4) as u32,
            };
            buf.extend_from_slice(&count.to_le_bytes());
        }
        for _ in 0..rng.below(80) {
            buf.push(rng.next() as u8);
        }
        if let Ok(bytecode) = FluxBytecode::decode(&buf) {
            decoded += 1;
            let _ = vm.execute_bytecode(&bytecode);
        }
    }
    println!("noise={PROGRAMS} decoded={decoded}");
}
