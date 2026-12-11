use crate::experiment::model::{MeasureTool, Params, Protractor, Role, Variable};
use crate::experiment::variable::VariableModal;
use std::f64::consts::PI;
use sycamore::prelude::*;

const PIVOT_X: f64 = 170.0;
const PIVOT_Y: f64 = 30.0;
const TRACK_RADIUS: f64 = 150.0;
const ARM_RADIUS: f64 = 136.0;

fn polar(radius: f64, degrees: f64) -> (f64, f64) {
    let radians = degrees * PI / 180.0;
    (
        PIVOT_X + radius * radians.sin(),
        PIVOT_Y + radius * radians.cos(),
    )
}

fn arc_path(degrees: f64) -> String {
    let (x, y) = polar(TRACK_RADIUS, degrees);
    format!("M 183.07 179.43 A 150 150 0 0 0 {x:.2} {y:.2}")
}

fn ticks() -> Vec<View> {
    let mut nodes = Vec::new();
    for degree in 5..=90 {
        let major = degree % 15 == 0;
        let inner = if major { 134.0 } else { 142.0 };
        let (x1, y1) = polar(inner, degree as f64);
        let (x2, y2) = polar(TRACK_RADIUS, degree as f64);
        nodes.push(view! {
            line(
                x1=format!("{x1:.2}"),
                y1=format!("{y1:.2}"),
                x2=format!("{x2:.2}"),
                y2=format!("{y2:.2}"),
                stroke="#8d99ae",
                stroke-width="1.5",
            )
        });
        if major {
            let (lx, ly) = polar(124.0, degree as f64);
            nodes.push(view! {
                text(
                    x=format!("{lx:.2}"),
                    y=format!("{ly:.2}"),
                    fill="#8d99ae",
                    font-size="11",
                    "text-anchor"="middle",
                ) {
                    (degree.to_string())
                }
            });
        }
    }
    nodes
}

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
        VariableModal(
            dialog_ref=dialog_ref,
            title_id="angle-title",
            title="Release Angle",
            variable=Variable::ReleaseAngle,
            params=params,
            children=view! {
                div(class="protractor") {
                    svg(viewBox="150 15 190 205", class="protractor-svg", "aria-hidden"="true") {
                        path(d="M 183.07 179.43 A 150 150 0 0 0 320 30", fill="none", stroke="#8d99ae", stroke-width="12", stroke-linecap="round")
                        line(x1="170", y1="30", x2="170", y2="180", stroke="#8d99ae", stroke-dasharray="4 5")
                        path(d=move || arc_path(angle.get()), fill="none", stroke="#ef233c", stroke-width="4", stroke-linecap="round")
                        (ticks())
                        line(
                            x1="170",
                            y1="30",
                            x2=move || format!("{:.2}", polar(ARM_RADIUS, angle.get()).0),
                            y2=move || format!("{:.2}", polar(ARM_RADIUS, angle.get()).1),
                            stroke="#8d99ae",
                            stroke-width="4",
                            stroke-linecap="round",
                        )
                        circle(
                            cx=move || format!("{:.2}", polar(ARM_RADIUS, angle.get()).0),
                            cy=move || format!("{:.2}", polar(ARM_RADIUS, angle.get()).1),
                            r="12.5",
                            fill="#c9d3e6",
                            stroke="#edf2f4",
                            stroke-width="2",
                        )
                        circle(cx="170", cy="30", r="8", fill="#ef233c")
                        text(x="170", y="206", fill="#edf2f4", font-size="13", "text-anchor"="middle") {
                            (move || format!("{:.0}°", angle.get()))
                        }
                    }
                    input(
                        class="protractor-input",
                        r#type="range",
                        aria-label="Release Angle",
                        min="0",
                        max="90",
                        step="1",
                        disabled=move || params.get_clone().role(Variable::ReleaseAngle) == Role::Constant,
                        bind:valueAsNumber=angle,
                    )
                }
                div(class="input-row") {
                    button(
                        r#type="button",
                        disabled=move || params.get_clone().role(Variable::ReleaseAngle) == Role::Constant,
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
                        disabled=move || params.get_clone().role(Variable::ReleaseAngle) == Role::Constant,
                        bind:valueAsNumber=angle,
                        on:change=move |_| {
                            let mut protractor = Protractor::default();
                            protractor.set_release_angle(angle.get_untracked() as f32);
                            angle.set(protractor.read() as f64);
                        },
                    )
                    button(
                        r#type="button",
                        disabled=move || params.get_clone().role(Variable::ReleaseAngle) == Role::Constant,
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
            },
        )
    }
}
