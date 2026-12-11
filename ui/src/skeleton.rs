use crate::components::header::Header;
use crate::experiment::variables::VariablesView;
use crate::experiment::{Experiment, show_dialog};
use crate::experiment::{Params, Readings};
use crate::views::results::ResultsView;
use sycamore::prelude::*;

use labstage::{Card, CardData, DropEvent, DropZone, Stage};

#[derive(Clone, Copy)]
enum Phase {
    Setup,
    Experiment,
}

impl Phase {
    pub fn next(self) -> Self {
        match self {
            Phase::Setup => Phase::Experiment,
            Phase::Experiment => Phase::Experiment,
        }
    }
}

#[component(inline_props)]
pub fn SetupPage(phase: Signal<Phase>) -> View {
    use crate::equipments::{Bob, RetortStand, Thread, Threshold};

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Equipment {
        RetortStand,
        Thread,
        Bob,
    }

    impl Equipment {
        const ALL: [Equipment; 3] = [Equipment::RetortStand, Equipment::Thread, Equipment::Bob];

        pub fn zone_id(self) -> &'static str {
            match self {
                Equipment::RetortStand => "RetortStand",
                Equipment::Thread => "Thread",
                Equipment::Bob => "Bob",
            }
        }

        pub fn label(self) -> &'static str {
            match self {
                Equipment::RetortStand => "Retort stand",
                Equipment::Thread => "Thread",
                Equipment::Bob => "Bob",
            }
        }

        pub fn image(self) -> String {
            let svg = match self {
                Equipment::RetortStand => {
                    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-2 -2 80 165'><rect x='0' y='155.2' width='76' height='5.6' rx='2' fill='#2b2d42' stroke='#8d99ae'/><line x1='9.6' y1='0' x2='9.6' y2='155.2' stroke='#8d99ae' stroke-width='3.6' stroke-linecap='round'/><line x1='9.6' y1='2.4' x2='69.6' y2='2.4' stroke='#8d99ae' stroke-width='2.8' stroke-linecap='round'/><rect x='64.8' y='-0.8' width='9.6' height='6.4' rx='1.6' fill='#2b2d42' stroke='#edf2f4'/></svg>"
                }
                Equipment::Thread => {
                    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 10 80'><line x1='5' y1='0' x2='5' y2='80' stroke='#8d99ae' stroke-width='10'/></svg>"
                }
                Equipment::Bob => {
                    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='22 24 56 56'><circle cx='50' cy='52' r='24' fill='#d95f2b'/><circle cx='42' cy='43' r='7' fill='#ffffff' opacity='0.35'/></svg>"
                }
            };
            format!(
                "data:image/svg+xml,{}",
                svg.replace('#', "%23")
                    .replace('<', "%3C")
                    .replace('>', "%3E")
                    .replace(' ', "%20")
            )
        }
    }
    #[derive(Clone, PartialEq)]
    struct EquipmentLocation {
        equipment: Equipment,
    }

    fn part_class(placed: Signal<Vec<Equipment>>, equipment: Equipment) -> &'static str {
        if placed.with(|placed| placed.contains(&equipment)) {
            "part is-placed"
        } else {
            "part"
        }
    }

    let placed = create_signal(Vec::<Equipment>::new());
    let zones = create_signal(
        Equipment::ALL
            .iter()
            .map(|&eq| DropZone {
                id: eq.zone_id().into(),
                label: eq.label().into(),
                location: EquipmentLocation { equipment: eq },
            })
            .collect::<Vec<_>>(),
    );
    let cards = create_signal(
        Equipment::ALL
            .iter()
            .map(|&eq| Card {
                id: eq.zone_id().into(),
                data: CardData {
                    name: eq.label().into(),
                    image: eq.image(),
                    description: "".into(),
                },
                user_data: eq,
                disabled: false,
            })
            .collect::<Vec<_>>(),
    );
    let backdrop = view! {
        svg(class="pendulum", viewBox="0 0 200 190", "role"="img", aria-label="Pendulum") {
            g(class=move || part_class(placed, Equipment::RetortStand)) {
                RetortStand {}
            }
            Threshold {}
            g(class=move || part_class(placed, Equipment::Thread)) {
                Thread(bob_x=create_signal("100".into()), bob_y=create_signal("100".into()))
            }
            g(class=move || part_class(placed, Equipment::Bob)) {
                Bob(bob_x=create_signal("100".into()), bob_y=create_signal("100".into()))
            }
        }
    };
    let on_drop = Box::new(move |ev: DropEvent<Equipment, EquipmentLocation>| {
        if ev.card != ev.location.equipment {
            return false;
        }
        placed.update(|placed| placed.push(ev.card));
        cards.update(|cards| cards.retain(|card| card.id != ev.card_id));
        if cards.with(Vec::is_empty) {
            phase.set(phase.get_untracked().next());
        }
        true
    });
    view! {
        div(class="shell") {
            Header {}
            main(class="main") {
                Stage(cards=*cards, zones=*zones, backdrop=backdrop, on_drop=on_drop)
            }
        }
    }
}

#[component]
pub fn ExperimentPage() -> View {
    let running = create_signal(false);
    let stop_requested = create_signal(false);
    let readings = create_signal(Vec::<Readings>::new());
    let params = create_signal(Params::default());
    let dialog_ref = create_node_ref();
    let results_dialog = create_node_ref();
    let analysis = create_signal(false);

    view! {
        div(class="shell") {
            Header {}
            Experiment(
                running=running,
                stop_requested=stop_requested,
                readings=readings,
                params=params,
            )
            footer(class="bottom") {
                div(class="actions") {
                    button(
                        on:click={
                            let dialog_ref = dialog_ref.clone();
                            let stop_requested = stop_requested.clone();
                            let running = running.clone();
                            move |_| {
                                stop_requested.set(false);
                                running.set(false);
                                show_dialog(dialog_ref);
                            }
                        },
                    ) { "⚙ Setup" }
                    button(
                        disabled=move || readings.with(Vec::is_empty),
                        on:click={
                            let results_dialog = results_dialog.clone();
                            move |_| show_dialog(results_dialog)
                        },
                    ) { "Results" }
                    button { "Reset" }
                }
                div(class="primary") {
                    button(
                        on:click={
                            let running = running.clone();
                            let stop_requested = stop_requested.clone();
                            move |_| {
                                if running.get_untracked() {
                                    stop_requested.set(true);
                                } else {
                                    running.set(true);
                                }
                            }
                        },
                    ) { (if running.get() { "Stop" } else { "Start" }) }
                }
            }
        }
        VariablesView(dialog_ref=dialog_ref, params=params)
        ResultsView(
            dialog_ref=results_dialog,
            readings=readings,
            on_analysis=move || analysis.set(true),
        )
    }
}

#[component]
pub fn Skeleton() -> View {
    let phase = create_signal(Phase::Setup);
    view! {
        style { (include_str!("styles.css")) }
        (match phase.get() {
            Phase::Setup => view! { SetupPage(phase=phase) },
            Phase::Experiment => ExperimentPage(),
        })
    }
}
