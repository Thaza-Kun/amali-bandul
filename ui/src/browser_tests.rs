//! Browser end-to-end coverage for the real app (`wasm-bindgen-test`).

use crate::skeleton::Skeleton;
use js_sys::Promise;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{
    Document, Element, Event, EventTarget, HtmlDialogElement, HtmlElement, HtmlSelectElement,
    window,
};

wasm_bindgen_test_configure!(run_in_browser);

fn document() -> Document {
    window().expect("window").document().expect("document")
}

fn element(selector: &str) -> Element {
    document()
        .query_selector(selector)
        .expect("query selector")
        .unwrap_or_else(|| panic!("missing element: {selector}"))
}

fn html(selector: &str) -> HtmlElement {
    element(selector)
        .dyn_into()
        .unwrap_or_else(|_| panic!("{selector} is not an HtmlElement"))
}

fn exists(selector: &str) -> bool {
    document()
        .query_selector(selector)
        .expect("query selector")
        .is_some()
}

fn click(selector: &str) {
    html(selector).click();
}

fn select(selector: &str, value: &str) {
    let select: HtmlSelectElement = element(selector).dyn_into().expect("select");
    select.set_value(value);
    let event = Event::new("change").expect("change event");
    select
        .unchecked_ref::<EventTarget>()
        .dispatch_event(&event)
        .expect("dispatch change");
}

fn swing_count() -> u32 {
    // `text_content` works even when the test harness hides the page (`display: none`).
    element(".main .values .value:nth-child(2) strong")
        .unchecked_ref::<web_sys::Node>()
        .text_content()
        .unwrap_or_default()
        .trim()
        .parse()
        .unwrap_or(0)
}

fn dialog_open(selector: &str) -> bool {
    document()
        .query_selector(selector)
        .expect("query selector")
        .and_then(|node| node.dyn_into::<HtmlDialogElement>().ok())
        .is_some_and(|dialog| dialog.open())
}

fn result_rows() -> usize {
    document()
        .query_selector_all(".results-dialog tbody tr")
        .expect("query rows")
        .length() as usize
}

async fn sleep(ms: i32) {
    let promise = Promise::new(&mut |resolve, _reject| {
        window()
            .expect("window")
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .expect("set timeout");
    });
    JsFuture::from(promise).await.expect("timer");
}

async fn wait_until(what: &str, mut condition: impl FnMut() -> bool) {
    for _ in 0..100 {
        if condition() {
            return;
        }
        sleep(100).await;
    }
    panic!("browser state was not reached within 10 s: {what}");
}

/// Start, wait for one complete oscillation, stop, and confirm the reading.
async fn run_trial() {
    click(".primary button");
    wait_until("first complete oscillation", || swing_count() >= 1).await;

    click(".primary button");
    wait_until("stop dialog open", || dialog_open(".stop-dialog")).await;
    assert!(
        !exists(".stop-dialog .warning"),
        "trial produced no complete oscillation"
    );

    click(".stop-dialog .actions button:last-child");
    wait_until("stop dialog closed", || !dialog_open(".stop-dialog")).await;
}

fn open_results() {
    click(".bottom .actions button:nth-child(2)");
}

#[wasm_bindgen_test]
async fn run_trial_after_analysis_and_back() {
    let win = window().expect("window");
    let had_error = Rc::new(Cell::new(false));
    let error_flag = Rc::clone(&had_error);
    let on_error =
        Closure::<dyn FnMut(web_sys::Event)>::wrap(Box::new(move |_| error_flag.set(true)));
    let listener = win.unchecked_ref::<EventTarget>();
    listener
        .add_event_listener_with_callback("error", on_error.as_ref().unchecked_ref())
        .expect("error listener");

    sycamore::render(Skeleton);
    wait_until("lab mounted", || exists(".main")).await;

    run_trial().await;
    open_results();
    wait_until("results dialog open", || dialog_open(".results-dialog")).await;
    assert_eq!(result_rows(), 1);

    click(".results-dialog > button");
    wait_until("analysis page mounted", || exists(".analysis-page")).await;
    select(".analysis-controls select:nth-of-type(1)", "length");
    select(".analysis-controls select:nth-of-type(2)", "time");
    click(".analysis-controls button");

    click(".analysis-header button");
    wait_until("back to the lab", || {
        !exists(".analysis-page") && exists(".main")
    })
    .await;

    // Regression: the first Experiment's animation loop leaked across the unmount and
    // panicked on a disposed signal the next time Start was pressed.
    run_trial().await;
    open_results();
    wait_until("results dialog open", || dialog_open(".results-dialog")).await;
    assert_eq!(result_rows(), 2);

    listener
        .remove_event_listener_with_callback("error", on_error.as_ref().unchecked_ref())
        .expect("remove error listener");
    drop(on_error);
    assert!(!had_error.get(), "uncaught browser error during the flow");
}
