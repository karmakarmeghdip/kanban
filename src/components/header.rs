use dioxus::prelude::*;

#[component]
pub fn Header() -> Element {
    rsx! {
        header { class: "flex items-center justify-between p-3 border-b header-bg",
            div { class: "flex items-center gap-4",
                // Kanban icon
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    width: "24",
                    height: "24",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    class: "brand-accent",
                    rect { x: "3", y: "3", width: "18", height: "18", rx: "2", ry: "2" }
                    line { x1: "9", y1: "3", x2: "9", y2: "21" }
                    line { x1: "15", y1: "3", x2: "15", y2: "21" }
                }
                h1 { class: "text-lg font-bold", "My Project Board" }
                span { class: "text-xs px-2 py-1 rounded badge-bg", "main" }
            }
            div { class: "flex items-center gap-3",
                span { class: "text-sm text-subtle", "Theme:" }
                div { class: "flex items-center gap-1 p-1 rounded-lg theme-switcher-bg",
                    button {
                        class: "theme-btn active p-1.5 rounded-md transition-colors",
                        svg { class: "h-4 w-4", view_box: "0 0 16 16",
                            circle { cx: "8", cy: "8", r: "7", fill: "#89b4fa" }
                        }
                    }
                    button {
                        class: "theme-btn p-1.5 rounded-md transition-colors",
                        svg { class: "h-4 w-4", view_box: "0 0 16 16",
                            circle { cx: "8", cy: "8", r: "7", fill: "#83a598" }
                        }
                    }
                }
            }
        }
    }
}
