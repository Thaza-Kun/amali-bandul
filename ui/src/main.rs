#[cfg(all(target_arch = "wasm32", not(test)))]
use ui::skeleton;

#[cfg(all(target_arch = "wasm32", not(test)))]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
fn app_start() {
    sycamore::render(skeleton::Skeleton);
}

#[cfg(all(target_arch = "wasm32", test))]
pub mod browser_tests;

fn main() {}
