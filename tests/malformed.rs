//! Broken sensors and malformed programs are errors.

use flux_isa_std::bytecode::{FluxBytecode, FLUX_MAGIC};
use flux_isa_std::gate::{GateConfig, GateVerdict, QualityGate};
use flux_isa_std::vm::{FluxVM, VMConfig, VMError};
use flux_isa_std::{FluxInstruction, FluxOpCode as Op};

fn op(o: Op) -> FluxInstruction {
    FluxInstruction::new(o)
}

fn with(o: Op, x: f64) -> FluxInstruction {
    op(o).with_operand(x)
}

fn run(program: Vec<FluxInstruction>) -> Result<Vec<f64>, VMError> {
    let mut vm = FluxVM::with_default_config();
    vm.execute_instructions(program)?;
    Ok(vm.stack().to_vec())
}

/// A broken sensor gives "not a number". No constraint may call that met.
#[test]
fn assert_and_check_fail_on_not_a_number() {
    assert!(matches!(
        run(vec![with(Op::Push, f64::NAN), op(Op::Assert)]),
        Err(VMError::AssertionFailed { .. })
    ));
    assert!(matches!(
        run(vec![with(Op::Push, f64::NAN), op(Op::Check)]),
        Err(VMError::ConstraintFailed { .. })
    ));
}

/// Nothing may turn "not a number" back into "true".
#[test]
fn no_opcode_turns_not_a_number_into_a_pass() {
    let nan = || with(Op::Push, f64::NAN);
    let one = || with(Op::Push, 1.0);
    let mut passed = Vec::new();
    for o in [
        Op::Eq,
        Op::Ne,
        Op::Lt,
        Op::Gt,
        Op::Le,
        Op::Ge,
        Op::And,
        Op::Or,
        Op::Xor,
        Op::Shl,
    ] {
        for program in [vec![nan(), one()], vec![one(), nan()]] {
            // The result itself, and its negation.
            for negate in [false, true] {
                let mut p = program.clone();
                p.push(op(o));
                if negate {
                    p.push(op(Op::Not));
                }
                p.push(op(Op::Assert));
                if run(p).is_ok() {
                    passed.push(format!("{o} negate={negate}"));
                }
            }
        }
    }
    if run(vec![nan(), op(Op::Not), op(Op::Assert)]).is_ok() {
        passed.push("NOT".into());
    }
    assert!(passed.is_empty(), "passed on NaN: {passed:?}");
}

#[test]
fn not_a_number_is_not_an_address_or_a_target() {
    for x in [f64::NAN, -1.0, f64::NEG_INFINITY, f64::INFINITY] {
        assert!(
            run(vec![with(Op::Push, x), op(Op::Load)]).is_err(),
            "LOAD {x}"
        );
        assert!(
            run(vec![with(Op::Push, 1.0), with(Op::Store, x)]).is_err(),
            "STORE {x}"
        );
        for o in [Op::Jmp, Op::Call] {
            // Target 1 is HALT, so only a bad target can fail.
            let p = vec![with(o, x), op(Op::Halt)];
            assert!(run(p.clone()).is_err(), "{o} {x}");
            assert!(FluxBytecode::new(p).validate().is_err(), "validate {o} {x}");
        }
    }
}

#[test]
fn push_without_an_operand_is_an_error() {
    assert!(run(vec![op(Op::Push)]).is_err());
    assert!(run(vec![op(Op::LoadConst)]).is_err());
}

#[test]
fn a_full_stack_is_an_overflow() {
    let mut vm = FluxVM::new(VMConfig {
        max_stack_size: 2,
        ..VMConfig::default()
    });
    let e = vm
        .execute_instructions(vec![with(Op::Push, 1.0), with(Op::Jmp, 0.0)])
        .unwrap_err();
    assert!(e.to_string().contains("Stack overflow"), "{e}");
}

#[test]
fn stepping_obeys_the_step_limit() {
    let mut vm = FluxVM::new(VMConfig {
        max_instructions: 10,
        ..VMConfig::default()
    });
    vm.load_instructions(vec![with(Op::Jmp, 0.0)]);
    let mut steps = 0;
    while let Ok(true) = vm.step() {
        steps += 1;
        assert!(steps <= 10, "step() ran past the limit");
    }
    assert!(vm.step().is_err());
}

#[test]
fn loading_again_starts_again() {
    let mut vm = FluxVM::with_default_config();
    vm.load_instructions(vec![op(Op::Halt)]);
    vm.step().unwrap();
    vm.load_instructions(vec![with(Op::Push, 1.0)]);
    vm.step().unwrap();
    assert_eq!(vm.stack(), &[1.0]);
}

#[test]
fn print_in_a_loop_is_bounded() {
    let e = run(vec![
        with(Op::Push, f64::MAX),
        op(Op::Print),
        with(Op::Jmp, 0.0),
    ])
    .unwrap_err();
    assert!(e.to_string().contains("Output limit"), "{e}");
}

#[test]
fn a_trace_is_bounded() {
    let mut vm = FluxVM::new(VMConfig {
        trace_enabled: true,
        max_instructions: 10_000,
        ..VMConfig::default()
    });
    let mut program: Vec<_> = (0..1000).map(|_| with(Op::Push, 1.0)).collect();
    program.push(op(Op::Nop));
    program.push(with(Op::Jmp, 1000.0));
    assert!(vm.execute_instructions(program).is_err());
    let values: usize = vm
        .trace()
        .iter()
        .map(|t| t.stack_before.len() + t.stack_after.len())
        .sum();
    assert!(values <= 4_200_000, "trace holds {values} values");
}

fn header(version: u16, count: u32) -> Vec<u8> {
    let mut buf = FLUX_MAGIC.to_vec();
    buf.extend_from_slice(&version.to_le_bytes());
    buf.extend_from_slice(&count.to_le_bytes());
    buf
}

/// A count the file cannot hold is an error.
#[test]
fn a_count_the_file_cannot_hold_is_an_error() {
    assert!(FluxBytecode::decode(&header(1, u32::MAX)).is_err());
}

#[test]
fn decode_rejects_leftover_bytes_and_version_zero() {
    let mut extra = header(1, 0);
    extra.push(0x60);
    assert!(FluxBytecode::decode(&extra).is_err());
    assert!(FluxBytecode::decode(&header(0, 0)).is_err());
}

#[test]
#[should_panic(expected = "too many operands")]
fn encode_refuses_an_operand_count_that_does_not_fit() {
    op(Op::Nop).with_operands(&[0.0; 256]).encode();
}

#[test]
fn a_bounded_gate_rejects_not_a_number() {
    let gate = QualityGate::new(GateConfig {
        min_length: 1,
        min_value: Some(0.0),
        max_value: Some(10.0),
        ..GateConfig::default()
    });
    for text in ["NaN", "-nan", "  NAN  "] {
        assert!(matches!(gate.check(text), GateVerdict::Reject(_)), "{text}");
    }
    assert!(matches!(gate.check("5"), GateVerdict::Accept));
}
