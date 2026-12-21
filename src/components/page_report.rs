// Report page. Paginated grid display of database content.
// Also allows item deletion. Export facility not yet implemented.

use dioxus::prelude::*;
use eq_ui::prelude::*;
use eq_ui::molecules::{EqModal, ModalSize};
use eq_ui::organisms::*;
use crate::VideoModel;
use crate::{VIDEOS, VIDEOS_REFRESH};
use crate::backend::server_functions::{get_all_videos, mark_and_delete_video_batch};

#[component]
pub fn PageReport() -> Element {

    let columns = vec![
    EqColumnDef::new("youtube_id", "YouTube ID", |e: &VideoModel| e.youtube_id.clone())
        .filterable(true),
    EqColumnDef::new("title", "Title", |e: &VideoModel| e.title.clone())
        .filterable(true),
    EqColumnDef::new("video_url", "URL", |e: &VideoModel| e.video_url.clone())
        .filterable(true),
    EqColumnDef::new("categoryname", "Category", |e: &VideoModel| e.categoryname.clone())
        .filterable(true)     
    ];

    let mut show_confirm_modal = use_signal(|| false);
    let mut ids_for_deletion = use_signal(|| Vec::new());
    //let mut ids_for_export = use_signal(|| Vec::<u8>::new());
    //let mut selected_export_format: ExportFormat = ExportFormat::Txt;

    let _ = use_resource(move || {
        async move {
            let _ = VIDEOS_REFRESH();           
            match get_all_videos().await {
            Ok(data) => {
                *VIDEOS.write() = data;
            }
            Err(e) => {
                println!("Error: {}", {e});
            }
        };
    }

    });

   let mut videos = VIDEOS();
    for video in &mut videos {
        if video.categoryname == "" {
            video.categoryname = "Uncategorized".to_string();
        }
    }

    rsx! {
        EqText{ class: "mt-1 mx-4 mb-2", variant: TextVariant::H2, "Report"}
        EqGrid { class: "mx-4",
            data: videos,
            columns: columns,
            navigation: GridNavigation::Paginate,  // or Standard, Virtualize
            page_size: 4,
            row_selection: RowSelection::Multi,
            density: GridDensity::Normal,
            quick_filter: true,
            striped: true,
            //export: true, TODO: Complete implementation of exports
            /*on_export: { move | (export_format, row_ids) | {
                selected_export_format = export_format;
                ids_for_export.set(row_ids);
                }
            },*/
        //    on_selection_change: move |_videos| { /* handle selection */ },
            on_delete: { move |row_ids: Vec::<usize>| {
                ids_for_deletion.set(row_ids.clone());
                if ids_for_deletion.len() > 0 {
                    show_confirm_modal.set(true);
                }
            }

            }//show_confirm_modal.set(true); },
        }
        DeleteConfirmModal { show_confirm_modal, ids_for_deletion}
        div { class: "mt-4 mr-4 flex justify-end",
            EqButton {
                on_click: move |_| navigator().go_back(),
                "Close"
            }
        }
    }
}

#[component]
pub fn DeleteConfirmModal(show_confirm_modal: Signal<bool>, ids_for_deletion: Signal<Vec::<usize>>) -> Element {
    let mut youtube_ids = Vec::<String>::new();
    let mut action = use_action( mark_and_delete_video_batch );

    // Get the youtube_ids
    let vids = VIDEOS();
    for id in ids_for_deletion.iter() {
        let vid = &vids[*id];
        let youtube_id = &vid.youtube_id;
        youtube_ids.push(youtube_id.to_string());
    }

    let csv: String = youtube_ids.join(", ");
    rsx! {
        EqModal {
            open: show_confirm_modal(),
            on_close: move |_| show_confirm_modal.set(false),
            size: ModalSize::Md,
            title: "Delete all selected videos",
            body: rsx! {
                div { "Selected YouTube IDs are: ", "{csv}" }
                div { class: "mt-2", "Are You Sure?" }
                div { class: "flex flex-cols-2 gap-2",
                    EqButton { class: "mt-2", 
                        on_click: move |_| {
                            action.call(youtube_ids.clone());
                            *VIDEOS_REFRESH.write() = "Videos refresh".to_string();
                        },
                        "Yes" 
                    },                                
                    EqButton { on_click: move |_| {
                        show_confirm_modal.set(false);
                    },
                        "No"
                    }
                }
            }
        }
    }
}