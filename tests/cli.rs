//! The command line reads bare and sealed program files.

use std::process::Command;

use flux_isa_std::bytecode::FluxBytecode;
use flux_isa_std::envelope::seal;
use flux_isa_std::{FluxInstruction, FluxOpCode as Op};

fn run(name: &str, contents: &[u8]) -> (bool, String) {
    let path = std::env::temp_dir().join(format!("flux-std-{}-{name}", std::process::id()));
    std::fs::write(&path, contents).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_flux-isa-std"))
        .arg("run")
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    let text = [out.stdout, out.stderr].concat();
    (out.status.success(), String::from_utf8_lossy(&text).into())
}

#[test]
fn run_takes_bare_and_sealed_files() {
    let program = FluxBytecode::new(vec![
        FluxInstruction::new(Op::Push).with_operand(2.0),
        FluxInstruction::new(Op::Push).with_operand(3.0),
        FluxInstruction::new(Op::Add),
    ]);
    for (name, bytes) in [("bare", program.encode()), ("sealed", seal(&program))] {
        let (ok, text) = run(name, &bytes);
        assert!(ok && text.contains("[5.0]"), "{name}: {text}");
    }
    let mut damaged = seal(&program);
    *damaged.last_mut().unwrap() ^= 1;
    let (ok, text) = run("damaged", &damaged);
    assert!(!ok && text.contains("CRC"), "{text}");
}
