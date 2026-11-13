// ABOUTME: runcompare: the Run Compare module. Stacked input lanes for every run on one map against a reference run,
// ABOUTME: aligned by race time or track position, and a table of checkpoint deltas and per-channel hold statistics.

mod compare;
mod module;

pub use module::RunCompareModule;
