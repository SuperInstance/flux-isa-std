//! The envelope, against the vectors shared by the five FLUX versions.

use flux_isa_std::bytecode::FluxBytecode;
use flux_isa_std::envelope::{open, seal, EnvelopeError};
use flux_isa_std::{FluxInstruction, FluxOpCode as Op, FluxVM};
use serde_json::Value;

fn vectors(list: &str) -> Vec<(String, String, Vec<u8>)> {
    let json: Value = serde_json::from_str(include_str!("../test-vectors/envelope.json")).unwrap();
    let text = |v: &Value, key: &str| v[key].as_str().unwrap_or("").to_string();
    json[list]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let hex = text(v, "hex");
            let bytes = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect();
            (text(v, "reader"), text(v, "why"), bytes)
        })
        .collect()
}

fn mine() -> Vec<u8> {
    vectors("programs")
        .into_iter()
        .find(|v| v.0 == "std")
        .unwrap()
        .2
}

/// Push two numbers, add, halt.
fn program() -> FluxBytecode {
    FluxBytecode::new(vec![
        FluxInstruction::new(Op::Push).with_operand(2.0),
        FluxInstruction::new(Op::Push).with_operand(3.0),
        FluxInstruction::new(Op::Add),
        FluxInstruction::new(Op::Halt),
    ])
}

#[test]
fn seals_to_exactly_the_vector_and_opens_again() {
    assert_eq!(seal(&program()), mine());
    let opened = open(&mine()).unwrap();
    assert_eq!(opened.encode(), program().encode());
    let mut vm = FluxVM::with_default_config();
    vm.execute_bytecode(&opened).unwrap();
    assert_eq!(vm.stack(), [5.0]);
}

#[test]
fn refuses_the_other_four_and_says_which() {
    let mut refused = 0;
    for (reader, _, bytes) in vectors("programs") {
        if reader == "std" {
            continue;
        }
        let error = open(&bytes).unwrap_err();
        assert!(matches!(error, EnvelopeError::WrongDialect(d) if d == bytes[5]));
        assert!(
            error.to_string().contains(&format!("({reader})")),
            "{error}"
        );
        refused += 1;
    }
    assert_eq!(refused, 4);
}

#[test]
fn refuses_every_damaged_vector_and_says_why() {
    for (reader, why, bytes) in vectors("damaged") {
        let error = open(&bytes).unwrap_err();
        if reader != "std" {
            continue;
        }
        let right = match why.as_str() {
            "magic" => matches!(error, EnvelopeError::NotAnEnvelope),
            "version" => matches!(error, EnvelopeError::UnsupportedVersion(2)),
            "dialect" => matches!(error, EnvelopeError::WrongDialect(6)),
            "reserved" => matches!(error, EnvelopeError::NotZero),
            "too_short" | "too_long" => matches!(error, EnvelopeError::WrongLength),
            "crc" => matches!(error, EnvelopeError::BadCrc),
            _ => false,
        };
        assert!(right, "{why}: {error}");
    }
}

#[test]
fn refuses_every_single_bit_flip() {
    let good = mine();
    for bit in 0..good.len() * 8 {
        let mut bad = good.clone();
        bad[bit / 8] ^= 1 << (bit % 8);
        assert!(open(&bad).is_err(), "bit {bit}");
    }
}

#[test]
fn refuses_every_shorter_prefix_and_never_the_bare_form() {
    let good = mine();
    for n in 0..good.len() {
        assert!(open(&good[..n]).is_err(), "{n} bytes");
    }
    assert!(open(&program().encode()).is_err());
}

#[test]
fn random_bytes_never_crash() {
    let mut state = 1u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let good = mine();
    for i in 0..100_000 {
        let mut junk: Vec<u8> = (0..next() % 64).map(|_| next() as u8).collect();
        if i % 2 == 0 {
            // A good start, so that the later checks are reached.
            let keep = (next() as usize % 17).min(good.len());
            junk.splice(0..0, good[..keep].iter().copied());
        }
        assert!(open(&junk).is_err());
    }
}
