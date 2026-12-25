//! What each of the 37 opcodes means, including on NaN and the infinities.

use flux_isa_std::vm::{FluxVM, VMError};
use flux_isa_std::{FluxInstruction, FluxOpCode as Op};

const NAN: f64 = f64::NAN;
const INF: f64 = f64::INFINITY;

fn op(o: Op) -> FluxInstruction {
    FluxInstruction::new(o)
}

fn with(o: Op, x: f64) -> FluxInstruction {
    op(o).with_operand(x)
}

/// Push `inputs`, run `o`, return the stack.
fn apply(inputs: &[f64], o: Op) -> Result<Vec<f64>, VMError> {
    let mut program: Vec<_> = inputs.iter().map(|&x| with(Op::Push, x)).collect();
    program.push(op(o));
    let mut vm = FluxVM::with_default_config();
    vm.execute_instructions(program)?;
    Ok(vm.stack().to_vec())
}

/// Compare stacks, with NaN equal to NaN.
fn check(inputs: &[f64], o: Op, want: &[f64]) {
    let got = apply(inputs, o).unwrap_or_else(|e| panic!("{o} {inputs:?}: {e}"));
    let same = got.len() == want.len()
        && got
            .iter()
            .zip(want)
            .all(|(g, w)| g == w || (g.is_nan() && w.is_nan()));
    assert!(same, "{o} {inputs:?}: got {got:?}, want {want:?}");
}

#[test]
fn stack() {
    check(&[], Op::Nop, &[]);
    check(&[1.0], Op::Pop, &[]);
    check(&[1.0], Op::Dup, &[1.0, 1.0]);
    check(&[1.0, 2.0], Op::Swap, &[2.0, 1.0]);
    check(&[1.0, 2.0], Op::Over, &[1.0, 2.0, 1.0]);
    // ROT brings the third item to the top.
    check(&[1.0, 2.0, 3.0], Op::Rot, &[2.0, 3.0, 1.0]);
    check(&[7.0, 7.0], Op::Depth, &[7.0, 7.0, 2.0]);
    check(&[NAN], Op::Dup, &[NAN, NAN]);
    for (o, short) in [
        (Op::Pop, 0),
        (Op::Dup, 0),
        (Op::Swap, 1),
        (Op::Over, 1),
        (Op::Rot, 2),
    ] {
        assert!(apply(&vec![1.0; short], o).is_err(), "{o} underflow");
    }
}

#[test]
fn arithmetic() {
    check(&[7.0, 2.0], Op::Add, &[9.0]);
    check(&[7.0, 2.0], Op::Sub, &[5.0]);
    check(&[7.0, 2.0], Op::Mul, &[14.0]);
    check(&[7.0, 2.0], Op::Div, &[3.5]);
    check(&[7.0, 2.0], Op::Mod, &[1.0]);
    check(&[-7.0, 2.0], Op::Mod, &[-1.0]);
    check(&[7.0], Op::Negate, &[-7.0]);
    check(&[-7.0], Op::Abs, &[7.0]);
    check(&[INF, INF], Op::Sub, &[NAN]);
    check(&[0.0, INF], Op::Mul, &[NAN]);
    check(&[INF, INF], Op::Div, &[NAN]);
    check(&[1.0, INF], Op::Div, &[0.0]);
    check(&[INF, 2.0], Op::Mod, &[NAN]);
    for o in [Op::Add, Op::Sub, Op::Mul, Op::Div, Op::Mod] {
        check(&[NAN, 1.0], o, &[NAN]);
        check(&[1.0, NAN], o, &[NAN]);
    }
    for o in [Op::Div, Op::Mod] {
        for zero in [0.0, -0.0] {
            assert!(matches!(
                apply(&[1.0, zero], o),
                Err(VMError::DivisionByZero)
            ));
        }
    }
}

#[test]
fn logic() {
    for (a, b) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)] {
        let (p, q) = (a != 0.0, b != 0.0);
        let n = |x: bool| f64::from(u8::from(x));
        check(&[a, b], Op::And, &[n(p && q)]);
        check(&[a, b], Op::Or, &[n(p || q)]);
        check(&[a, b], Op::Xor, &[n(p ^ q)]);
    }
    check(&[0.0], Op::Not, &[1.0]);
    check(&[5.0], Op::Not, &[0.0]);
    check(&[INF], Op::Not, &[0.0]);
    check(&[NAN], Op::Not, &[NAN]);
    check(&[1.0, NAN], Op::And, &[NAN]);
    check(&[NAN, 1.0], Op::Or, &[NAN]);
    check(&[NAN, 0.0], Op::Xor, &[NAN]);
    // SHL works on whole numbers from 0 up.
    check(&[3.0, 2.0], Op::Shl, &[12.0]);
    check(&[NAN, 2.0], Op::Shl, &[NAN]);
}

#[test]
fn comparison() {
    // (a, b) then EQ NE LT GT LE GE of "a ? b".
    let ops = [Op::Eq, Op::Ne, Op::Lt, Op::Gt, Op::Le, Op::Ge];
    for (a, b, want) in [
        (1.0, 2.0, [0.0, 1.0, 1.0, 0.0, 1.0, 0.0]),
        (2.0, 2.0, [1.0, 0.0, 0.0, 0.0, 1.0, 1.0]),
        (INF, INF, [1.0, 0.0, 0.0, 0.0, 1.0, 1.0]),
        (-INF, INF, [0.0, 1.0, 1.0, 0.0, 1.0, 0.0]),
        (NAN, 1.0, [NAN; 6]),
        (1.0, NAN, [NAN; 6]),
        (NAN, NAN, [NAN; 6]),
    ] {
        for (o, w) in ops.into_iter().zip(want) {
            check(&[a, b], o, &[w]);
        }
    }
}

#[test]
fn control() {
    let run = |program: Vec<FluxInstruction>| {
        let mut vm = FluxVM::with_default_config();
        vm.execute_instructions(program)
            .map(|()| vm.stack().to_vec())
    };
    let push = |x| with(Op::Push, x);
    // JMP goes to the instruction with that index.
    assert_eq!(
        run(vec![with(Op::Jmp, 2.0), push(1.0), push(2.0)]).unwrap(),
        [2.0]
    );
    // CALL, then RET back to the next instruction.
    let called = vec![
        with(Op::Call, 3.0),
        push(2.0),
        op(Op::Halt),
        push(1.0),
        op(Op::Ret),
    ];
    assert_eq!(run(called).unwrap(), [1.0, 2.0]);
    // HALT stops. RET with no caller stops too.
    assert_eq!(run(vec![op(Op::Halt), push(1.0)]).unwrap(), [] as [f64; 0]);
    assert_eq!(run(vec![op(Op::Ret), push(1.0)]).unwrap(), [] as [f64; 0]);
    assert!(matches!(
        run(vec![with(Op::Jmp, 9.0)]),
        Err(VMError::InvalidJump { target: 9 })
    ));
    assert!(matches!(
        run(vec![with(Op::Call, 0.0)]),
        Err(VMError::CallStackOverflow { .. })
    ));
}

#[test]
fn memory() {
    let mut vm = FluxVM::with_default_config();
    vm.execute_instructions(vec![
        with(Op::LoadConst, 8.0),
        with(Op::Store, 3.0),
        with(Op::Push, 3.0),
        op(Op::Load),
    ])
    .unwrap();
    assert_eq!(vm.stack(), [8.0]);
    assert_eq!(vm.memory()[3], 8.0);
    assert!(matches!(
        apply(&[65536.0], Op::Load),
        Err(VMError::MemoryOutOfBounds { .. })
    ));
}

#[test]
fn constraints() {
    for o in [Op::Assert, Op::Check] {
        for met in [1.0, -1.0, INF, -INF] {
            check(&[met], o, &[]);
        }
        for unmet in [0.0, -0.0, NAN] {
            assert!(apply(&[unmet], o).is_err(), "{o} {unmet}");
        }
    }
}

#[test]
fn input_output() {
    for o in [Op::Print, Op::Emit] {
        let mut vm = FluxVM::with_default_config();
        vm.execute_instructions(vec![with(Op::Push, 2.5), op(o)])
            .unwrap();
        assert_eq!(vm.output(), ["2.5"]);
        assert!(vm.stack().is_empty());
    }
}
