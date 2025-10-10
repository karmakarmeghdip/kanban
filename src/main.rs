use dioxus::prelude::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        div { class: "flex flex-col h-screen overflow-hidden",
            Header {}
            KanbanBoard {}
        }
    }
}

#[component]
fn Header() -> Element {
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

#[component]
fn KanbanBoard() -> Element {
    rsx! {
        main { class: "flex-1 flex gap-4 p-4 overflow-x-auto board-bg",
            KanbanColumn { title: "Backlog", count: 3, color: "red",
                TaskCard {
                    title: "Initial project setup",
                    description: "Configure Tauri, setup folder structure, and initialize Git repository.",
                }
                TaskCard {
                    title: "Design UI mockups",
                    description: "Create wireframes and high-fidelity designs for the main board view.",
                }
                TaskCard {
                    title: "Research file parsing libraries",
                    description: "Look into Serde for Rust to handle task data in TOML or JSON format.",
                }
            }

            KanbanColumn { title: "To Do", count: 2, color: "yellow",
                TaskCard {
                    title: "Implement basic UI layout",
                    description: "Use Dioxus or a similar framework to build the static UI from the mockups.",
                }
                TaskCard {
                    title: "Create data models",
                    description: "Define the data structures for tasks, columns, and the board in Rust.",
                }
            }

            KanbanColumn { title: "In Progress", count: 1, color: "blue",
                TaskCard {
                    title: "Setup Tailwind CSS",
                    description: "Integrate Tailwind CSS into the build process for styling the components.",
                }
            }

            KanbanColumn { title: "Done", count: 0, color: "green" }
        }
    }
}

#[component]
fn KanbanColumn(title: String, count: i32, color: String, children: Element) -> Element {
    let dot_class = format!("tag-{}", color);

    rsx! {
        div { class: "kanban-column flex-shrink-0 w-80 flex flex-col gap-3",
            div { class: "flex items-center justify-between px-2",
                h2 { class: "text-lg font-semibold flex items-center gap-2",
                    span { class: "{dot_class}", "●" }
                    "{title}"
                }
                span { class: "text-sm font-medium px-2 py-0.5 rounded column-count-bg",
                    "{count}"
                }
            }
            div { class: "task-list flex-1 flex flex-col gap-3 p-2 rounded-lg border-2 border-dashed task-list-bg",
                {children}
                button { class: "add-task-btn w-full text-center p-2 rounded-lg transition-colors",
                    "+ Add a task"
                }
            }
        }
    }
}

#[component]
fn TaskCard(title: String, description: String) -> Element {
    rsx! {
        div { class: "task-card p-3 rounded-lg cursor-grab border transition-all hover:transform hover:-translate-y-0.5",
            h3 { class: "font-semibold", "{title}" }
            p { class: "text-sm mt-1 text-subtle", "{description}" }
            div { class: "flex gap-2 mt-3" }
        }
    }
}
