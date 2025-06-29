use crate::application::dtos::task::TaskOutput;

use tabled::{settings::Style, Table};

pub fn format_tasks_list(tasks: &[TaskOutput]) -> String {
    if tasks.is_empty() {
        return "No tasks found".to_string();
    }

    let mut table = Table::new(tasks);

    table.with(Style::modern());

    format!("{}", table)
}
