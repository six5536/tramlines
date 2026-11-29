//! The core grammar and the layers on it, schema validation, the lowering
//! of the keys every format shares, the format registry, and id templates.

mod embedded;
mod format;
mod id_template;
mod lower;
mod meta;
mod model;
mod patch;
mod regex;
mod registry;
mod shape;
mod taken;
mod template;
mod types;
mod validate;

pub use embedded::grammar_text;
pub(crate) use format::reads;
pub use format::{
    Captured, Format, FormatMatch, FormatVariant, Prohibition, captured, prohibitions, refused,
    refused_as, refused_masked, refused_quoting,
};
pub use id_template::{IdTemplate, Token};
pub use lower::{
    CORE_SCHEMA_KEYS, Lowerer, bool_of, derivation, extensions, list_of, lower_common,
    lower_formats, str_of, usize_of,
};
pub use meta::{Grammar, KeyDef, RuleMap, TypeName, load_core_grammar, parse_grammar};
#[expect(
    deprecated,
    reason = "because the deprecated `Example` stays in the API until a release removes it"
)]
pub use model::Example;
pub use model::{
    Condition, CoreSchema, DerivationSource, FmFormat, FrontmatterConstraint, KeyDerivation,
    LifecycleDimension, Limit, LimitKind, Only, RuleCommon, Scope, States, Text,
};
pub use regex::RegexCache;
pub use registry::{BrokenFormat, FormatRegistry, FormatSource, PackLayer};
pub use shape::{Quote, Shape, Squashed, has_hole, shape_of, squash, text_or_template};
pub use taken::Taken;
pub use template::{Failure, HOLE, Segment, Template as LineTemplate};
pub use types::{BUILT_INS, SLUG, TypeDef, TypeRegistry, is_hole_name};
pub use validate::{validate_map, validate_schema};
