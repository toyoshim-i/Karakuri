//! The deck head chips and controls test suite.

pub(crate) use super::common;

#[path = "deck_head/common.rs"]
pub mod deck_head_common;

#[path = "deck_head/geometry_and_claims.rs"]
mod geometry_and_claims;

#[path = "deck_head/operations.rs"]
mod operations;
