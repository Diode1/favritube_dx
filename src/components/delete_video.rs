// Delete a selected video
use dioxus::prelude::*;
use eq_ui::prelude::*;
use eq_ui::molecules::*;
use crate::VideoModel; 

#[component]
pub fn DeleteVideo(video: VideoModel) -> Element {
    let mut show_modal = use_signal(|| false);
    let mut confirm = use_signal(|| false);

    rsx! {
        EqButton {
            on_click: move |_| show_modal.set(true),
            "Activate"
        }
        EqModal {
            open: show_modal(),
            on_close: move |_| show_modal.set(false),
            size: ModalSize::Md,
            title: "Confirm Action",
            body: rsx! {
                div { "Are You Sure?" }
                div { class: "flex flex-cols-2 gap-2",
                    EqButton { on_click: move |_| {
                        confirm.set(true); 
                        show_modal.set(false);
                    },                    
                        "Yes" 
                    }
                    EqButton { on_click: move |_| {
                        confirm.set(false);
                        show_modal.set(false);
                    },
                        "No"
                    }
                }
            }
        }
    }
}


