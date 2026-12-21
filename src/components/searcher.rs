// Searcher component. FOr input of search terms used for searching in video titles.

use dioxus::prelude::*;
use eq_ui::prelude::*;
use crate::SEARCH_STRING;
use dioxus_free_icons::icons::ld_icons::{LdX};
use dioxus_free_icons::Icon;
use crate::{PAGE, PAGE_COUNT};

#[component]
pub fn Searcher() -> Element {
    let mut input_value = use_signal(|| String::new());
    rsx! {
        div {class: "w-full h-30px flex flex-cols-2",
            aria_label: "Title search string (incremental)",
            EqInput {
                kind: InputKind::Text,
                placeholder: "Search",
                name: "search",
                value: input_value,
                // Incremental case-insensitive wildcard search in conjunction with Sqlite LIKE... 
                oninput: move |e: Event<FormData> | { 
                    input_value.set(e.value());
                    *PAGE.write() = 1; // Always search forward from page 1
                    *SEARCH_STRING.write() = input_value.to_string();
                    tracing::info!("raw search string: {}", SEARCH_STRING());
                    tracing::info!("page count: {}", PAGE_COUNT());
                },
            }
            button { aria_label: "X button to clear search terms",
                onclick: move |_| {
                    input_value.set("".to_string());
                    *SEARCH_STRING.write() = "".to_string();
                },
                Icon {
                    width: 30,
                    height: 30,
                    fill: "white",
                    icon: LdX,
                }
            }
        }
    }
}