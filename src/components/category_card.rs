// Category card showing data for a single category.
use dioxus::prelude::*;
use crate::CategoryModel;
use crate::SELECTED_VIDEO_ID;
use crate::{SELECTED_CATEGORY_ID, ASSIGNED_CATEGORY_REFRESH, CATEGORY_LIST_REFRESH};
use crate::backend::server_functions::{update_category_id, check_category_in_use, delete_category};

#[component]
pub fn CategoryCard(category: CategoryModel) -> Element {
    // TODO: make use of onmounted to scroll to and highlight default category in list.
    let message = use_signal(|| String::new());
    let mut update_result = use_signal(|| None);
    
    rsx! {
        div { class: "flex flex-cols-2 justify-between",
            div { class: "px-2 ring-2 ring-transparent hover:ring-blue-500 rounded-lg  
                focus:ring-blue-500 rounded-lg",
                onmouseover: move |_| {
                    *SELECTED_CATEGORY_ID.write() = category.id.to_string();
                },
                onclick: move |_| {
                    let catid = category.id.to_string();
                    async move {
                        let res = Some(
                            update_category_id(SELECTED_VIDEO_ID().to_string(), catid).await);
                        update_result.set(res);
                        *ASSIGNED_CATEGORY_REFRESH.write() = "Assigned Category Refresh".to_string();
                    }
                },
                div {
                    {category.categoryname.clone()}
                },
            }
            CategoryDeleteButton { category: category.clone() }
            p { {message} }
        }
    }
}

#[component]
pub fn CategoryDeleteButton(category: CategoryModel) -> Element {
    let mut cat_in_use = use_signal(|| 0_i64);
    let mut action = use_action( delete_category );

    // Disable in-use categories buttons
    let _ = use_resource(move || {
        let catid = category.id.to_string();
        async move { 
            match check_category_in_use(catid).await {
                Ok(data) => cat_in_use.set(data),
                Err(_e) => {}
            };
        }
    });

    tracing::info!("cat in use: {:?}", cat_in_use);

    rsx! {
        div { hidden: Some(cat_in_use() > 0),
            button {
                class: "text-black bg-red-400 px-2",
                onclick: move |_| {
                    action.call(category.id.to_string());
                },
                "Del"
            }
            if let Some(result) = action.value() {
                match result {
                    Ok(_) => rsx! { {
                      *CATEGORY_LIST_REFRESH.write() = "Category List Refresh".to_string();},
                    },
                    Err(_) => rsx! {"Category delete failed."},
                 }
            }
        }
    }
}

