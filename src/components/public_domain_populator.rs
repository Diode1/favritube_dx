// Public domain populator. Inserts selected YouTube public domain videos into database for
// initial testing and or evaluation. This is an attempt to avoid any copyright issues 
// associated with application deployment or in documentation screenshots.
use dioxus::prelude::*;
use eq_ui::prelude::*;
use crate::backend::server_functions::import_with_category;
use crate::{PUBLIC_DOMAIN_URLS, VIDEOS_REFRESH, PAGE};

#[component]
pub fn PublicDomainPopulator() -> Element {
    let mut populate_action = use_action( import_with_category );

    rsx! {
        EqButton {
            on_click:  move |_| { 
                let s = PUBLIC_DOMAIN_URLS.join("\n");
                let categoryname = "Public-domain".to_string();
                populate_action.call(s, categoryname);
                *VIDEOS_REFRESH.write() = "Refresh Videos".to_string();
                *PAGE.write() = 1;    
            },
            "Add Public Domain Examples"
        }
        if let Some(result) = populate_action.value() {
            match result {
                Ok(_) => rsx! { p { class: "text-green-400", "Population completed" } },
                Err(error) => rsx! { p { class: "text-red-400", "Population failed: {error}." } },
            }
        }

    }
}