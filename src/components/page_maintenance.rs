// Maintenance page. Caters for database backup and restore or saving imported URLs to a text file.
// Includes a batch delete option and a report launch button.
use dioxus::prelude::*;
use eq_ui::prelude::*;
use eq_ui::molecules::{EqModal, ModalSize};
use crate::components::report_button::ReportButton;

use crate::backend::server_functions::{delete_marked_videos, create_backup, backups_list, urls_to_file, restore_database};
use crate::{BACKUPS_PATH, SELECTED_BACKUP_FILENAME};
use crate::URLS_SAVE_PATH;
use crate::VIDEOS_REFRESH;
use crate::BACKUPS_LIST_REFRESH;
use crate::BackupFile;

#[component]
pub fn Maintenance() -> Element {
    rsx! { 
        div {class: "mx-4", 
        EqText { variant: TextVariant::H2, "Maintenance Page"}},
        div { class: "flex flex-cols-2 gap-4 p-1 items-center",
            DeleteMarkedVideos {}
            div { class: "mt-4 border rounded-lg p-4",
                aria_label: "Report launch button",
                ReportButton {}
            }       
        }
        Backups {}
    }
}

#[component]
pub fn DeleteMarkedVideos() -> Element {
    let mut show_confirm_modal = use_signal(|| false);

    let do_deletes = {
        let _ = async move { 
            let result = delete_marked_videos().await;
            match result {
                Ok(_) => rsx! { {
                      show_confirm_modal.set(false);
                      *VIDEOS_REFRESH.write() = "Videos Refresh".to_string();
                }},
                Err(_) => rsx! {"Batch deletes failed."},
            }
        };       
    };

    rsx! {
        div { class: "mt-4 mx-4 border rounded-lg p-4",
            EqButton {
                "Delete Marked Videos"
            }
        }
        div { aria_label: "Video batch delete confirm modal",
            EqModal {
                open: show_confirm_modal(),
                on_close: move |_| show_confirm_modal.set(false),
                size: ModalSize::Md,
                title: "Delete all marked videos",
                body: rsx! {
                    div { "Are You Sure?" }
                    div { class: "flex flex-cols-2 gap-2",
                        EqButton { 
                            on_click: move |_| do_deletes,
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
}


#[component]
pub fn Backups() -> Element {
    rsx! {
        EqText { class: "ml-4 mt-8 mb-4", variant: TextVariant::H3, "Note: All backup files are in Public/Backups folder in executable's path."}
        div { class: "max-w-250 mx-4 border rounded-lg p-4",
            div { 
                EqText { variant: TextVariant::H2, "Backup/Restore Database" }
            }
            div {class: "flex flex-cols-3 gap-2 items-center",
               div { class: "w-30, flex-none", BackupButton {} }
               div { class: "w-80, flex-1", BackupList {} }
               div { class: "w-30, flex-none", RestoreButton {} }
            }
        }

        div { class: "max-w-250 mt-8 mx-4 border rounded-lg p-4",
           div { 
                EqText { variant: TextVariant::H2, "Save YouTube URLs to File" }
                div { class: "mt-4", UrlsToFile {} }
            }   
        }
    }
}

#[component]
pub fn BackupButton() -> Element {
    let mut message = use_signal(|| String::new());

    rsx! { 
        div { class: "mt-4 mx-4",
            EqButton {
                on_click: move |_| {
                    let path = BACKUPS_PATH.to_string();
                    tracing::info!("path: {}", path);       
                        async move { 
                            match create_backup(path).await {
                                Ok(response) => {
                                    // Truncate response string to suit UI
                                    let trunc: String = response.chars().take(26).collect();
                                    message.set(format!("{}{}", trunc, "..."));
                                },
                                Err(error) => message.set(format!("Database backup failed!: {error}")),
                            };
                            *BACKUPS_LIST_REFRESH.write() = "Backups refresh".to_string();
                        }
                    },
                    "New Backup"
                }
            p { "{message}" }
        }
    }
}


#[component]
pub fn BackupList() -> Element {
    let mut err_msg = use_signal(|| String::new());
    let mut backup_data = use_signal(|| <Vec<BackupFile>>::default());
    let backups = use_resource(move || { 
        let _ = BACKUPS_LIST_REFRESH();
        async move { backups_list(BACKUPS_PATH()).await }
    });

    match &*backups.read_unchecked() {
        Some(Ok(data)) => {backup_data.set(data.to_vec())}
        Some(Err(error)) => { err_msg.set(format!("Backups Load Error: {}", error).to_string())}
        None => { err_msg.set("Loading...".to_string())}
    };

    rsx! {
        div { class: "w-full border rounded-lg p-2",
            select {
                id: "backup_select",
                oninput: move |evt| { *SELECTED_BACKUP_FILENAME.write() = evt.value(); },
                for backup in backup_data().iter() {
                    option {
                        id: "backups",
                        size: "5",
                        key: "{backup.id}", 
                        value:  "{backup.filename}",
                        "{backup.filename}"
                    }
                }
            }
            p { class: "text-green-400", {format!("Selected: {}", SELECTED_BACKUP_FILENAME())} }
        }
    }
}


#[component]
pub fn RestoreButton() -> Element {
    let mut message = use_signal(|| String::new());
    let mut show_confirm_modal = use_signal(|| false);

    rsx! { 
        div { class: "mt-4 mx-4",
            EqButton {
                on_click: move |_| {
                    if SELECTED_BACKUP_FILENAME.len() > 0 {
                        show_confirm_modal.set(true);
                    }
                },
                "Restore From Selected"
            }
            p { "{message}" }
            EqModal {
            open: show_confirm_modal(),
            on_close: move |_| show_confirm_modal.set(false),
            size: ModalSize::Md,
            title: format!("Restore database from: {}", SELECTED_BACKUP_FILENAME()),
            body: rsx! {
                div { "Warning! This historical backup may not contain all videos that are in the current version."}
                div { "Are You Sure?" }
                div { class: "flex flex-cols-2 gap-2",
                    EqButton { 
                        on_click: move |_| {
                            async move { 
                                match restore_database(SELECTED_BACKUP_FILENAME()).await {
                                    Ok(response) => message.set(response),
                                    Err(error) => message.set(format!("Restore failed!: {error}")),
                                }
                            }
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
}

#[component]
pub fn UrlsToFile() -> Element {
    let mut message = use_signal(|| String::new());

    rsx! {
        EqButton {
            on_click: move |_| async move {
                match urls_to_file(URLS_SAVE_PATH()).await {
                    Ok(response) => message.set(response),
                    Err(error) => message.set(format!("URLs save failed!: {error}")),
                };
            },    
            "Save URLs to File"
        }
        p { "{message}" }
    }
}

