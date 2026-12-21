// Video and page counter
use dioxus::prelude::*;
use crate::backend::server_functions::get_video_count;
use crate::{PER_PAGE, VIDEOS_REFRESH};

#[component]
pub fn Counter() -> Element {
    let mut total_video_count = use_signal(|| 0_i64);
    let mut total_pages = use_signal(|| 0_i64);
    let page_size = PER_PAGE(); 
        let _ = use_resource( move || {
        async move {
           match get_video_count("".to_string(), "".to_string()).await { // get all
            Ok(count) => {
                total_video_count.set(count);
                if page_size > 0 { total_pages.set(count / PER_PAGE());}
                let _ = VIDEOS_REFRESH();           
            }
            Err(e) => {
                println!("Error: {}", {e});
            }
        }
    }
    });

    rsx! {
        div { class: "flex flex-cols-1 border rounded-lg p-2",
            aria_label: "Display database counts",
            if total_video_count() > 0 {
                "Database currently contains {total_video_count} videos as {total_pages}
                 pages of {page_size}."
            } else { "Database is currently empty!."}
        }
    }
}