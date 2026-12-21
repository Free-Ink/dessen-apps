//! "Most read": the books read longest, each with a bar for its share.

use xpui::prelude::*;
use xpui::{Alignment2D, Canvas, Font, Pen, Rect};

use crate::model::{ReadBook, Share};
use crate::views::Card;

/// The space between a book's title and its bar, and between books.
const BAR_GAP: i32 = 4;
const ROW_GAP: i32 = 10;
const BAR_HEIGHT: i32 = 6;

/// The books read most, most first, each bar measured against the first.
pub struct MostReadCard<'a> {
    pub books: &'a [ReadBook],
}

impl<M: 'static> View<M> for MostReadCard<'_> {
    fn body(self) -> impl View<M> {
        let rows = self.books.iter().map(|book| BookShare {
            title: &book.title,
            time: &book.time,
            share: book.share,
        });
        Card::new("Most read", VStack::new(ROW_GAP).extend(rows))
    }
}

/// One book's row: its title and time, then its share of the longest.
struct BookShare<'a> {
    title: &'a str,
    time: &'a str,
    share: Share,
}

impl<M: 'static> View<M> for BookShare<'_> {
    fn body(self) -> impl View<M> {
        let share = self.share;
        let bar = Canvas::new(move |pen: &Pen, bounds: Rect| {
            pen.fill(bounds, Shape::Rect, Ink::LightGrey);
            // 2 pixels at least, so every book shows.
            let width = share.of(bounds.width()).clamp(2, bounds.width().max(2));
            let bar = Rect::new(bounds.x(), bounds.y(), width, bounds.height());
            pen.fill(bar, Shape::Rect, Ink::Black);
        });
        // The title takes what the time leaves, and a long one is cut short
        // there, so the time keeps to the card.
        let title = Text::new(self.title)
            .frame(NATURAL.max_width(INFINITY).alignment(Alignment2D::LEADING));
        let time = Text::new(self.time).font(Font::ui_small());
        vstack![BAR_GAP;
            hstack![8; title, time],
            bar.frame(NATURAL.height(BAR_HEIGHT)),
        ]
    }
}
