//! Runs the counts of `mix/mix.py` named in `mix/job.txt` against the engine's binary.
#[test]
fn counts_on_mixed_parts() {
    let root = env!("CARGO_MANIFEST_DIR");
    let job = std::fs::read_to_string(format!("{root}/mix/job.txt")).unwrap();
    let run = std::process::Command::new("python3")
        .args([&format!("{root}/mix/mix.py"), env!("CARGO_BIN_EXE_MoruMori-1"), job.trim()])
        .status()
        .unwrap();
    assert!(run.success());
}
