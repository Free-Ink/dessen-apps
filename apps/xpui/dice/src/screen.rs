//! The app's one screen: a caption, the dice to pick from, and under them
//! the roll.

use xpui::prelude::*;
use xpui::{Edges, Font, Key, Renderer};

use crate::model::dice::{self, Dice};
use crate::views::styles::{CAPTION_GAP, MARGIN, RESULT_GAP};
use crate::views::{DiceGrid, RollPanel};

/// The line at the top of the screen.
const CAPTION: &str = "Dice: tap a die to roll";
/// The die picked first: the d20.
const FIRST: usize = 5;

/// What the screen's taps and keys ask for.
#[derive(Clone, Copy)]
pub enum Msg {
    /// A die was tapped: pick it, and roll it once it shows picked.
    Pick(usize),
    /// Pick the die before the selected one.
    Previous,
    /// Pick the die after the selected one.
    Next,
    /// Roll the picked die.
    Roll,
}

/// The dice, how many go in a row, and a tapped die waiting to be rolled.
pub struct DiceScreen {
    dice: Dice,
    columns: usize,
    /// A tapped die is picked first and rolled on the next frame, after the
    /// paint that shows it picked.
    roll_pending: bool,
}

impl DiceScreen {
    /// The d20 picked, nothing rolled; the screen's width says how many
    /// dice go in a row.
    pub fn new() -> Self {
        DiceScreen {
            dice: Dice::new(FIRST),
            columns: dice::columns(Renderer::screen_size().width),
            roll_pending: false,
        }
    }
}

impl Screen for DiceScreen {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let caption = Text::new(CAPTION)
            .font(Font::ui_small())
            .padding_edges(Edges::LEADING, MARGIN)
            .padding_edges(Edges::BOTTOM, CAPTION_GAP);
        let grid = DiceGrid::new(self.columns, self.dice.selected(), Msg::Pick)
            .padding_edges(Edges::BOTTOM, RESULT_GAP);
        let panel = RollPanel::new(self.dice.outcome(), Msg::Roll).flexible();
        vstack![0; caption, grid, panel].padding_edges(Edges::TOP, MARGIN)
    }

    fn on_key(&self, key: Key) -> Option<Msg> {
        match key {
            Key::Confirm => Some(Msg::Roll),
            Key::Up | Key::Left => Some(Msg::Previous),
            Key::Down | Key::Right => Some(Msg::Next),
            _ => None,
        }
    }

    fn tick(&self) -> Option<Msg> {
        self.roll_pending.then_some(Msg::Roll)
    }

    fn update(&mut self, message: Msg) {
        self.roll_pending = false;
        match message {
            Msg::Pick(index) => {
                self.dice.select(index);
                self.roll_pending = true;
            }
            Msg::Previous => self.dice.select_previous(),
            Msg::Next => self.dice.select_next(),
            Msg::Roll => self.dice.roll(),
        }
    }
}
