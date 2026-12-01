use engine::experiment::{MeasureTool, Params, Protractor};
use sycamore::prelude::*;

#[component(inline_props)]
pub fn ReleaseAngle(dialog_ref: NodeRef, params: Signal<Params>) -> View {
    let angle = create_signal(params.get_clone().release_angle_deg as f64);

    create_effect(move || {
        let mut protractor = Protractor::default();
        protractor.set_release_angle(angle.get() as f32);
        let snapped = protractor.read() as f64;
        let mut value = params.get_clone_untracked();
        if value.release_angle_deg as f64 != snapped {
            value.release_angle_deg = snapped as f32;
            params.set(value);
        }
    });

    view! {
        dialog(ref=dialog_ref, class="variable-dialog", aria-labelledby="angle-title") {
            h1(id="angle-title") { "Select Release Angle" }
            form(method="dialog", class="picker") {
                div(class="protractor", style=move || format!("--arm-angle: {}deg", -angle.get())) {
                    span(class="pivot", aria-hidden="true")
                    span(class="angle-arm", aria-hidden="true")
                    label(r#for="angle-slider") { "Angle rule" }
                    input(
                        id="angle-slider",
                        class="angle-slider",
                        r#type="range",
                        min="0",
                        max="90",
                        step="1",
                        bind:valueAsNumber=angle,
                    )
                    div(class="angle-scale", aria-hidden="true") {
                        span { "0°" }
                        span { "45°" }
                        span { "90°" }
                    }
                }
                div(class="input-row") {
                    button(
                        r#type="button",
                        on:click=move |_| angle.set((angle.get_untracked() - 1.0).clamp(0.0, 90.0)),
                    ) { "−" }
                    label(r#for="angle-input") { "Angle (°)" }
                    input(
                        id="angle-input",
                        r#type="number",
                        min="0",
                        max="90",
                        // Avoid native stepMismatch while the effect snaps to protractor precision.
                        step="any",
                        bind:valueAsNumber=angle,
                        on:change=move |_| {
                            let mut protractor = Protractor::default();
                            protractor.set_release_angle(angle.get_untracked() as f32);
                            angle.set(protractor.read() as f64);
                        },
                    )
                    button(
                        r#type="button",
                        on:click=move |_| angle.set((angle.get_untracked() + 1.0).clamp(0.0, 90.0)),
                    ) { "+" }
                }
                button(
                    class="select",
                    on:click=move |_| {
                        let mut protractor = Protractor::default();
                        protractor.set_release_angle(angle.get_untracked() as f32);
                        angle.set(protractor.read() as f64);
                    },
                ) { "Select" }
            }
        }
    }
}
