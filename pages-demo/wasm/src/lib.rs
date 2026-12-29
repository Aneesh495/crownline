//! Local browser study backed by the same native rules and game history.
use crownline::board::{Position, Side};
use crownline::game::{Command, Game, Policy};
use serde_json::{Value, json};

fn snapshot(game: &Game) -> Value {
    let pos = game.position();
    json!({
        "fen": pos.to_string(),
        "side": pos.side(),
        "black": pos.mask(Side::Black),
        "white": pos.mask(Side::White),
        "kings": pos.kings(),
        "outcome": game.outcome(),
        "legal": game.legal().into_iter().map(|t| json!({
            "text": t.to_string(),
            "path": t.path().iter().map(|x| x + 1).collect::<Vec<_>>(),
            "capture": t.is_capture(),
        })).collect::<Vec<_>>(),
        "turns": game.turns().map(|t| t.to_string()).collect::<Vec<_>>(),
    })
}

struct Study {
    game: Game,
    input: Vec<u8>,
    output: Vec<u8>,
}
impl Study {
    fn new() -> Self {
        Self {
            game: Game::new(Position::start(), Policy::Study, None, true, 0).unwrap(),
            input: Vec::new(),
            output: Vec::new(),
        }
    }
    fn command(&mut self, op: u32, arg: &str) -> Result<Value, String> {
        match op {
            0 => {},
            1 => {
                let pos: Position = arg.parse()?;
                self.game = Game::new(pos, Policy::Study, None, true, 0)?;
            },
            2 => {
                self.game.apply(
                    self.game.position().side(), Command::Move { turn: arg.to_string() }, 0, 0
                )?;
            },
            3 => {
                self.game.apply(self.game.position().side(), Command::Takeback, 0, 0)?;
            },
            _ => return Err("unknown local study operation".into()),
        }
        Ok(snapshot(&self.game))
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;
    use std::cell::RefCell;
    thread_local! {
        static STUDY: RefCell<Study> = RefCell::new(Study::new());
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn study_clear() { STUDY.with(|s| s.borrow_mut().input.clear()); }
    #[unsafe(no_mangle)]
    pub extern "C" fn study_byte(byte: u32) -> u32 {
        STUDY.with(|s| {
            let mut s = s.borrow_mut();
            if byte > 127 || s.input.len() >= 256 { return 0; }
            s.input.push(byte as u8); 1
        })
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn study_call(op: u32) -> u32 {
        STUDY.with(|s| {
            let mut s = s.borrow_mut();
            let arg = String::from_utf8(std::mem::take(&mut s.input)).unwrap_or_default();
            let value = match s.command(op, &arg) {
                Ok(state) => json!({"ok":true, "state":state}),
                Err(message) => json!({"ok":false, "error":message, "state":snapshot(&s.game)}),
            };
            s.output = serde_json::to_vec(&value).unwrap();
            s.output.len() as u32
        })
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn study_output(index: u32) -> u32 {
        STUDY.with(|s| s.borrow().output.get(index as usize).copied().unwrap_or(0) as u32)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browser_adapter_preserves_branching_and_invalid_commands() {
        let mut s = Study::new();
        let base = s.command(1, "B:BK8,K11:W7,15,K22").unwrap();
        let moves = base["legal"].as_array().unwrap();
        assert!(moves.iter().any(|m| m["text"] == "11x2"));
        assert!(moves.iter().any(|m| m["text"] == "11x18x25"));
        assert!(s.command(2, "11-12").is_err());
        assert_eq!(snapshot(&s.game), base);
        let next = s.command(2, "11x18x25").unwrap();
        assert_eq!(next["side"], "White");
        assert_eq!(next["turns"], json!(["11x18x25"]));
        assert_eq!(s.command(3, "").unwrap(), base);
        assert!(s.command(1, "invalid").is_err());
        assert_eq!(snapshot(&s.game), base);
        assert!(s.input.is_empty());
        assert!(s.output.is_empty());
    }
}
