//! Integration tests for `karakuri-console`.

#[path = "common/mod.rs"]
pub mod common;

#[path = "console/armed.rs"]
mod armed;
#[path = "console/arrangement.rs"]
mod arrangement;
#[path = "console/arrangement_pill.rs"]
mod arrangement_pill;
#[path = "console/audio_in.rs"]
mod audio_in;
#[path = "console/blend.rs"]
mod blend;
#[path = "console/carry.rs"]
mod carry;
#[path = "console/control_registry.rs"]
mod control_registry;
#[path = "console/deck_head.rs"]
mod deck_head;
#[path = "console/deck_name.rs"]
mod deck_name;
#[path = "console/drawer.rs"]
mod drawer;
#[path = "console/fader.rs"]
mod fader;
#[path = "console/focus.rs"]
mod focus;
#[path = "console/fold_grip.rs"]
mod fold_grip;
#[path = "console/font.rs"]
mod font;
#[path = "console/grammar.rs"]
mod grammar;
#[path = "console/head_words.rs"]
mod head_words;
#[path = "console/hover.rs"]
mod hover;
#[path = "console/keep_pill.rs"]
mod keep_pill;
#[path = "console/learn_pill.rs"]
mod learn_pill;
#[path = "console/library.rs"]
mod library;
#[path = "console/loading.rs"]
mod loading;
#[path = "console/look.rs"]
mod look;
#[path = "console/mask.rs"]
mod mask;
#[path = "console/master.rs"]
mod master;
#[path = "console/mcp_pill.rs"]
mod mcp_pill;
#[path = "console/mcp_server_pill.rs"]
mod mcp_server_pill;
#[path = "console/metered.rs"]
mod metered;
#[path = "console/mixer.rs"]
mod mixer;
#[path = "console/modal_overlay.rs"]
mod modal_overlay;
#[path = "console/moving.rs"]
mod moving;
#[path = "console/names.rs"]
mod names;
#[path = "console/node_keep.rs"]
mod node_keep;
#[path = "console/operations.rs"]
mod operations;
#[path = "console/outputs.rs"]
mod outputs;
#[path = "console/pane_target.rs"]
mod pane_target;
#[path = "console/panel.rs"]
mod panel;
#[path = "console/panel_column.rs"]
mod panel_column;
#[path = "console/param_fader.rs"]
mod param_fader;
#[path = "console/parked.rs"]
mod parked;
#[path = "console/pointed.rs"]
mod pointed;
#[path = "console/preview_caption.rs"]
mod preview_caption;
#[path = "console/preview_cells.rs"]
mod preview_cells;
#[path = "console/program_body.rs"]
mod program_body;
#[path = "console/prompt.rs"]
mod prompt;
#[path = "console/rearrange.rs"]
mod rearrange;
#[path = "console/rec_pill.rs"]
mod rec_pill;
#[path = "console/rend_row.rs"]
mod rend_row;
#[path = "console/repaint.rs"]
mod repaint;
#[path = "console/resolution.rs"]
mod resolution;
#[path = "console/schedulable.rs"]
mod schedulable;
#[path = "console/scroll.rs"]
mod scroll;
#[path = "console/sensitivity.rs"]
mod sensitivity;
#[path = "console/sequencer.rs"]
mod sequencer;
#[path = "console/slot_mcp_pill.rs"]
mod slot_mcp_pill;
#[path = "console/solo_pill.rs"]
mod solo_pill;
#[path = "console/staging.rs"]
mod staging;
#[path = "console/tally.rs"]
mod tally;
#[path = "console/tempo_figure.rs"]
mod tempo_figure;
#[path = "console/theme.rs"]
mod theme;
#[path = "console/tracker.rs"]
mod tracker;
#[path = "console/transcribed_constants_cite_the_mock.rs"]
mod transcribed_constants_cite_the_mock;
#[path = "console/transition.rs"]
mod transition;
#[path = "console/transport.rs"]
mod transport;
#[path = "console/view.rs"]
mod view;
#[path = "console/vocabulary.rs"]
mod vocabulary;
#[path = "console/webxr_mode.rs"]
mod webxr_mode;
#[path = "console/wiring.rs"]
mod wiring;
