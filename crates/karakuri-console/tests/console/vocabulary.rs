//! Vocabulary and arrangement operation mapping test suite.

pub(crate) use super::common;

#[path = "vocabulary/common.rs"]
pub mod vocabulary_common;

#[path = "vocabulary/op_mapping.rs"]
mod op_mapping;

#[path = "vocabulary/reachability.rs"]
mod reachability;
