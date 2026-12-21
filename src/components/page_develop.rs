// Page used to test development items befor including them in the application proper.
// Remove access to this before deployment.
use dioxus::prelude::*;
use crate::components::gallery_skeleton::GallerySkeleton;

#[component]
pub fn PageDevelop() -> Element {
    rsx! {
        "Develop Page"
        GallerySkeleton {}
    }
}
