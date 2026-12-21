// Card for a single video item. Includes thumbnail, title, and menu items.

use dioxus::prelude::*;
use eq_ui::atoms::*;
use eq_ui::molecules::{EqImageCard, CaptionMode, EqModal, ModalSize};
use dioxus_free_icons::icons::ld_icons::{LdMenu, LdX, LdSquare};
use dioxus_free_icons::Icon;
use crate::Route;
use crate::SELECTED_VIDEO_ID;
use crate::backend::server_functions::{mark_video_for_deletion, get_video_by_id};
use crate::components::categorize::Categorize;

#[component]
pub fn GalleryCard(youtube_id: String, thumbnail_url: String, title: String) -> Element {
    let id1 = youtube_id.clone();
    let id2 = youtube_id.clone();
    let navigator = use_navigator();
    let mut show_modal = use_signal(|| false);
    let mut marked_sig = use_signal(|| false);

    // Get current marked state of this video_id
    let _ = use_resource(move || {
        let id = youtube_id.clone();
        async move {
            match get_video_by_id(id).await {
                Ok(data) => {
                //    tracing::info!("data_marked: {:?}", data.marked);
                    marked_sig.set(data.marked);
                }
                Err(_e) => {}
            }
        }
    });

    rsx! {
        div { class: "ring-2 ring-transparent hover:ring-blue-500 rounded-lg",
            aria_label: "Card displayin a single video item",
            onmouseover: move |_| {
                *SELECTED_VIDEO_ID.write() = id1.clone()},
            div { class: "flex flex-cols-2 gap-4",
                div { class: "space-x-1"}
                    div { "Menu:"}
                    button {
                        onclick: move |_| show_modal.set(true),
                        Icon {
                           width: 20,
                           height: 20,
                           fill: "white",
                           icon: LdMenu,
                        }                          
                    }
                div { class: "space-x-1"}
                    div { "Mark:"} 
                    Marker { marked_sig }   
            }
            div { class: "space-y-2",
                onclick: move |_| {
                    let video_id = id2.clone();
                    *SELECTED_VIDEO_ID.write() = video_id.clone();
                    navigator.push(Route::Player{video_id});
                },
                EqImageCard { 
                    src: thumbnail_url,
                    alt: &title,
                    mode: CaptionMode::Below,
                    size: AtomImageSize::Md,
                    aspect_ratio: AspectRatio::Ratio16_9,
                    object_fit: ObjectFit::Cover,
                    rounded: true,
                    title: title,
                }
            }    
        }
        EqModal {
            open: show_modal(),
            on_close: move |_| show_modal.set(false),
            size: ModalSize::Xl,
            title: "Video Item Menu",
            body: 
                rsx! { VideoMenuItems {}
            } 
        }
    }
}

#[component]
pub fn Marker(mut marked_sig: Signal<bool>) -> Element {
    rsx! {
        button {
            onclick: move |_| {
                marked_sig.set(!marked_sig()); //Toggle
                //tracing::info!("marked_sig: {:?}", marked_sig());
                async move { 
                    match mark_video_for_deletion(SELECTED_VIDEO_ID().to_string(), marked_sig()).await {
                        Ok(_) => {}
                        Err(_e) => {}
                    };
                }
            },

            if marked_sig() == false {
                Icon {
                    width: 20,
                    height: 20,
                    fill: "white",
                    icon: LdSquare, 
                }
            } else {
                Icon {
                    width: 20,
                    height: 20,
                    fill: "red",
                    icon: LdX, 
                }
            }         
        }
    }
}

#[component]
pub fn VideoMenuItems() -> Element {
    rsx! {
       Categorize {}
    }
}

