//Category switcher. Used on navbar to facilitate a caterory on which to filter available videos.
use dioxus::prelude::*;
use crate::backend::server_functions::category_list;
use crate::{CATEGORIES, CATEGORY_LIST_REFRESH, SELECTED_CATEGORY_FILTER, PAGE};

#[component]
pub fn CategorySwitcher() -> Element {
    let _ = use_resource( move || async move {
        let _ = CATEGORY_LIST_REFRESH();
        match category_list().await {
            Ok(data) => {
                *CATEGORIES.write() = data;
            }
            Err(e) => { tracing::info!("Category Switcher failed to get data: {e}");}
        };
    });

    let list = CATEGORIES();

    rsx! {
        div { class: "h-10px flex flex-cols-2 justify-between",
            aria_label: "Select a category to be applied as a filter",
            select {
                oninput: move |evt| { 
                    *SELECTED_CATEGORY_FILTER.write() = evt.value(); 
                    // Must reset page on category change
                    *PAGE.write() = 1;
                },
                option { value: "", "Any" }
                for category in list.iter() {
                    option {
                        id: "categories",
                        size: "1",
                        key: "{category.id}", 
                        value:  "{category.categoryname}",
                        "{category.categoryname}"
                    }
                }
            }
        }
    }
}