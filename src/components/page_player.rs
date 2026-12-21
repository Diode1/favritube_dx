// Page Player. Facilitates playing a YouTube video in local embedded mode.

use dioxus::prelude::*;
use eq_ui::prelude::*;

use crate::INITIAL_BROWSER_WIDTH;

#[component]
pub fn PagePlayer(video_id: String) -> Element {
    let yt_embed = format!("{}/{}?{}", "https://www.youtube.com/embed", video_id.clone(), "autoplay=1");
    rsx! {
        div { 
            iframe {  
                src: yt_embed,
                width: INITIAL_BROWSER_WIDTH(),
                height: (INITIAL_BROWSER_WIDTH() / 16) * 9,
                frame_border: "0",
                allowfullscreen: true,
            }
        }
        div { class: "mt-4 mr-4 flex justify-end",
            EqButton {
                on_click: move |_| navigator().go_back(),
                "Close"
            }
        }
    }
}