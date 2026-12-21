// Page to facilitate import of YouTube URLs using copy/paste.
use dioxus::prelude::*;
use eq_ui::prelude::*;
use eq_ui::atoms::{EqProgress, ProgressSize, ProgressVariant};
use crate::components::{counter::Counter, 
    public_domain_populator::PublicDomainPopulator, 
    public_domain_deleter::PublicDomainDeleter, report_button::ReportButton};

use crate::ImportStatus;
use crate::backend::server_functions::process_import;
use crate::VIDEOS_REFRESH;

// Could have used a context provider here to share data between components, but this is easier...
//static STATUSES: GlobalSignal<Vec::<ImportStatus>> = Signal::global(|| vec![]);
static STATUS: GlobalSignal<ImportStatus> = Signal::global(|| ImportStatus::default());
static IMPORT_COUNT_MAX: GlobalSignal<f64> = Signal::global(|| 0.0);
static IMPORT_COUNT_CURRENT: GlobalSignal<f64> = Signal::global(|| 0.0);
static PROGRESS_PERCENT: GlobalSignal<f64> = Signal::global(|| 0.0 );

#[component]
pub fn PageImport() -> Element {
    rsx! {
        div { class: "ml-4 mt-4",
            EqText { variant: TextVariant::H2, "YouTube Video Import Page" }
        }
        div { class: "w-3/4 mt-4 ml-4 p-4 overflow-y-auto border rounded-lg",
            aria_label: "How to import from YouTube",
            div { "Open your web browser on YouTube (E.g. on a second tab)." }
            div { "Find a YouTube item of interest, then, simply copy/paste it's URL into the text area below (left)."} 
            div { "You may copy/paste as many items as you wish before clicking the Submit button." }
            div { "Clicking Submit will save all items to FavriTube's database so that they can then be played at will via the Gallery page."}
        }
        div { class: "ml-4 mt-2 flex flex-cols-4 gap-4",
            div { class: "text-green-400",
                aria_label: "Imported videos and page counter",
                Counter {}
            }
            div {
                aria_label: "Public domain batch import button",
                PublicDomainPopulator {}
            }
            div {
                aria_label: "Button to batch delete public domain imports",
                PublicDomainDeleter {}
            } 
            div {
                aria_label: "Launch report button",
                ReportButton {}
            }
        }  
        div { class: "flex flex-cols-2 gap-2 ml-4",
            CaptureArea {}
            ConfirmArea {}   
        }
    }
} 

#[component]
pub fn CaptureArea() -> Element {
    let mut content = use_signal(|| String::new());
  
    let fetch_statuses = move |_| async move {

          // Split content into separate lines and remove any blanks
        let c = content.to_string();
        let lines: Vec<&str> = c.split('\n')
            .flat_map(|line| line.split(','))
            .filter(|s| !s.is_empty())
            .collect();
        *IMPORT_COUNT_MAX.write() = lines.len() as f64;

         tracing::info!("Lines: {:?}", lines);
         for line in lines {
            tracing::info!("Line: {:?}", line.to_string());
            match process_import(line.to_string()).await {
                Ok(data) => {
                   tracing::info!("Returned status: {:?}", data); 
                   *STATUS.write() = data;
                   *VIDEOS_REFRESH.write() = "Videos refresh".to_string();
                },
                Err(e) => println!("Error fetching status: {:?}", e),
            }
        }
    };

    let clear_inputs = move |_| {
        content.clear();
    };
    
    rsx! {
        div {
            textarea { class: "mt-2 p-4 overflow-y-auto border rounded-lg",
                name: "import_area",
                aria_label: "Videos import area",
                rows: "8",
                cols: "60",
                placeholder: "Paste YouTube URL(s) here...",
                value: content,
                oninput: move |event| {
                    let new_value = event.value();
                    content.set(format!("{}\n", new_value)); // Append line feed
                },
            }
            div { class: "mt-2 flex flex-cols-2 gap-4",
                EqButton {
                    on_click: fetch_statuses,
                    "Submit"
                }
                EqButton {
                    on_click: clear_inputs,
                    "Clear"
                }
            }
        }
    }
}

#[component]
pub fn ConfirmArea() -> Element {
    let mut confirm_list = use_signal(|| vec![]);
    let data = STATUS.read();
    let mut s: String = "".to_string();
    if data.status.len() > 0 {
        s = format!("{}{}{}{}", data.status, ": ", data.title, "\n");
    }    
    confirm_list.push(s);
    *IMPORT_COUNT_CURRENT.write() += 1.0;
    let percent: f64 = IMPORT_COUNT_CURRENT() / IMPORT_COUNT_MAX();
    tracing::info!("progress max: {:?}", IMPORT_COUNT_MAX());
    tracing::info!("progress current: {:?}", IMPORT_COUNT_CURRENT());
    tracing::info!("progress percent: {:?}", percent);
    *PROGRESS_PERCENT.write() = percent; 
    let statuses_string = confirm_list().join("\n");
  
    rsx! {
        div {
            textarea { class: "mt-2 p-4 overflow-y-auto border rounded-lg",
                name: "confirm_area",
                aria_label: "Import confirmations list",
                placeholder: "Confirmations",
                rows: "8",
                cols: "60",
                value: statuses_string,
                onmounted: move |_| { document::eval("el => el.scrollTop = el.scrollHeight"); },
            }
            div { class: "flex flex-cols-2 justify-between",
                div { class: "mt-2",
                aria_label: "Button to clear imports confirmations",
                    EqButton {
                        on_click: move |_| {
                            *STATUS.write() = ImportStatus::default();
                            confirm_list.clear();
                        },
                        "Clear"
                    }
                }
                div { class: "mt-4 w-3/4 items-end",
                aria_label: "Imports progress bar",
                   ProgressBar {}
                }
            }
        }
    }
}

#[component]
pub fn ProgressBar() -> Element {
    rsx! {
        EqProgress {
            size: ProgressSize::Lg,
            variant: ProgressVariant::Success,
            value: PROGRESS_PERCENT().into(),
            label: true,
        }
    }
}