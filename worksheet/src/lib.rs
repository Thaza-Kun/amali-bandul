//! Interactive worksheet plots built on `ruviz`.

#[cfg(target_arch = "wasm32")]
mod graphing;
#[cfg(target_arch = "wasm32")]
mod sycamore_adapter;
#[cfg(all(target_arch = "wasm32", test))]
mod tests;

#[cfg(target_arch = "wasm32")]
pub use graphing::{Graph, GraphDType, Viewport};
#[cfg(target_arch = "wasm32")]
pub use sycamore_adapter::{GraphingAdapter, SycamoreAdapter};
