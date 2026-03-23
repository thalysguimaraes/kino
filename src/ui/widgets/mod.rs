use ratatui::{
    layout::Constraint,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Row, Table},
};

#[allow(dead_code)]
pub fn rows_table(title: &str, rows: &[(String, String)]) -> Table<'static> {
    let title = title.to_string();
    let rows = rows
        .iter()
        .map(|(label, value)| Row::new(vec![label.clone(), value.clone()]))
        .collect::<Vec<_>>();
    Table::new(rows, [Constraint::Length(18), Constraint::Min(10)])
        .header(
            Row::new(vec!["Field", "Value"]).style(Style::default().add_modifier(Modifier::BOLD)),
        )
        .block(Block::default().borders(Borders::ALL).title(title))
        .column_spacing(1)
}

#[allow(dead_code)]
pub fn bullet_list(
    title: &str,
    items: impl IntoIterator<Item = String>,
    selected: Option<usize>,
) -> List<'static> {
    let title = title.to_string();
    let items = items
        .into_iter()
        .enumerate()
        .map(|(index, text)| {
            let prefix = if selected == Some(index) { ">" } else { " " };
            ListItem::new(Line::from(vec![
                Span::raw(format!("{prefix} ")),
                Span::raw(text),
            ]))
        })
        .collect::<Vec<_>>();
    List::new(items).block(Block::default().borders(Borders::ALL).title(title))
}
