//! The guide that `tramlines new` prints on stderr beside the skeleton: the
//! guidance of the schema as written, and the path of each complete example
//! of the new document's states, so that the writer reads the advice and
//! opens a whole document of the kind before writing.

use std::fmt::Write as _;

/// The guide as text: the command's line, then `guidance` where the schema
/// has one, then the path of each of `examples`, each on a line of its own.
// sokf-implements: CLI-12_AC-17
pub fn text(guidance: Option<&str>, examples: &[String]) -> String {
    let mut out = String::new();
    if let Some(guidance) = guidance.map(advice).filter(|g| !g.is_empty()) {
        let _ = write!(out, "\nThe guidance of the new document:\n\n{guidance}\n");
    }
    if !examples.is_empty() {
        out.push('\n');
    }
    for path in examples {
        let _ = writeln!(out, "Example: {path}");
    }
    out
}

/// `guidance` without the blank lines at its ends, which are no part of the
/// advice, and with the indent of its first line that holds text.
fn advice(guidance: &str) -> &str {
    let text = guidance.trim_end();
    let blank: usize = text
        .split_inclusive('\n')
        .take_while(|line| line.trim().is_empty())
        .map(str::len)
        .sum();
    &text[blank..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guidance_is_printed_without_its_blank_lines_at_its_ends() {
        assert_eq!(
            advice(" \t\r\n\n    code\nText.\n\n  \n"),
            "    code\nText."
        );
        assert_eq!(advice(" \n\t\n"), "");
        assert_eq!(
            text(Some("\n Advice.\n"), &["a.example.md".into()]),
            "\nThe guidance of the new document:\n\n Advice.\n\nExample: a.example.md\n"
        );
        assert_eq!(text(Some(" \n"), &[]), "");
    }
}
