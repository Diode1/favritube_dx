// Theme switcher component. Provides a dropdown from which to select one of 26 color themes
// that set page background colors, button colors, etc.

//TODO: Save selection as persistent user preference.

use eq_ui::prelude::*;

#[component]
fn ThemeSwitcher() -> Element {
    let mut theme = EqTheme::use_theme();

    rsx! {
        select { aria_label: "Choose an application theme",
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
