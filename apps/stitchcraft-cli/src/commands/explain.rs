//! `stitch explain CODE`: a diagnostic's explanation, from the registry (the same text as its rustdoc and
//! its page in the diagnostics index).

use serde_json::{Value, json};
use stitchcraft_core::Code;

use super::Outcome;
use super::report::Report;
use crate::cli::ReportArgs;

/// Explains `code` (any case; `W0702` works too).
pub fn run(code: &str, args: &ReportArgs) -> Outcome {
    let wanted = code.trim().to_ascii_uppercase();
    let wanted = if wanted.starts_with("SC-") { wanted } else { format!("SC-{wanted}") };
    match Code::ALL.iter().find(|c| c.id() == wanted) {
        Some(code) => {
            let mut report = Report::new(args.report.as_deref());
            report.say("explained", facts(*code));
            match report.write(&[], &[], "") {
                Ok(()) => Outcome::done(format!("{code}: {}\n\n{}\n", code.title(), code.explanation())),
                Err(unwritten) => unwritten,
            }
        }
        None => Outcome::usage(format!("`{code}` is not a StitchCraft diagnostic code (they look like SC-W0702)")),
    }
}

/// What is known of `code`, as `stitch describe` and the report give it.
pub fn facts(code: Code) -> Value {
    json!({ "code": code.id(), "severity": code.severity().label(), "title": code.title(), "explanation": code.explanation() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::Status;

    #[test]
    fn explains_registered_codes_in_any_spelling() {
        for spelling in ["SC-W0702", "sc-w0702", "W0702"] {
            let out = run(spelling, &ReportArgs::default());
            assert_eq!(out.status, Status::Done);
            assert!(out.stdout.starts_with("SC-W0702: Design is larger than the comfort zone\n\nThe design fits the hoop"));
        }
        assert_eq!(run("SC-X9999", &ReportArgs::default()).status, Status::Usage);
    }
}
