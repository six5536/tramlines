//! The text that a repair or a skeleton writes, so that the parser reads it
//! back as what it means: the text of a heading, the escapes that a unit's
//! text can take, and what a written text reads back as where it reads
//! otherwise.

use std::borrow::Cow;

use super::{BlockKind, Dialect, parse, reading, segments};

/// `text`, the text of an ATX heading, as the line writes it after its
/// hashes, so that the parser reads it back as `text`: a run of `#` that
/// ends the text, after a space or a tab or alone, would be the heading's
/// closing sequence, so its first `#` is escaped (`TLMD_274`).
// sokf-implements: TLMD_274
pub(crate) fn atx_written(text: &str) -> Cow<'_, str> {
    let run = text.trim_end_matches('#').len();
    if run < text.len() && (run == 0 || text[..run].ends_with([' ', '\t'])) {
        Cow::Owned(format!("{}\\{}", &text[..run], &text[run..]))
    } else {
        Cow::Borrowed(text)
    }
}

/// The text that a heading bound to `value` holds: the value without the
/// whitespace at its ends, and each run of whitespace that holds a line
/// break as one space, because a heading holds neither, so the heading
/// that a repair writes reads as that text (`TLMD_282`, `TLMD_283`).
// sokf-implements: TLMD_282
// sokf-implements: TLMD_283
pub(crate) fn heading_text_of(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for (i, line) in value.trim().split(['\n', '\r']).enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if i > 0 && !out.is_empty() {
            out.push(' ');
        }
        out.push_str(line);
    }
    out
}

/// What a heading or a unit that a repair or a skeleton writes for a text
/// reads back as, where it reads otherwise than the text (`TLMD_276`,
/// `TLMD_277`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Back {
    /// No block stands on the line, as for an empty paragraph.
    Nothing,
    /// A block of another kind stands on the line, or holds the text of
    /// the item.
    Block(BlockKind),
    /// The heading or the unit reads this text, in the reading by which
    /// the check compares it.
    Text(String),
}

impl Back {
    /// The finding on `subject`, such as ``the frontmatter `title` ``,
    /// whose text is `text`, which the `noun` bound to it reads back as
    /// this, the kind of a block named as `dialect` names it.
    pub(crate) fn said(&self, subject: &str, text: &str, noun: &str, dialect: &Dialect) -> String {
        let held = if text.is_empty() {
            format!("{subject} is empty")
        } else {
            format!("{subject} holds {}", crate::text::code(text))
        };
        let back = match self {
            Back::Nothing => "nothing".to_string(),
            Back::Block(kind) => format!("{} block", kind.spoken_in(dialect)),
            Back::Text(t) if t.is_empty() => "no text".to_string(),
            Back::Text(t) => crate::text::code(t),
        };
        format!("{held}, which the {noun} bound to it can't hold: it reads back as {back}")
    }
}

/// The text that a heading of `level` writes for `text`, through
/// `atx_written`, where the heading reads back as `text` in the reading by
/// which the check matches a heading, parsed in `dialect`, or what it reads
/// back as (`TLMD_274`, `TLMD_276`, `TLMD_277`).
// sokf-implements: TLMD_276
// sokf-implements: TLMD_277
pub(crate) fn heading_written(level: u8, text: &str, dialect: &Dialect) -> Result<String, Back> {
    let written = atx_written(text).into_owned();
    let line = format!("{} {written}\n", "#".repeat(usize::from(level)));
    let body = parse(&line, 1, &segments(&line, 1, dialect), dialect);
    let Some(h) = body.headings.first() else {
        return Err(Back::Nothing);
    };
    let read = h.reading.or_written(&h.text).text.clone();
    if read == reading(text).text {
        Ok(written)
    } else {
        Err(Back::Text(read))
    }
}

/// `text` with a backslash before one of its first punctuation characters,
/// or before the `:` after the label of a link reference definition, in
/// order, each whose reading is the reading of `text`: the escapes that can
/// keep a text from starting a block or from joining the line above it.
pub(crate) fn escapes(text: &str) -> impl Iterator<Item = String> + '_ {
    let meant = reading(text).text;
    // A block starts within the first few punctuation characters of its
    // line, or at the `:` after the label of a link reference definition, so
    // the search stops there.
    let colon = text.find("]:").map(|i| i + 1);
    text.char_indices()
        .filter(|(_, c)| c.is_ascii_punctuation() && *c != '\\')
        .map(|(i, _)| i)
        .take(CANDIDATES)
        .chain(colon)
        .map(|i| format!("{}\\{}", &text[..i], &text[i..]))
        .filter(move |escaped| reading(escaped).text == meant)
}

/// How many punctuation characters at the start of a text the escape is
/// tried before: a block starts at its line's first characters, the
/// delimiter after the digits of an ordered marker, or the `:` after the
/// label of a link reference definition.
const CANDIDATES: usize = 16;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_reads_back_without_its_anchor_and_with_its_closing_run_escaped() {
        let dialect = Dialect::default();
        assert_eq!(
            heading_written(1, "Notes #", &dialect).as_deref(),
            Ok("Notes \\#")
        );
        assert_eq!(
            heading_written(2, "<div>", &dialect).as_deref(),
            Ok("<div>")
        );
        assert_eq!(
            heading_written(1, "x <a id=\"y\"></a>", &dialect),
            Err(Back::Text("x".to_string()))
        );
    }

    #[test]
    fn an_escape_keeps_the_reading_of_its_text() {
        let escaped: Vec<String> = escapes("# x").collect();
        assert_eq!(escaped.first().map(String::as_str), Some("\\# x"));
        assert!(escapes("[a]: /x").all(|e| reading(&e).text == reading("[a]: /x").text));
    }
}
