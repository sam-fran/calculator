use ratatui::{
    layout::{
        Constraint::{Fill, Length, Max},
        Layout,
    },
    widgets::{Block, BorderType, Borders, Padding, Paragraph},
};

pub fn render(frame: &mut ratatui::Frame, input_text: &str, result_text: &str) {
    let vertical_layout = Layout::vertical([Fill(1), Length(3)]);
    let [center_area, footer_area] = vertical_layout.areas(frame.area());

    let center_layout = Layout::horizontal([Fill(1), Max(1), Fill(1)]);
    let [input_area, _, result_area] = center_layout.areas(center_area);

    // Box for the input formula by the user
    let input_block = Paragraph::new(input_text).block(
        Block::default()
            .title(" Input ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .padding(Padding::uniform(1)),
    );
    frame.render_widget(input_block, input_area);

    // Box for the output number from calculating the formula
    let result_block = Paragraph::new(result_text).block(
        Block::default()
            .title(" Result ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .padding(Padding::uniform(1)),
    );
    frame.render_widget(result_block, result_area);

    // Footer
    let footer_block = Paragraph::new(" All-Purpose calculator | Press ^c or esc to exit | ALT-r to insert a random float").block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded),
    );
    frame.render_widget(footer_block, footer_area);
}
