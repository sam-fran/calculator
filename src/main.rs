use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

mod render;
use render::render;

enum Action {
    Continue,
    Delete,
    Add(char),
    Exit,
	Random,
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
				Action::Random => input.push_str(&format!("{}", rand::random::<f64>() % 1.0))
            }

            result = meval::eval_str(&input)
                .map(|value| value.to_string())
                .unwrap_or_else(|error| match error {
                    meval::Error::ParseError(_) => {
                        if input.is_empty() {
                            "".to_string()
                        } else {
                            "Invalid formula"
                                .to_string()
                        }
                    }
                    meval::Error::UnknownVariable(_) => {
                        "Unknown variable".to_string()
                    }
                    _ => "".to_string(),
                });
        }
    })
}

fn handle_keypress() -> Action {
    if let Event::Key(key) = event::read().expect("Failed to read input")
        && key.kind == KeyEventKind::Press
    {
        return match key.code {
			KeyCode::Esc => Action::Exit,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                Action::Exit
            }
			KeyCode::Char('®') => {
                Action::Random
            }
            KeyCode::Char(c) => Action::Add(c),
            KeyCode::Backspace => Action::Delete,
            _ => Action::Continue,
        };
    }
    Action::Continue
}
