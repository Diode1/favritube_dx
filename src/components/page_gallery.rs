// Gallery page. Displays imported video items in a grid as thumbnails with titles.
// Click thumbnail to play a video. Items can be marked for subsequent batch deletion and there
// is a menu on each to facilitate assigning categories.
use dioxus::prelude::*;
use crate::backend::server_functions::{get_gallery_videos};
use crate::components::gallery_card::GalleryCard;
use crate::components::gallery_skeleton::GallerySkeleton;

use crate::{SEARCH_STRING, PAGE, PER_PAGE, VIDEOS, VIDEOS_REFRESH, SELECTED_CATEGORY_FILTER};

#[component]
pub fn PageGallery() -> Element {
    // Fetch paginated data from database & save to a global signal.
    let videos= use_resource(move || {
            let ss = SEARCH_STRING(); //search_string.clone();
            let pg = PAGE();  //page;
            let qt = PER_PAGE();
        async move {
            let cat: String = SELECTED_CATEGORY_FILTER();
 
            let _ = VIDEOS_REFRESH();           
            get_gallery_videos(ss, cat, pg, qt).await
        }
    });

    rsx! {
        match &*videos.read_unchecked() {
            Some(Ok(items)) => {
                *VIDEOS.write() = items.clone();
                rsx! {
                    ul {
                        div { class: "max-w-90% grid grid-cols-4 gap-2 mx-4",
                            for video in items {
                                div { 
                                    GalleryCard {
                                        youtube_id: video.youtube_id.clone(),
                                        title: video.title.clone(),
                                        thumbnail_url: video.thumbnail_url.clone(),
                                    }
                                }
                            }
                        }
                    }
                }
            },
            Some(Err(e)) => rsx! {
                p { "Failed to get video data: {e}"}
            },
            None => rsx! {
                GallerySkeleton {}
            }
        }    
    }
}

