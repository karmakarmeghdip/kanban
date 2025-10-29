use dioxus::prelude::*;

#[component]
pub fn TaskCard(title: String, description: String) -> Element {
    rsx! {
        div { class: "task-card p-3 rounded-lg cursor-grab border transition-all hover:transform hover:-translate-y-0.5",
            h3 { class: "font-semibold", "{title}" }
            p { class: "text-sm mt-1 text-subtle", "{description}" }
            div { class: "flex gap-2 mt-3" }
        }
    }
}
