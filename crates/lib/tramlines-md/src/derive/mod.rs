//! The skeleton of a new document, and the guide that a writer reads
//! beside it.
//!
//! The skeleton holds only what is true of the new document: the values
//! that the host gives it, what the schema fixes, and its states. A writer,
//! an agent most of all, who leaves an example in place leaves a document
//! that passes and says nothing true, so the skeleton holds no example, and
//! the guide shows the writer the schema's guidance and its complete
//! examples apart from the document.

mod blocks;
mod body;
mod deriver;
mod frontmatter;
mod guide;
mod labels;
mod skeleton;
mod text;
mod units;

use deriver::Deriver;
pub use guide::{Guide, guide};
pub use skeleton::{Refusal, SKELETON_GAPS, derived_title, no_template, skeleton};
pub(crate) use text::unwritable;
