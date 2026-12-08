use dioxus::prelude::*;

#[component]
pub fn Profile() -> Element {
    rsx! {
        h2 {
            "Mein Profil"
        }

        div {
            class: "profile-header",

            div {
                class: "profile-picture",
                "👤"
            }

            div {
                class: "profile-header-info",
                h3 { "Dein Name" }
                p { "Level 5" }
                p { "Mitglied seit..." }
            }
        }

        div {
            class: "profile-info",

        }

        div {
            class: "profile-stats",

            h3 {
                "Statistiken"
            }
        }

        div {
            class: "profile-settings",

            h3 {
                "Einstellungen"
            }

            nav {
                button {
                    "Profil bearbeiten"
                }

                button {
                    "Passwort ändern"
                }

                button {
                    "Abmelden"
                }
            }
        }
    }
}
