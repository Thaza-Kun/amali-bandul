use crate::experiment::model::{Params, PendulumBob, Role, Variable};
use crate::experiment::variable::VariableModal;
use sycamore::prelude::*;

fn bob_option(params: Signal<Params>, bob: PendulumBob, id: &'static str) -> View {
    let label = format!("{:.2} kg", bob.mass);
    let checked_bob = bob.clone();
    let chosen_bob = bob.clone();

    view! {
        div(class="choice") {
            input(
                r#type="radio",
                name="bob",
                id=id,
                checked=move || params.get_clone().bob == checked_bob,
                disabled=move || params.get_clone().role(Variable::Bob) == Role::Constant,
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
        VariableModal(
            dialog_ref=dialog_ref,
            title_id="bob-title",
            title="Bob",
            variable=Variable::Bob,
            params=params,
            children=view! {
                fieldset(class="bob-options") {
                    (bob_option(params, first.clone(), "bob-100"))
                    (bob_option(params, second.clone(), "bob-30"))
                    (bob_option(params, third.clone(), "bob-20"))
                }
                button(class="select") { "Select" }
            },
        )
    }
}
