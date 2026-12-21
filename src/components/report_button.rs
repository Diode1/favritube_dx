// Button to launch report. Use in any convenient part of application.
use dioxus::prelude::*;
use eq_ui::prelude::*;
use crate::Route;

#[component]
pub fn ReportButton() -> Element {
    let navigator = use_navigator();

    rsx! {
        EqButton {
            variant: ButtonVariant::Primary,
            size: ButtonSize::Md,
            on_click: move |_| { navigator.push(Route::Report{}); },
            "Report"
        }
    }
}