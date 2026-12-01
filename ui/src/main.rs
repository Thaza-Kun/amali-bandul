mod app;
mod experiment;
mod skeleton;

use skeleton::Skeleton;
use sycamore::prelude::*;

fn main() {
    sycamore::render(Skeleton);
}
