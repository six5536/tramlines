//! `check_against`: a document against a schema, every grammar rule key
//! applied. What lies outside the document, the host answers through
//! [`Host`].

mod anchors;
mod blocks;
pub(crate) use blocks::unit_of;
pub(crate) use bound::refused_value;
mod bound;
mod checker;
mod claim;
mod divide;
pub mod example;
mod examples;
mod free;
mod frontmatter;
mod group;
mod guidance;
mod headings;
mod host;
mod keys;
mod label;
mod limits;
mod markers;
mod output;
mod rules;
mod schema;
mod sections;
mod spelling;
mod sure;
mod trial;
mod written;

pub use anchors::{heading_col, placements};
pub(crate) use checker::{At, Broken, Checker, Occurrence, Took, TookBy, check_taking, quoted};
pub use checker::{CheckOptions, check_against};
pub use examples::{ExampleText, check_examples};
pub use guidance::{GuidanceText, check_guidance};
pub use headings::{HeadingMatch, MatchedBy, match_headings};
pub use host::{DocView, Host, LabelFacts, NullHost, SkeletonFront, Subject};
pub(crate) use label::words_of;
pub(crate) use output::rules_named;
pub use output::{
    Accepted, Capture, CheckOutput, Gate, LabelRepair, Paired, Placement, Repair, Spot,
};
pub use schema::check_schema;
pub use spelling::respelt;
pub(crate) use written::{Probe, reads_back};
