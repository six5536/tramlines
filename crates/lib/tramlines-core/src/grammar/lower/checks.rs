//! The checks of a rule the generic check cannot see that every format
//! shares: the bounds of a count.

use super::Lowerer;
use crate::grammar::Limit;

impl Lowerer<'_> {
    /// A rule's `min` is at most the count of its `max`, soft or hard.
    // sokf-implements: TL_98
    pub fn check_bounds(&mut self, line: usize, min: usize, max: Option<&Limit>) {
        if let Some(max) = max.map(|m| m.count)
            && min > max
        {
            self.fail(line, "TL_98", format!("`min` {min} is above `max` {max}"));
        }
    }
}
