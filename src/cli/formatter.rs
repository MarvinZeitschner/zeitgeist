use tabled::{settings::Style, Table, Tabled};

pub fn format_list_as_table<T>(items: &[T], empty_message: &str) -> String
where
    T: Tabled,
{
    if items.is_empty() {
        return empty_message.to_string();
    }

    let mut table = Table::new(items);
    table.with(Style::modern());

    format!("{}", table)
}
