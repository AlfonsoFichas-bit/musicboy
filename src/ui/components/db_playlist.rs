use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Clear, List, ListItem},
    style::{Style, Modifier},
    Frame,
};
use crate::app::state::{App, InputMode};
use crate::ui::theme::{PIPBOY_GREEN, PIPBOY_BG};

pub fn render_playlist_modal(f: &mut Frame, app: &mut App) {
    if app.input_mode != InputMode::SelectPlaylistToAdd {
        return;
    }

    let area = centered_rect(60, 50, f.area());
    f.render_widget(Clear, area); // Clear background under the popup

    let block = Block::default()
        .title(" Select Playlist ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(PIPBOY_GREEN))
        .style(Style::default().bg(PIPBOY_BG));

    let items: Vec<ListItem> = app.playlists
        .iter()
        .map(|name| ListItem::new(name.clone()))
        .collect();

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol(">> ");

    f.render_stateful_widget(list, area, &mut app.playlist_state);
}

// Helper to center the popup
fn centered_rect(percent_x: u16, percent_y: u16, r: ratatui::layout::Rect) -> ratatui::layout::Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    let popup_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1]);

    popup_layout[1]
}