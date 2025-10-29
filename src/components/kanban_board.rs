use crate::components::kanban_column::KanbanColumn;
use crate::components::task_card::TaskCard;
use dioxus::prelude::*;

#[component]
pub fn KanbanBoard() -> Element {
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
