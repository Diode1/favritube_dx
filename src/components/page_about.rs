// About page
use dioxus::prelude::*;
use eq_ui::prelude::*;

#[component]
pub fn About() -> Element {
    let navigator = use_navigator();

    rsx! {
        EqText { class: "mt-4 mx-8", variant: TextVariant::H2, "About FavriTube_dx" }
        div { class: "mx-8 mt-4 p-4 border rounded-lg",
            div { "*  Dioxus 0.7.3 Fullstack Web application (Rust-based)." }
            div { "*  Developed under Linux, but uses no Linux-specific items, so should compile under Windows, etc."}
            div { "*  Runs in a web browser."}
            div { "*  Uses Eq_ui 0.5 components from " a { class: "text-blue-400", href: "https://github.com/DioxusLabs/dioxus-components.", "https://github.com/DioxusLabs/dioxus-components"} }
            div { "*  Eq_ui provides a selection of themes that determine backgrounds, button colors, etc." }
            div { "*  FavriTube_dx uses an Sqlite3 database driven by sqlx." }
            div { "*  Does not need a YouTube API key."}
            div { "*  You are free to categorize your collection however you wish. (On YouTube, many videos have only a default category which limits filtering)."}
            div { class: "text-amber-400 mt-4",
                div { "Developed by myself, Bob Daniells, as an 80+ year old Australian retired Software Developer who is about 8 months into learning Rust/Dioxus from scratch." }
                div { class: "text-amber-400", "AI was used to facilitate the learning process, but not to write the code." }
            }
        }
        
        EqText { class: "mt-4 mx-8", variant: TextVariant::H2, "The Rust Advantage" }
        div { class: "mx-8 mt-4 p-4 border rounded-lg",
            div { "This version of FavriTube_dx superceeds an earlier version that was written in NextJS which compiles to JavaScript. " }
            div { "While that version worked OK, the new Dioxus/Rust version offers a noticibly much faster user interface. "}
            div { "Dioxus/Rust fullstack compiles to Web-assembly (WASM) which runs at near native speed in a browser compared with the somewhat slower JavaScript." }
            div { "Rust is an ideal fit for a streaming application such as this in that it uses no 'garbage collection' process. Garbage collection is used in all predecessor languages. " }
            div { "Garbage collection has the potential to introduce delays at indeterminate intervals into the program flow. Unwanted program flow delays can wreck the success of a streaming application by introducing audio glitches \
                 and/or video resolution fallback to a lower resolution setting. "}       
        }
        div { class: "mt-2 mx-8", "Attribution: Red curtain image by Rob Laughter."}
        div { class: "mr-8 flex justify-end",
            EqButton {
                on_click: move |_| navigator.go_back(),
                "Close"
            }
        }     
    }
}