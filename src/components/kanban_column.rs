use dioxus::prelude::*;

#[component]
pub fn KanbanColumn(title: String, count: i32, color: String, children: Element) -> Element {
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
