pub mod check;
pub mod cli;
pub mod detect;
pub mod diagnostics;
pub mod fallow;
pub mod folio;
pub mod guard;
pub mod live;
pub mod llm;
pub mod plan;
pub mod plugin;
pub mod profile;
pub mod propose;
pub mod report;
pub mod runner;
pub mod ui;
pub mod workspace;

pub use plugin_setup::{gojson, setup};
