#[cfg(not(feature = "itest"))]
fn main() {
    build_lib();
    let runner = cargo_godot_lib::GodotRunner::create(
        env!("CARGO_PKG_NAME"),
        &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../godot"),
    );
    if let Err(e) = runner.execute() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(feature = "itest")]
fn main() {
    build_lib();
    let runner = cargo_godot_lib::GodotRunner::create(
        env!("CARGO_PKG_NAME"),
        &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../godot"),
    );

    // Run with `cargo run --features itest` to run integration tests
    #[cfg(feature = "itest")]
    let runner = runner.godot_cli_arguments(vec![
        "--headless",
        "--scene",
        "res://addons/godot-bevy/test/TestRunner.tscn",
        "--quit-after",
        "10000",
    ]);

    if let Err(e) = runner.execute() {
        eprintln!("{e}");
        std::process::exit(1);
    }

    std::process::exit(godot_bevy_test::exit_code::read_and_cleanup_exit_code().unwrap_or(1));
}

fn build_lib() {
    let manifest_path = format!("{}/Cargo.toml", env!("CARGO_MANIFEST_DIR"));
    let mut args = vec!["build", "--manifest-path", &manifest_path, "--lib"];
    
    #[cfg(not(debug_assertions))]
    args.push("--release");
    
    let status = std::process::Command::new("cargo")
        .args(&args)
        .status()
        .expect("failed to invoke cargo build --lib");
    if !status.success() {
        eprintln!("cargo build --lib failed");
        std::process::exit(1);
    }
}
