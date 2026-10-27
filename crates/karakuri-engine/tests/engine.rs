//! Integration tests for `karakuri-engine`.

#[path = "common/mod.rs"]
pub mod common;
pub use common as engine_common;

#[path = "engine/amplify.rs"]
mod amplify;
#[path = "engine/beats.rs"]
mod beats;
#[path = "engine/binding.rs"]
mod binding;
#[path = "engine/camera.rs"]
mod camera;
#[path = "engine/chain_swap.rs"]
mod chain_swap;
#[path = "engine/compaction.rs"]
mod compaction;
#[path = "engine/deck.rs"]
mod deck;
#[path = "engine/deform.rs"]
mod deform;
#[path = "engine/depth.rs"]
mod depth;
#[path = "engine/derive.rs"]
mod derive;
#[path = "engine/estimate.rs"]
mod estimate;
#[path = "engine/field.rs"]
mod field;
#[path = "engine/fullscreen.rs"]
mod fullscreen;
#[path = "engine/generated.rs"]
mod generated;
#[path = "engine/governor.rs"]
mod governor;
#[path = "engine/gpu_tests_are_under_mod_gpu.rs"]
mod gpu_tests_are_under_mod_gpu;
#[path = "engine/hot_swap.rs"]
mod hot_swap;
#[path = "engine/lifecycle.rs"]
mod lifecycle;
#[path = "engine/lines.rs"]
mod lines;
#[path = "engine/live_param.rs"]
mod live_param;
#[path = "engine/master.rs"]
mod master;
#[path = "engine/merge.rs"]
mod merge;
#[path = "engine/meter.rs"]
mod meter;
#[path = "engine/mixer_solo_mute.rs"]
mod mixer_solo_mute;
#[path = "engine/offscreen.rs"]
mod offscreen;
#[path = "engine/overdraw.rs"]
mod overdraw;
#[path = "engine/preview.rs"]
mod preview;
#[path = "engine/priming.rs"]
mod priming;
#[path = "engine/probe.rs"]
mod probe;
#[path = "engine/publish.rs"]
mod publish;
#[path = "engine/render_graph.rs"]
mod render_graph;
#[path = "engine/set_l5.rs"]
mod set_l5;
#[path = "engine/sources.rs"]
mod sources;
#[path = "engine/storage.rs"]
mod storage;
#[path = "engine/tonemap.rs"]
mod tonemap;
#[path = "engine/transport.rs"]
mod transport;
#[path = "engine/vector_param.rs"]
mod vector_param;
#[path = "engine/weighted.rs"]
mod weighted;
