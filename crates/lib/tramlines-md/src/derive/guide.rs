//! The guide of a schema at some states, as a host asks for it: the
//! guidance that the schema keeps, and each complete example that those
//! states admit, for the writer to read before writing. The guide gives
//! nothing for each part, because a writer reads advice cut into parts as a
//! list of rules.

use serde::Serialize;

use crate::{
    check::ExampleText,
    grammar::{Only, Schema, States},
};

// sokf:begin guide
/// The guide of a schema at some states: its guidance and the complete
/// examples that those states admit, as the host passed them to
/// `check::check_guidance` and `check::check_examples`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Guide {
    /// The text of the schema's guidance, or `None` where the host passed
    /// none.
    pub guidance: Option<String>,
    /// Each complete example whose states the states of the guide admit,
    /// in the order of the combinations, with the path and the text that
    /// the host gave it.
    pub examples: Vec<ExampleText>,
}
// sokf:end guide

/// The guidance of `schema` and each of its complete examples whose states
/// `states` admit: for each dimension that `states` names, the example's
/// own state is one of those named. `states` need not be a document's own:
/// a host can ask for the guide of a state that a document is moving to,
/// or leave a dimension out, and several examples then fit.
// sokf-implements: TLMD_320
// sokf-implements: MD-13_AC-7
// sokf:begin guide
pub fn guide(schema: &Schema, states: &States) -> Guide {
    // sokf:end guide
    let asked = Only(states.0.clone());
    Guide {
        guidance: schema.guidance.as_ref().map(|g| g.text.clone()),
        examples: schema
            .examples
            .iter()
            .filter(|e| asked.admits(&e.states))
            .map(|e| ExampleText {
                path: e.path.clone(),
                text: e.text.clone(),
            })
            .collect(),
    }
}
