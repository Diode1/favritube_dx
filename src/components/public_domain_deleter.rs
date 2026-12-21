// Public domain item batch delete button. To optionally remove items provided for 
// initial testing if so desired.
use dioxus::prelude::*;
use eq_ui::prelude::*;
use crate::backend::server_functions::delete_videos_by_urls;
use crate::{PUBLIC_DOMAIN_URLS, VIDEOS_REFRESH, PAGE, SELECTED_CATEGORY_FILTER};

#[component]
pub fn PublicDomainDeleter() -> Element {
    let mut delete_action = use_action( delete_videos_by_urls);

    rsx! {
        EqButton {
            on_click: move |_| {
                let s = PUBLIC_DOMAIN_URLS.join("\n");
                delete_action.call(s);
                *VIDEOS_REFRESH.write() = "Refresh Videos".to_string();
                *PAGE.write() = 1;
                *SELECTED_CATEGORY_FILTER.write() = "Any".to_string();
            },
            "Remove Public Domain Videos"
        }
        if let Some(result) = delete_action.value() {
            match result {
                Ok(_) => rsx! { p { class: "text-green-400", "PD deletes completed" } },
                Err(error) => rsx! { p { class: "text-red-400", "PD deletes failed: {error}." } },
            }
        }
    }   
}