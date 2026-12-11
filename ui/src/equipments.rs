use sycamore::prelude::*;

#[component]
pub fn RetortStand() -> View {
    view! {
        g(transform="translate(100 20) scale(0.4) translate(-210 -70)") {
            rect(
                x="36",
                y="452",
                width="190",
                height="14",
                rx="5",
                fill="#2b2d42",
                stroke="#8d99ae",
            )
            line(
                x1="60",
                y1="452",
                x2="60",
                y2="64",
                stroke="#8d99ae",
                stroke-width="9",
                stroke-linecap="round",
            )
            line(
                x1="60",
                y1="70",
                x2="210",
                y2="70",
                stroke="#8d99ae",
                stroke-width="7",
                stroke-linecap="round",
            )
            rect(x="198", y="62", width="24", height="16", rx="4", fill="#2b2d42", stroke="#edf2f4")
        }
    }
}

#[component]
pub fn Threshold() -> View {
    view! {
        line(class="threshold", x1="100", y1="20", x2="100", y2="150")
    }
}

#[derive(Props)]
pub struct Locations {
    pub bob_x: Signal<String>,
    pub bob_y: Signal<String>,
}

#[component]
pub fn Thread(location: Locations) -> View {
    view! {
        line(
            class="rod",
            x1="100",
            y1="20",
            x2=location.bob_x.get_clone(),
            y2=location.bob_y.get_clone(),
        )
    }
}

#[component]
pub fn Bob(location: Locations) -> View {
    view! {
        circle(class="bob", cx=location.bob_x.get_clone(), cy=location.bob_y.get_clone(), r="16")
    }
}
