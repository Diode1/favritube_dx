use dioxus::prelude::*;
use eq_ui::prelude::*;
use dioxus::logger::tracing::{Level};
use serde::*;
use eq_ui::organisms::*;
use crate::components::{page_import::PageImport, page_gallery::PageGallery,
    page_player::PagePlayer, paginator::Paginator,
    searcher::Searcher, page_maintenance::Maintenance, page_about::About,
    category_switcher::CategorySwitcher, page_report::PageReport, page_develop::PageDevelop};


mod components;
mod backend;

use crate::backend::server_functions::{backups_dir_path, urls_save_file_path};

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Navbar)]
    #[route("/")]
    Home {},
    #[route("/import")]
    Import {},
    #[route("/gallery")]
    Gallery {},
    #[route("/maintenance")]
    Maintenance {},
    #[route("/report")]
    Report {},
    #[route("/develop")] // For dev work only. Exclude route access from release.
    Develop {},
    #[end_layout]
    // Following items have no NavBar...
    #[route("/about")]
    About {},
    #[route("/player/:video_id")]
    Player {video_id: String},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
//const HEADER_SVG: Asset = asset!("/assets/header.svg");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

static INITIAL_BROWSER_WIDTH: GlobalSignal<i32> = Signal::global(|| 1000);
static VIDEOS: GlobalSignal<Vec<VideoModel>> = GlobalSignal::new(Vec::new);
static VIDEOS_REFRESH: GlobalSignal<String> = Signal::global(|| String::new());
static CATEGORIES: GlobalSignal<Vec<CategoryModel>> = GlobalSignal::new(Vec::new);
static PAGE: GlobalSignal<i64> = Signal::global(|| 1);
static PER_PAGE: GlobalSignal<i64> = Signal::global(|| 8);
static SEARCH_STRING: GlobalSignal<String> = Signal::global(|| String::from(""));
static VIDEO_COUNT: GlobalSignal<i64> = Signal::global(|| 1);
static PAGE_COUNT: GlobalSignal<i64> = Signal::global(|| 0);
static PAGINATOR_STRING: GlobalSignal<String> = Signal::global(|| String::new());
static BACKUPS_PATH: GlobalSignal<String> = Signal::global(|| String::new());
static URLS_SAVE_PATH: GlobalSignal<String> = Signal::global(|| String::new());
static SELECTED_VIDEO_ID: GlobalSignal<String> = Signal::global(|| String::new());
static SELECTED_CATEGORY_ID: GlobalSignal<String> = Signal::global(|| String::new());
static ASSIGNED_CATEGORY_REFRESH: GlobalSignal<String> = Signal::global(|| String::new());
static CATEGORY_LIST_REFRESH: GlobalSignal<String> = Signal::global(|| String::new());
static SELECTED_BACKUP_FILENAME: GlobalSignal<String> = Signal::global(|| String::new());
static SELECTED_CATEGORY_FILTER: GlobalSignal<String> = Signal::global(|| String::new());
static BACKUPS_LIST_REFRESH: GlobalSignal<String> = Signal::global(|| String::new());

fn main() {
    // Initialize the logger with INFO level
    dioxus::logger::init(Level::INFO).expect("logger failed to init");
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let _theme = EqTheme::use_theme_provider();
    let _ = dioxus::logger::init(Level::INFO);

    // Initialize a default database backups location...
    let dir = use_loader(|| backups_dir_path())?.to_string();
    *BACKUPS_PATH.write() = dir.clone();
    let filepath = use_loader(|| urls_save_file_path())?.to_string();
    *URLS_SAVE_PATH.write() = filepath.clone();

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS } document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: UI_TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: UI_INDEX_CSS }
        document::Link { rel: "stylesheet", href: UI_BUTTONS_CSS }

        EqThemeRenderer {}
        Router::<Route> {}
    }
}

#[component]
fn EqThemeRenderer() -> Element {
    let theme = EqTheme::use_theme();

    let (key, css) = match &*theme.read() {
        EqTheme::Custom(css) => ("custom".to_string(), css.clone()),
        other => {
            let name = format!("{:?}", other);
            let content = other.css_content().unwrap_or("").to_string();
            (name, content)
        }
    };

    rsx! {
        style { key: "{key}", dangerous_inner_html: "{css}" }
    }
}

#[component]
fn ThemeSwitcher() -> Element {
    let mut theme = EqTheme::use_theme();

    rsx! {
        select {
            onchange: move |evt: Event<FormData>| {
                let name = evt.value();
                if let Some((_, variant)) = EqTheme::build_in_variants()
                    .into_iter()
                    .find(|(n, _)| *n == name)
                {
                    theme.set(variant);
                }
            },
            for (name, _variant) in EqTheme::build_in_variants() {
                option { value: "{name}", "{name}" }
            }
        }
    }
}

#[component]
pub fn Hero() -> Element {
    rsx! {
        div { class: "ml-4 mt-4",
            EqText { variant: TextVariant::H1, "Page title" }
        }
    }
}

/// Home page
#[component]
fn Home() -> Element {
    let nav = navigator();
    rsx! {
        EqHeroShell {
            title: "FavriTube_dx",
            subtitle: "Rapid access to all your YouTube favorites - but without the chaff.",
            title_color: "var(--my-custom-color)",       // optional color override
            subtitle_color: "#ff6b6b",                   // accepts any CSS color value
            background: rsx! {
                EqImage {
                    aria_label: "Red curtain image",
                    src: asset!("/assets/rob-laughter-WW1jsInXgwM-unsplash.jpg"),
                    alt: "Hero background",
                    size: AtomImageSize::Full,
                    object_fit: ObjectFit::Cover,
                }
            },
            actions: rsx! {
                div { class: "flex flex-cols-2 gap-8", 
                    EqButton {
                        on_click: move |_| { nav.push(Route::Import {}); },
                        "Get started"
                    }
                    EqButton {
                        on_click: move |_| { nav.push(Route::About {}); },
                        "About"
                    }
                } 
            },
        }
        div { class: "mx-8 mt-4 text-amber-400",
            aria_label: "FavriTube_dx: introductory text",
            div { "FavriTube_dx allows you to assemble a searchable private archive of your personal YouTube favorites, free from distractions like the clickbait that plagues normal YouTube use." }
            div { "It is NOT a downloader. It simply indexes YouTube links and allows them to be played in embedded mode." }
            div { "Some YouTube videos will be flagged to be played on YouTube only." }
            div { "FavriTube_dx was built as a Dioxus Fullstack Web application." }
            div { "Dioxus uses the Rust programming language which runs much faster than an equivalent JavaScript version." }
        }
        // Temporary button. Exclude or hide in release/
        div { class: "mt-2 mx-8 hidden",  
            EqButton {
                on_click: move |_| {navigator().push(Route::Develop {});},
                "Develop"
            }
        }
        }
}
   

// Import page
#[component]
pub fn Import() -> Element {
    rsx! { PageImport {} }
}

#[component]
pub fn Gallery() -> Element {
    rsx! {
        ErrorBoundary {
        handle_error: |errors: ErrorContext| {
                rsx! {
                    div {
                        "Oops, we encountered an error. Please report {errors:?} to the developer of this application"
                    }
                }
            },
            PageGallery {}
        }
    }
}

#[component]
pub fn Player(video_id: String) -> Element {
    rsx! {
        PagePlayer {video_id}
    }
}

#[component]
pub fn Report() -> Element {
    rsx! {
        PageReport {}
    }
}

#[component]
pub fn Develop() -> Element {
    rsx! {
        PageDevelop {}
    }
}

// Shared navbar component.
#[component]
fn Navbar() -> Element {
    let route = use_route::<Route>();
    rsx! {
        div { class: "mt-1 mb-2",
            id: "navbar",
            aria_label: "navigation bar",
            Link {
                to: Route::Home {},
                "Home"
            }
            Link {
                to: Route::Import {},
                "Import"
            }
            if matches!(route, Route::Gallery {}) {
                div {class: "flex flex-cols-2 border rounded-lg px-2 bg-blue-400 mr-2 gap-2 items-center",
                    "Category:"
                    CategorySwitcher {}
                }
            }
            Link {
                to: Route::Gallery {},
                "Gallery"
            }
            Link {
                to: Route::Maintenance {},
                "Maint"
            }
            if matches!(route, Route::Gallery {}) {
                div {
                    Searcher {},
                }
                div {
                    Paginator {},
                }
            },
            div { class: "flex flex-cols-2 border rounded-lg px-2 bg-blue-400 mr-2 gap-2 items-center",
                "Theme:"
                ThemeSwitcher {}
            }
        }
        Outlet::<Route> {}
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoModel {
    pub id: i64,
    pub category_id: i64,
    pub categoryname: String,
    pub video_url: String,
    pub youtube_id: String,
    pub title: String,
    pub author_name: String,
    pub thumbnail_url: String,
    pub marked: bool,
}

#[derive(Debug,Clone,PartialEq, Serialize, Deserialize, Default)]
pub struct ImportStatus {
    status: String,
    title: String,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CategoryModel {
    pub id: i64,
    pub categoryname: String,
    pub marked: bool,
}

// Form structs
#[derive(Deserialize, Serialize)]
pub struct CategoryForm {
    categoryname: String,
}

#[derive(Debug, Default, Clone,PartialEq, Serialize, Deserialize)]
pub struct BackupFile {
    pub id: String,
    pub filename: String,
}

// Test data...
pub static PUBLIC_DOMAIN_URLS: &[&str] = &[
        "https://www.youtube.com/watch?v=B-yqjttO1_Q&list=PLvCmem6scWG0upqSrDy1-vNXA7pxqKxnz",
        "https://www.youtube.com/watch?v=dOWoT5gwHkY&list=PL-PEP3oDTy0boKsCSaMMAa7ZLQSs5mFF1",
        "https://www.youtube.com/watch?v=ZuPgXDWMB-Q&list=PLDXQV-VDqdfbE5de06YTd8jwR5wejx_PW",
        "https://www.youtube.com/watch?v=kBGV-BbjxsA&list=PLTYZuvjJPVnGYlXEiFujZFQNk6WMIp6u7",
        "https://www.youtube.com/watch?v=BposAM8QAGo",
        "https://www.youtube.com/watch?v=3Heuj_J5WJ0",
        "https://www.youtube.com/watch?v=jwvvcGZ0EAQ",
        "https://www.youtube.com/watch?v=XR65Ok-fuWs&list=PLRfEQAlSINBUuWkW7OPXMYuWehSbzvJAo",
        "https://www.youtube.com/watch?v=_qEZHth_GUM",
        "https://www.youtube.com/watch?v=0QG2xVOU3cc",
        "https://www.youtube.com/watch?v=jWb0uJPciQI",
        "https://www.youtube.com/watch?v=5EtThQx_hQ4"];
