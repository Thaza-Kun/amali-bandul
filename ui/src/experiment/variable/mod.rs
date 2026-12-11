pub mod bob;
pub mod length;
pub mod release_angle;

use crate::experiment::model::{Params, Role, Variable};
use sycamore::prelude::*;

fn role_section(variable: Variable, params: Signal<Params>) -> View {
    view! {
        button(
            r#type="button",
            "aria-pressed"=move || {
                if params.get_clone().role(variable) == Role::Manipulated {
                    "true"
                } else {
                    "false"
                }
            },
            class="role-toggle",
            on:click=move |_| {
                let mut value = params.get_clone();
                let role = match value.role(variable) {
                    Role::Constant => Role::Manipulated,
                    Role::Manipulated => Role::Constant,
                };
                value.set_role(variable, role);
                params.set(value);
            },
        ) {
            span {
                (move || match params.get_clone().role(variable) {
                    Role::Constant => "Constant",
                    Role::Manipulated => "Manipulated",
                })
            }
            span(class="switch", aria-hidden="true")
        }
    }
}

#[component(inline_props)]
pub fn VariableModal(
    dialog_ref: NodeRef,
    title_id: &'static str,
    title: &'static str,
    variable: Variable,
    params: Signal<Params>,
    children: View,
) -> View {
    view! {
        dialog(ref=dialog_ref, class="variable-dialog", aria-labelledby=title_id) {
            div(class="modal-header") {
                h2(id=title_id) { (title) }
                (role_section(variable, params))
            }
            form(method="dialog", class="picker") {
                (children)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::experiment::model::{MeasureTool, PendulumBob, Protractor, Rule};

    #[test]
    fn picker_tools_bound_values() {
        assert_eq!(PendulumBob::presets().len(), 3);

        let rule = Rule::default();
        assert_eq!(rule.snap(0.5004), 0.5);
        assert_eq!(rule.snap(1.0), 0.7);

        let mut protractor = Protractor::default();
        protractor.set_release_angle(120.0);
        assert_eq!(protractor.read(), 90.0);
    }
}
