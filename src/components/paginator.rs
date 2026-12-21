// Paginator component. Used in galley to navigate through pages of video items. Includes 
// buttons to jump to first or last page.

use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdArrowBigLeft, LdArrowBigRight,
    LdArrowLeftToLine, LdArrowRightToLine};
use dioxus_free_icons::Icon;
use crate::backend::server_functions::get_video_count;
use crate::{VIDEO_COUNT, SEARCH_STRING, PAGE, PER_PAGE, PAGE_COUNT, PAGINATOR_STRING,
     SELECTED_CATEGORY_FILTER};

#[component]
pub fn Paginator() -> Element {
    let page_size = PER_PAGE();
    let _ = use_resource(move || {
        async move {
            match get_video_count(SEARCH_STRING(), SELECTED_CATEGORY_FILTER()).await {
                Ok(count) => {
                    *VIDEO_COUNT.write() = count;
                    if (*VIDEO_COUNT)() > 0 {*PAGE_COUNT.write() = 1 + (VIDEO_COUNT() / PER_PAGE())};
                    *PAGINATOR_STRING.write() = format!("Page {} of {}", PAGE(), PAGE_COUNT());
                }
                Err(e) => {
                    println!("Error: {}", {e});
                }
            }
        }
    });
    let mut page_string = use_signal(|| String::new());
    page_string.set(format!("Page {} of {} pages", PAGE(), PAGE_COUNT()));

    let mut last_page = use_signal(|| 0);
    if page_size > 0 {
        last_page.set(VIDEO_COUNT() / page_size);
    };

    rsx! { 
        div {class: "w-80% h-30px flex flex-cols-3 border rounded-md bg-green-400 mx-4 p-1",
            aria_label: "Move to first page",
            button {
                onclick: move |_| { if PAGE() > 1 { *PAGE.write() = 1 }},
                Icon {
                    width: 20,
                    height: 20,
                    fill: "white",
                    icon: LdArrowLeftToLine,
                }
            }
            button { aria_label: "Move to previous page",
                onclick: move |_| { if PAGE() > 1 { *PAGE.write() -= 1 }},
                Icon {
                    width: 30,
                    height: 30,
                    fill: "white",
                    icon: LdArrowBigLeft,
                }
            }
            div { {PAGINATOR_STRING()} }
            button { aria_label: "Move to next page",
                onclick: move |_| { if PAGE() < PAGE_COUNT() { *PAGE.write() += 1 }},
                Icon {
                    width: 30,
                    height: 30,
                    fill: "white",
                    icon: LdArrowBigRight,
                }
            }
            button { aria_label: "Move to last page",
                onclick: move |_| { *PAGE.write() = 1 + last_page() },
                Icon {
                    width: 20,
                    height: 20,
                    fill: "white",
                    icon: LdArrowRightToLine,
                }
            }

        }
    }
}
