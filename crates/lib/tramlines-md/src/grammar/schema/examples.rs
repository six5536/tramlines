//! The complete examples that a schema keeps, and the combinations of
//! states that each of them stands for.

use super::{Schema, States, Taken};
use crate::RepoPath;

// sokf:begin example-document
/// A complete example of a schema, as the host passed it to
/// `check::check_examples`: a whole document of the schema's type, from a
/// file of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleDocument {
    /// The file of the example, which each finding of its check is on.
    pub path: RepoPath,
    /// The text of the example, as the host passed it.
    pub text: String,
    /// The states in its frontmatter, as `Schema::states` reads them: the
    /// states of a combination where it holds a declared state of each
    /// dimension.
    pub states: States,
}
// sokf:end example-document

// sokf:begin body-taken
/// The texts that the rules of the body took in the complete examples,
/// which `check::check_examples` keeps and a finding on a text that fails
/// its rule shows as the rule's example (`TL_150`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BodyTaken {
    /// Each paragraph, item, row, and image that a unit rule took, and each
    /// line of a fence that a line rule took, by the `Unit::index` of the
    /// rule.
    pub units: Taken<usize>,
    /// The target of each image and each region that a block took, by the
    /// `Block::index` of the block.
    pub targets: Taken<usize>,
}
// sokf:end body-taken

impl Schema {
    /// Each combination of the lifecycle's states, one state of each
    /// dimension, the states of a dimension in the order that the
    /// lifecycle declares them, and the first dimension varying slowest.
    /// A schema with no lifecycle has one combination, which names no
    /// state.
    // sokf-implements: MD-18_AC-5
    pub fn combinations(&self) -> Vec<States> {
        let mut out = vec![States::default()];
        for dim in &self.core.lifecycle {
            let mut next = Vec::new();
            for base in &out {
                for state in &dim.states {
                    let mut one = base.clone();
                    one.0.insert(dim.key.clone(), vec![state.clone()]);
                    next.push(one);
                }
            }
            out = next;
        }
        out
    }
}
