//! Browser-independent pendulum engine.
//!
//! `physics` owns simulation and swing detection; `experiment` owns measure tools, parameters,
//! readings, results and export. The two host examples under `examples/` exercise each layer.

pub mod experiment;
pub mod physics;
