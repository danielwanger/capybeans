use dioxus::prelude::*;

//Autor: Divjot
#[derive (Clone, PartialEq)]
enum AppState {
    Dashboard,
    HabitTracker,
    Settings,
    Kalendar,
    ToDo,
}


// Startet Dioxus-Anwendung
fn main() {
    dioxus::launch(HabitTracker);
}

//Autor: Luise
// Hauptkomponente der Benutzeroberfläche
pub fn HabitTracker() -> Element {
    // let paragraph = "Hallo";

    let mut app_state = use_signal (|| AppState :: Dashboard);
    let user = "Alex";
    rsx! {
        // bindet assets ein
        document::Link {
            rel: "stylesheet",
            href: asset!("/assets/main.css")

        }
        h1 {
            "Welcome to Habit Tracker, {user}!"
        }
        //Navigation
        //Autor : Divjot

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
                "HabitTracker"
            }

             button {
                onclick: move |_| {
                    app_state.set(AppState :: Settings);
                },
                "Settings"
            }

            button {
                onclick: move |_| {
                    app_state.set(AppState :: Kalendar);
                },
                "Kalendar"
            }
            button {
                onclick: move |_| {
                    app_state.set(AppState :: ToDo);
                },
                "ToDo"
            }


        }

        //Autor: Divjot
        div {
            class: "content",
            //{paragraph}
            match app_state(){

                AppState :: Dashboard => rsx! {
                    h2 {"Dashboard"}
                    p {"Complete view of HabitTracker"}
                },

                AppState :: HabitTracker => rsx! {
                    h2 {"Add a Habit"}
                    p {"Add a new Habit for tracking"}
                },

                AppState :: Settings => rsx! {
                    h2 {"Settings"}
                    p {"Capybara will help you"}
                },

                AppState :: Kalendar => rsx! {
                    h2 {"Kalendar"}
                    p {"Kalendar will be shown"}
                },

                AppState :: ToDo => rsx! {
                    h2 {"ToDo"}
                    p {"Capybara will help you add ToDo"}
                },


            }
        }
    }
}