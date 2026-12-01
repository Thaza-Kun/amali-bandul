use engine::experiment::{MeasureTool, Params, Role, Rule, Variable, MAX_LENGTH_M, MIN_LENGTH_M};
use sycamore::prelude::*;

const RULER_WIDTH: f64 = 320.0;

fn decimal(value: f64) -> String {
    format!("{value:.2}")
}

fn snap_length(rule: &Rule, value: f64) -> f64 {
    // Rule snaps in f32; round the result in f64 so the number input shows 0.45, not f32 noise.
    let divisions = (1.0 / rule.precision() as f64).round();
    (rule.snap(value as f32) as f64 * divisions).round() / divisions
}

fn ruler_ticks(step: f64) -> (String, usize) {
    let divisions = ((MAX_LENGTH_M - MIN_LENGTH_M) / step as f32).round() as usize;
    let mut path = String::new();
    for index in 0..=divisions {
        let x = index as f64 * RULER_WIDTH / divisions as f64;
        let y = if index % 10 == 0 {
            10.0
        } else if index % 5 == 0 {
            16.0
        } else {
            21.0
        };
        path.push_str(&format!("M {x:.2} {y:.2} L {x:.2} 38 "));
    }
    (path, divisions)
}

fn ruler_label(tick: usize, divisions: usize, step: f64) -> View {
    let x = tick as f64 * RULER_WIDTH / divisions as f64;
    let value = MIN_LENGTH_M as f64 + tick as f64 * step;

    view! {
        text(class="ruler-label", x=x.to_string(), y="9", "text-anchor"="middle") {
            (format!("{value:.2}"))
        }
    }
}

fn marker_x(length: f64) -> f64 {
    let fraction = (length - MIN_LENGTH_M as f64) / (MAX_LENGTH_M - MIN_LENGTH_M) as f64;
    (fraction * RULER_WIDTH).clamp(0.0, RULER_WIDTH)
}

fn ruler_view(length: Signal<f64>, min: f64, max: f64, step: f64) -> View {
    let (ticks, divisions) = ruler_ticks(step);
    let major_ticks: Vec<usize> = (0..=divisions).step_by(10).collect();

    view! {
        div(class="variable-tool") {
            svg(viewBox="0 0 320 80", class="ruler-svg", "aria-hidden"="true") {
                rect(class="ruler-track", x="0", y="38", width="320", height="14", rx="4")
                path(class="ruler-ticks", d=ticks)
                Indexed(
                    list=major_ticks,
                    view=move |tick| ruler_label(tick, divisions, step),
                )
                line(
                    class="ruler-marker",
                    x1=move || marker_x(length.get()).to_string(),
                    y1="4",
                    x2=move || marker_x(length.get()).to_string(),
                    y2="56",
                )
                polygon(
                    class="ruler-arrow",
                    points=move || {
                        let x = marker_x(length.get());
                        format!("{x:.2},4 {:.2},12 {:.2},12", x - 7.0, x + 7.0)
                    },
                )
                text(
                    class="ruler-value",
                    x=move || marker_x(length.get()).clamp(20.0, 300.0).to_string(),
                    y="74",
                    "text-anchor"="middle",
                ) {
                    (move || format!("{:.3} m", length.get()))
                }
            }
            input(
                class="ruler-input",
                r#type="range",
                aria-label="Length",
                min=decimal(min),
                max=decimal(max),
                step=decimal(step),
                bind:valueAsNumber=length,
            )
        }
    }
}

#[component(inline_props)]
pub fn Length(dialog_ref: NodeRef, params: Signal<Params>) -> View {
    let rule = Rule::default();
    let min = rule.min_value() as f64;
    let max = rule.max_value() as f64;
    let step = rule.precision() as f64;
    let length = create_signal(params.get_clone().length_m as f64);

    create_effect(move || {
        let snapped = snap_length(&rule, length.get());
        if length.get_untracked() != snapped {
            length.set(snapped);
        }
        let mut value = params.get_clone_untracked();
        if value.length_m != snapped as f32 {
            value.length_m = snapped as f32;
            params.set(value);
        }
    });

    view! {
        dialog(ref=dialog_ref, class="variable-dialog", aria-labelledby="variable-length-title") {
            h2(id="variable-length-title") { "Length" }
            form(method="dialog", class="picker") {
                (ruler_view(length, min, max, step))
                div(class="stepper") {
                    button(
                        r#type="button",
                        id="variable-down",
                        aria-label="Decrease",
                        class="btn small",
                        on:click=move |_| length.set(snap_length(&rule, length.get_untracked() - step)),
                    ) { "−" }
                    div(class="value-input") {
                        input(
                            id="variable-value",
                            r#type="number",
                            aria-label="Length (m)",
                            min=decimal(min),
                            max=decimal(max),
                            // Avoid native stepMismatch while the effect snaps to ruler precision.
                            step="any",
                            bind:valueAsNumber=length,
                            on:change=move |_| length.set(snap_length(&rule, length.get_untracked())),
                        )
                        span(class="unit") { "m" }
                    }
                    button(
                        r#type="button",
                        id="variable-up",
                        aria-label="Increase",
                        class="btn small",
                        on:click=move |_| length.set(snap_length(&rule, length.get_untracked() + step)),
                    ) { "+" }
                }
                div(class="role-section") {
                    p(class="role-heading") { "Constant / Manipulated" }
                    div(class="role-row") {
                        span { "Length" }
                        button(
                            r#type="button",
                            id="variable-role",
                            "aria-pressed"=move || {
                                if params.get_clone().role(Variable::Length) == Role::Manipulated {
                                    "true"
                                } else {
                                    "false"
                                }
                            },
                            class="role-toggle",
                            on:click=move |_| {
                                let mut value = params.get_clone();
                                let role = match value.role(Variable::Length) {
                                    Role::Constant => Role::Manipulated,
                                    Role::Manipulated => Role::Constant,
                                };
                                value.set_role(Variable::Length, role);
                                params.set(value);
                            },
                        ) {
                            span {
                                (move || match params.get_clone().role(Variable::Length) {
                                    Role::Constant => "Constant",
                                    Role::Manipulated => "Manipulated",
                                })
                            }
                            span(class="switch", aria-hidden="true")
                        }
                    }
                }
                div(class="btn-row") {
                    button(
                        class="btn primary",
                        on:click=move |_| length.set(snap_length(&rule, length.get_untracked())),
                    ) { "Save" }
                }
            }
        }
    }
}
