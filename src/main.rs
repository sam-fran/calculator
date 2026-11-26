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
    let status = "Enter an equation!";

    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| render(frame, &input, &result, status))?;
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
                .unwrap_or_else(|error| error.to_string());
        }
    })
}

fn handle_keypress() -> Action {
    if let Event::Key(key) = event::read().expect("Failed to read input") {
        if key.kind == KeyEventKind::Press {
            return match key.code {
                KeyCode::Char(c) => Action::Add(c),
                KeyCode::Backspace => Action::Delete,
                KeyCode::Esc => Action::Exit,
                _ => Action::Continue,
            };
        }
    }

    Action::Continue
}
