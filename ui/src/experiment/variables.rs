use crate::experiment::model::{Params, Role, Variable};
use crate::experiment::{
    show_dialog,
    variable::{bob::Bob, length::Length, release_angle::ReleaseAngle},
};
use sycamore::prelude::*;

fn role_label(role: Role) -> &'static str {
    match role {
        Role::Constant => "Constant",
        Role::Manipulated => "Manipulated",
    }
}

#[component(inline_props)]
fn VariableListItem(params: Signal<Params>) -> View {
    let bob_dialog = create_node_ref();
    let length_dialog = create_node_ref();
    let angle_dialog = create_node_ref();

    view! {
        ul(class="variable-list", "role"="list") {
            li {
                button("aria-haspopup"="dialog", on:click=move |_| show_dialog(bob_dialog)) {
                    span { "Bob" }
                    span { (move || format!("{:.2} kg", params.get_clone().bob.mass)) }
                    span { (move || role_label(params.get_clone().role(Variable::Bob))) }
                }
            }
            li {
                button("aria-haspopup"="dialog", on:click=move |_| show_dialog(length_dialog)) {
                    span { "Length" }
                    span { (move || format!("{:.2} m", params.get_clone().length_m)) }
                    span { (move || role_label(params.get_clone().role(Variable::Length))) }
                }
            }
            li {
                button("aria-haspopup"="dialog", on:click=move |_| show_dialog(angle_dialog)) {
                    span { "Release Angle" }
                    span { (move || format!("{:.0}°", params.get_clone().release_angle_deg)) }
                    span { (move || role_label(params.get_clone().role(Variable::ReleaseAngle))) }
                }
            }
        }
        Bob(dialog_ref=bob_dialog, params=params)
        Length(dialog_ref=length_dialog, params=params)
        ReleaseAngle(dialog_ref=angle_dialog, params=params)
    }
}

#[component(inline_props)]
pub fn VariablesView(dialog_ref: NodeRef, params: Signal<Params>) -> View {
    view! {
        dialog(ref=dialog_ref, class="variables-dialog", aria-labelledby="variables-title") {
            h1(id="variables-title") { "Variables" }
            VariableListItem(params=params)
            form(method="dialog") {
                button { "Close" }
            }
        }
    }
}
