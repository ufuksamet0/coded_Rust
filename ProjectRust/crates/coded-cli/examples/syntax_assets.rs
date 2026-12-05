//! Development/package evidence for the actual embedded grammar assets.
use coded_cli::tui::markdown::syntax;
use std::{io::Read, process::ExitCode};
fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("--licenses") => {
            println!(
                "Embedded syntax notices supplied by {}\n",
                two_face::acknowledgement::url()
            );
            for license in two_face::acknowledgement::listing().for_syntaxes() {
                println!(
                    "{}\n{}\n{}\n",
                    "=".repeat(72),
                    license.rel_path.display(),
                    license.text
                );
            }
            ExitCode::SUCCESS
        }
        Some("--coverage") => {
            let mut input = String::new();
            if std::io::stdin()
                .take(1024 * 1024)
                .read_to_string(&mut input)
                .is_err()
            {
                return ExitCode::FAILURE;
            }
            let Ok(languages) = serde_json::from_str::<Vec<String>>(&input) else {
                return ExitCode::FAILURE;
            };
            let rows:Vec<_>=languages.into_iter().map(|language|serde_json::json!({"supported":syntax::supported(&language),"language":language})).collect();
            match serde_json::to_string_pretty(&rows) {
                Ok(output) => {
                    println!("{output}");
                    ExitCode::SUCCESS
                }
                Err(_) => ExitCode::FAILURE,
            }
        }
        _ => {
            eprintln!("Use --licenses or --coverage (JSON language names on stdin).");
            ExitCode::FAILURE
        }
    }
}
