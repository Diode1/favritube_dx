// Skeleton that is displayed while videos are loading.
use dioxus::prelude::*;
use crate::PER_PAGE;

#[component]
pub fn GallerySkeleton() -> Element {
    rsx! {
       div { class: "w-5/6 h-full grid grid-cols-4 grid-rows-2 gap-10 mx-10 mt-4",
       for item in 0..PER_PAGE() {
           div {
               key: "{item}",
               CardSkeleton {}
           }
       }
    }
    }
}

#[component]
pub fn CardSkeleton() -> Element {
    rsx! {
        div { class: "menu w-60% h-4 bg-gray-700 opacity-30 rounded-md" }
        div { class: "thumb mt-1 w-60% aspect-video bg-gray-700 opacity-30 rounded-md" }
        div { class: "title mt-1 w-60% h-16 bg-gray-700 opacity-30 rounded-md" }
    }
}