use engine::experiment::{Params, PendulumBob};
use sycamore::prelude::*;

fn bob_option(params: Signal<Params>, bob: PendulumBob, id: &'static str) -> View {
    let label = format!("{} ({:.0} g)", bob.name, bob.mass * 1000.0);
    let checked_bob = bob.clone();
    let chosen_bob = bob.clone();

    view! {
        div(class="choice") {
            input(
                r#type="radio",
                name="bob",
                id=id,
                checked=move || params.get_clone().bob == checked_bob,
                on:change=move |_| {
                    let mut value = params.get_clone();
                    value.bob = chosen_bob.clone();
                    params.set(value);
                },
            )
            label(r#for=id) { (label) }
        }
    }
}

#[component(inline_props)]
pub fn Bob(dialog_ref: NodeRef, params: Signal<Params>) -> View {
    let [first, second, third] = PendulumBob::presets();

    view! {
        dialog(ref=dialog_ref, class="variable-dialog", aria-labelledby="bob-title") {
            h1(id="bob-title") { "Select Bob" }
            form(method="dialog", class="picker") {
                fieldset(class="bob-options") {
                    legend { "Bob" }
                    (bob_option(params, first.clone(), "bob-100"))
                    (bob_option(params, second.clone(), "bob-30"))
                    (bob_option(params, third.clone(), "bob-20"))
                }
                button(class="select") { "Select" }
            }
        }
    }
}
