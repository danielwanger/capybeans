use dioxus::{core::Element, core_macro::rsx};
use dioxus::prelude::*;




#[component]
pub fn Journal() -> Element {
    rsx! {
        h2 { "Journal" }
    }    

}