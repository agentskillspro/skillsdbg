//! Converting between byte offsets and LSP positions (lines and UTF-16
//! columns).

use skillsdbg_core::Span;
use tower_lsp::lsp_types::{Position, Range};

/// Line starts of a text, for offset <-> position conversion.
pub struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    pub fn new(text: &'a str) -> Self {
        let mut starts = vec![0];
        starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
        Self { text, starts }
    }

    pub fn count(&self) -> u32 {
        self.starts.len() as u32
    }

    /// Line `n` without its line ending; empty past the end.
    pub fn line(&self, n: u32) -> &'a str {
        let Some(&start) = self.starts.get(n as usize) else {
            return "";
        };
        let end = self
            .starts
            .get(n as usize + 1)
            .map_or(self.text.len(), |e| e - 1);
        self.text[start..end].trim_end_matches('\r')
    }

    /// Position of byte offset `offset`.
    #[cfg(test)]
    pub fn position(&self, offset: usize) -> Position {
        let offset = offset.min(self.text.len());
        let line = self.starts.partition_point(|&s| s <= offset) - 1;
        let col = utf16_len(&self.text[self.starts[line]..offset]);
        Position::new(line as u32, col)
    }
}

pub fn utf16_len(s: &str) -> u32 {
    s.encode_utf16().count() as u32
}

/// Byte index in `line` of UTF-16 column `col` (clamped to the line).
pub fn byte_col(line: &str, col: u32) -> usize {
    let mut units = 0u32;
    for (i, c) in line.char_indices() {
        if units >= col {
            return i;
        }
        units += c.len_utf16() as u32;
    }
    line.len()
}

pub fn range(s: Span) -> Range {
    Range::new(
        Position::new(s.line, s.col),
        Position::new(s.end_line, s.end_col),
    )
}

/// Whether two ranges touch or overlap.
pub fn overlaps(a: Range, b: Range) -> bool {
    let key = |p: Position| (p.line, p.character);
    key(a.start) <= key(b.end) && key(b.start) <= key(a.end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_are_utf16() {
        let text = "a\r\nhé😀x\nlast";
        let l = Lines::new(text);
        assert_eq!(l.count(), 3);
        assert_eq!(l.line(0), "a");
        assert_eq!(l.line(1), "hé😀x");
        assert_eq!(l.line(9), "");
        // 😀 is two UTF-16 units.
        let x = text.find('x').unwrap();
        assert_eq!(l.position(x), Position::new(1, 4));
        assert_eq!(byte_col(l.line(1), 4), x - 3);
        assert_eq!(byte_col(l.line(1), 99), l.line(1).len());
    }
}
