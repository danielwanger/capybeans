use chrono::Local;
use dioxus::prelude::*;
use dioxus_icons::lucide::Check;

const QUESTIONS: [&str; 5] = [
    "How are you feeling today?",
    "What happened today that was memorable?",
    "What else is on your mind? (brain dump)",
    "What are you grateful for today? (At least three examples)",
    "On what would you like to focus tomorrow?",
];

#[component]
pub fn Journal() -> Element {
    let today = Local::now().date_naive();
    let date = today.format("%d.%m.%Y").to_string();
    // am Anfang alles leer, eine Antwort pro Frage
    let mut answers = use_signal(|| vec![String::new(); QUESTIONS.len()]);
    let mut saved = use_signal(|| false);

    rsx! {
        div {
            class: "journal",
            h2 { "Journal" }
            p { "{date}"}
         

         for (i, question) in QUESTIONS.into_iter().enumerate() {
            div {
                key: "{i}",
                class: "journal-question",
                label {
                    r#for: "journal-{i}",
                    "{question}"
                 }
                 textarea {
                    id: "journal-{i}",
                    rows: "3",
                    value: "{answers.read() [i]}",
                    oninput: move |e: FormEvent| {
                        answers.write()[i] =e.value();
                        saved.set(false);
                    
                    },
                  }
             }
         }
         div { 
            class: "journal-actions",
            if saved() {
                span { 
                    class: "journal-saved",
                    "Saved"
                   Check {size: 18}
                }
            }
            button { 
                class:"primary-button",
                r#type: "button",
                //gespert solange alle felder leer sind
                disabled: answers.read().iter().all(|a| a.trim().is_empty()),
                onclick: move |_| saved.set(true), // später an Backend
                "Save"

             }
          }
        }

    }
}
