use crossterm::event::{self, Event, KeyCode, KeyEventKind};

mod render;
use render::render;

enum Action {
    Continue,
    Delete,
    Add(char),
    Exit,
}
fn main() -> std::io::Result<()> {
    let mut input = String::new();
    let mut result = String::new();

    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| render(frame, &input, &result))?;
            match handle_keypress() {
                Action::Add(c) => input.push(c),
                Action::Delete => {
                    input.pop();
                }
                Action::Continue => (),
                Action::Exit => break Ok(()),
            }

            result = meval::eval_str(&input)
                .map(|value| value.to_string())
                .unwrap_or_else(|error| match error {
                    meval::Error::ParseError(_) => "Error: Invalid formula (check if any expressions are incomplete)".to_string(),
					meval::Error::UnknownVariable(_) => "Error: Unknown variable (variable support coming soon)".to_string(),
					_ => {
                        "".to_string()
                    }
                });
        }
    })
}

fn handle_keypress() -> Action {
    if let Event::Key(key) = event::read().expect("Failed to read input")
        && key.kind == KeyEventKind::Press
    {
        return match key.code {
            KeyCode::Char(c) => Action::Add(c),
            KeyCode::Backspace => Action::Delete,
            KeyCode::Esc => Action::Exit,
            _ => Action::Continue,
        };
    }
    Action::Continue
}
