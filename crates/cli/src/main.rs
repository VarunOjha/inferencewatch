use std::process::ExitCode;

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("--version" | "-V") => {
            println!("iw {}", inferencewatch_engine::VERSION);
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("iw {}", inferencewatch_engine::VERSION);
            eprintln!(
                "Probe and benchmark commands arrive with milestone M3 (see docs/roadmap.md)."
            );
            ExitCode::from(2)
        }
    }
}
