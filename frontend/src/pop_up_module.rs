use dioxus::prelude::*;


//Schließt sicher mit Escape, klick auf den Hintergrund und Button
// den Inhalt (Buttons,...) gibt man als Kinder mit
#[component]
pub fn Popup (title: String, subtitle: Option<String>, on_close: EventHandler<()>, children: Element) -> Element {
    rsx! {
        div{
            class: "popup-backdrop",
            tabindex: "-1",
            //Escape funktioniert sofort, da fokus auf dem Pop-up ist
            onmounted: move |e| async move {
                let _ = e.set_focus(true).await;
            },
            onkeydown: move |e| {
                if e.key() == Key::Escape {
                    on_close.call(());
                }
            },
            onclick: move |_| on_close.call(()), 
        

            div {
                class: "popup",
                role: "dialog",
                "aria-modal": "true",
                // Klicks im Fenster sollen es nicht schließen
                onclick: move |e| e.stop_propagation(),


                header { class : "popup-header",
                    div {
                        h2 { class:"popup-title", "{title}"}
                        // Optional grauer Untertietel unter der Überschrift
                        if let Some(sub) = subtitle {
                            p { class: "popup-subtitle", "{sub}"}
                        }
                        }
                        
                        button {
                            class: "popup-close",
                            "aria-label": "Close",
                            onclick: move |_| on_close.call(()),
                            "✕"
                        }
                }
                div { class: "popup-body", {children} }

            }
        }
    }
}