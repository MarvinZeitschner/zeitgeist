use tabled::{
    settings::{peaker::Priority, Height, Settings, Width},
    Table, Tabled,
};

use crate::util::terminal::get_terminal_size;

pub fn format_list_as_table<T>(items: &[T], empty_message: &str) -> String
where
    T: Tabled,
{
    if items.is_empty() {
        return empty_message.to_string();
    }

    let (width, height) = get_terminal_size();

    let settings = Settings::default()
        .with(Width::wrap(width).priority(Priority::max(true)))
        .with(Width::increase(width))
        .with(Height::limit(height))
        .with(Height::increase(height));

    let mut table = Table::new(items);
    table.with(settings);

    format!("{}", table)
}
