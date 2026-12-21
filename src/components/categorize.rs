// Select and assign a user-defined category to each imported video. YouTube categories are
// not used as many videos on YouTube have only a default category attached which prevents
// accurate search by category. All videos can be displayed by selection the "Any" category.

use dioxus::prelude::*;
use eq_ui::prelude::*;
use crate::CATEGORIES;
use crate::{SELECTED_VIDEO_ID, ASSIGNED_CATEGORY_REFRESH, CATEGORY_LIST_REFRESH};
use crate::backend::server_functions::{category_list, get_video_by_id, create_category};
use dioxus_fullstack::Form;
use crate::components::category_card::CategoryCard;

use crate::CategoryForm;

#[component]
pub fn Categorize() -> Element {
    // This component is owned by the gallery_card menu modal.
    rsx! {
        div {
           CurrentVideo {}
           CategoryList {}
           AddCategory {}
        }
    }
}

#[component]
pub fn CurrentVideo() -> Element {
    let video = use_resource(move|| async move {
      let _ = ASSIGNED_CATEGORY_REFRESH.read().clone();  // Allow resource restart from CategoryCard
      get_video_by_id(SELECTED_VIDEO_ID()).await });     

    rsx! {
        EqText { class: "mt-1 mx-4 mb-2", variant: TextVariant::H2, "Categorize this video..." }

        match &*video.read_unchecked() {
            Some(Ok(data)) => rsx! {
                div { class: "mx-8 border rounded-lg p-2",
                    p { {format!("{} {}", "Id: " , data.youtube_id.clone() )}}
                    p { {format!("{} {}", "Title: ", data.title.clone() )}}
                    p { {format!("{} {}", "URL: ", data.video_url.clone() )}}
                    if data.categoryname.len() > 0 {
                       p { class: "text-green-500", {format!("{} {}", "Category: ", data.categoryname.clone() )}}
                    } else {
                       p { class: "text-red-500", {format!("{} {}", "Category: ", "NONE".to_string() )}}
                    }
                }    
            },
            Some(Err(e)) => rsx! {
                p { "Failed to get video data: {e}"}
            },
            None => rsx! { p {"Loading..."}},
        }
    }
}

#[component]
pub fn CategoryList() -> Element {
    let mut message = use_signal(|| String::new());
    let _ = use_resource(move || async move {
        let _ = CATEGORY_LIST_REFRESH();
        match category_list().await {
            Ok(data) => {
                *CATEGORIES.write() = data;
            }
            Err(e) => { message.set(format!("Categories write error: {}", e))}
        }
    });
    
    let list = CATEGORIES();
    
    if list.len() == 0 {
        rsx!(
            div { class: "text-center text-xl", "No Categories" }
        )
    } else {
        rsx! {
            EqText { class: "mt-4 mx-4 mb-1", variant: TextVariant::H2, "Available Categories..."}
            EqText { class: "mt-2 mx-6 mb-4", variant: TextVariant::Muted, "Click name to assign or re-assign...  (Only items with a Del button are not in use and are deletable)"}
            ol {
                div { class: "max-w-1/2 h-16 p-2 mx-8 border rounded-md overflow-y-auto",
                aria_label: "List of available categories",
                    for category in list.iter() {
                        p {
                            CategoryCard { category: category.clone() }
                        }
                    }
                }
                p {{message}}
            }
        }
    }    
}
   
#[component]
pub fn AddCategory() -> Element {
    let mut cat_value = use_signal(|| String::new());

    rsx! {
        EqText { class: "mt-4 mx-4 mb-2", variant: TextVariant::H2, "Add Category..." }

        form {
            onsubmit: move |evt: FormEvent| async move {
                evt.prevent_default();
                let values: CategoryForm = evt.parsed_values().unwrap();

                match create_category(Form(values)).await {
                    Ok(_) => {},
                    Err(e) => { tracing::info!("Error: {:?}", e)}
                }
                *CATEGORY_LIST_REFRESH.write() = "Category List Refresh".to_string();
            },
            div { class: "mx-8 flex flex-cols-2 gap-2 items-center",
                EqLabel { class: "w-20 flex-none", for_id: "category", "Category" },
                EqInput { class: "max-w-1/2 flex-1",
                    name: "categoryname",
                    kind: InputKind::Text,
                    placeholder: "new category",
                    value: cat_value,
                    oninput: move |e: Event<FormData> | { cat_value.set(e.value()); },
                }
                button { class: "bg-green-500 text-white p-2",
                    aria_label: "Create a new category",
                    r#type: "submit", 
                    "Submit" 
                }
            }
        }
    }
}
