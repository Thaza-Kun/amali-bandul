//! Interactive worksheet plots built on `ruviz-web`.

#[cfg(target_arch = "wasm32")]
mod graphing;
#[cfg(target_arch = "wasm32")]
mod sycamore_adapter;
#[cfg(target_arch = "wasm32")]
mod worksheet;

#[cfg(target_arch = "wasm32")]
pub use graphing::{Graphing, GraphingBuilder, Viewport};
#[cfg(target_arch = "wasm32")]
pub use sycamore_adapter::{GraphingAdapter, SycamoreAdapter};
#[cfg(target_arch = "wasm32")]
pub use worksheet::Worksheet;

#[cfg(not(target_arch = "wasm32"))]
compile_error! {"worksheet only provides browser bindings on wasm32-unknown-unknown"}
