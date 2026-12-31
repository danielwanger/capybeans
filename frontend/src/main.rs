mod auth;
mod calendar_logic;
mod calendars;
mod config;
mod habit_tracker;
mod journal;
mod pop_up_module;
mod profile;
mod profile_logic;

//  Autor: Luise
use crate::auth::{AuthScreen, AuthSession, supabase_logout};
use crate::calendars::Calendar;
use dioxus::prelude::*;
use dioxus_icons::lucide::ListChecks;
use habit_tracker::HabitTracker;
use journal::Journal;
use profile::Profile;

// Autor: Divjot
#[derive(Clone, PartialEq)]
enum AppState {
    Dashboard,
    HabitTracker,
    Profile,
    Settings,
    Kalendar,
    ToDo,
    Journal,
}

const CAPYBARA_IMG: Asset = asset!("/assets/images/capybara.png");

// Autor: Luise
// Startet Dioxus-Anwendung
fn main() {
    dioxus::launch(App);
}

// Hauptkomponente der Benutzeroberfläche
#[component]
pub fn App() -> Element {
    // Autor: Divjot
    let mut app_state = use_signal(|| AppState::Dashboard);
    let mut session = use_context_provider(|| Signal::new(None::<AuthSession>));
    let show_level_up = use_signal(|| false);

    // Autor: Luise
    rsx! {
            // bindet assets ein
            document::Link {
                rel: "stylesheet",
                href: asset!("/assets/main.css")
            }

            header {
                class: "header",
                img { class: "capybara", src: CAPYBARA_IMG, alt: "Capybara" }
                h1 { "CapyBeans" }
            }

            // Autor: Divjot
            // Navigation
            nav {
                button {
                    onclick: move |_| {
                        app_state.set(AppState :: Dashboard);
                    },
                    "Dashboard"
                }

                button {
                    onclick: move |_| {
                        app_state.set(AppState :: HabitTracker);
                    },
                    ListChecks { size: 18 }
                    span { "Habit Tracker" }
                }

                button {
                    onclick: move |_| {
                        app_state.set(AppState :: Kalendar);
                    },
                    "Calendar"
                }

                button {
                    onclick: move |_| {
                        app_state.set(AppState :: Journal);
                    },
                    "Journal"
                }

                button {
                    onclick: move |_| {
                        app_state.set(AppState :: ToDo);
                    },
                    "ToDo"
                }

                if session().is_none() {
                        AuthScreen {
                            on_authenticated: move |new_session| session.set(Some(new_session))
                        }
                    } else {
                        header {
                            class: "header",
                            img { class: "capybara", src: CAPYBARA_IMG, alt: "Capybara" }
                            h1 { "CapyBeans" }

                            // Autor: Divjot
                            // Navigation
                            //nav {
                            button {
                                class: "logout-button",
                                onclick: move |_| {
                                    let token = session().map(|auth| auth.access_token);
                                    session.set(None);
                                    app_state.set(AppState :: Dashboard);
                                    if let Some(token) = token {
                                        spawn(async move { supabase_logout(token).await; });
                                    }
                                },
                                "Log out"
                            }
                        }
                        nav {
                            button { onclick: move |_| app_state.set(AppState::Dashboard), "Dashboard" }
                            button {
                                onclick: move |_| {
                                    app_state.set(AppState :: HabitTracker);
                                },
                                ListChecks { size: 18 }
                                span { "Habit Tracker" }
                            }

                            button {
                                onclick: move |_| {
                                    app_state.set(AppState :: Kalendar);
                                },
                                "Calendar"
                            }

                            button {
                                onclick: move |_| {
                                    app_state.set(AppState :: ToDo);
                                },
                                "ToDo"
                            }

                            button {
                                onclick: move |_| {
                                    app_state.set(AppState :: Settings);
                                },
                                "Settings"
                            }

                            button {
                                onclick: move |_| {
                                    app_state.set(AppState :: Profile)
                                },
                                "Profile"
                            }
                        }

                // Autor: Luise
                div {
                    class: "content",

                    // Autor: Divjot
                    match app_state() {

                        AppState :: Dashboard => rsx! {
                            h2 {"Dashboard"}
                            p {"Complete view of HabitTracker"}
                        },

                    // Autor: Luise
                    AppState :: HabitTracker => rsx! {
                        HabitTracker { show_level_up }
                    },

                        AppState :: Settings => rsx! {
                            h2 {"Settings"}
                            p {"Capybara will help you"}
                        },

                        AppState :: Kalendar => rsx! {
                            Calendar {}
                        },

                    AppState :: Journal => rsx! {
                        Journal {}
                    },

                    AppState :: ToDo => rsx! {
                        h2 {"ToDo"}
                        p {"Capybara will help you add ToDo"}
                    },

                    AppState :: Profile => rsx! {
                        Profile { show_level_up }
                    }
                } //closes match
                } //closed div
                } //closes else
        }
    }
}
