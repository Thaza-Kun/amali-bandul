use crate::experiment::{
    show_dialog,
    variable::{bob::Bob, length::Length, release_angle::ReleaseAngle},
};
use engine::experiment::{Params, Role, Variable};
use sycamore::prelude::*;

fn role_label(role: Role) -> &'static str {
    match role {
        Role::Constant => "Constant",
        Role::Manipulated => "Manipulated",
    }
}

#[component(inline_props)]
pub fn VariablesView(dialog_ref: NodeRef, params: Signal<Params>) -> View {
    let bob_dialog = create_node_ref();
    let length_dialog = create_node_ref();
    let angle_dialog = create_node_ref();

    view! {
        dialog(ref=dialog_ref, class="variables-dialog", aria-labelledby="variables-title") {
            h1(id="variables-title") { "Setup: Variables" }
            ul(class="variable-list", "role"="list") {
                li {
                    button("aria-haspopup"="dialog", on:click=move |_| show_dialog(bob_dialog)) {
                        span { (move || format!("Bob: {}", params.get_clone().bob.name)) }
                        span { " — " }
                        span { (move || role_label(params.get_clone().role(Variable::Bob))) }
                    }
                }
                li {
                    button("aria-haspopup"="dialog", on:click=move |_| show_dialog(length_dialog)) {
                        span { (move || format!("Length: {:.2} m", params.get_clone().length_m)) }
                        span { " — " }
                        span { (move || role_label(params.get_clone().role(Variable::Length))) }
                    }
                }
                li {
                    button("aria-haspopup"="dialog", on:click=move |_| show_dialog(angle_dialog)) {
                        span { (move || format!("Release Angle: {:.0}°", params.get_clone().release_angle_deg)) }
                        span { " — " }
                        span { (move || role_label(params.get_clone().role(Variable::ReleaseAngle))) }
                    }
                }
            }
            form(method="dialog") {
                button { "Close" }
            }
        }
        Bob(dialog_ref=bob_dialog, params=params)
        Length(dialog_ref=length_dialog, params=params)
        ReleaseAngle(dialog_ref=angle_dialog, params=params)
    }
}
