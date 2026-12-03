mod experiment;
mod skeleton;

use skeleton::Skeleton;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
fn app_start() {
    sycamore::render(Skeleton);
}

fn main() {}
