//! The card for the book being read: its cover, title, author and how far
//! it is read. A tap, or Confirm, opens it.

use xpui::prelude::*;
use xpui::{Alignment, Alignment2D, Canvas, Edges, Font, Pen, Rect};

use crate::model::CurrentBook;
use crate::views::BookCover;
use crate::views::sizes::{CARD_RADIUS, PAD};

/// Between the cover and the words.
const COVER_GAP: i32 = 16;
/// Between the author and the progress bar.
const PROGRESS_GAP: i32 = 8;

/// "Continue reading", with the book's cover on the left. Its cover grows
/// into the height it is offered, up to [`COVER_MAX`](crate::model::COVER_MAX), and the card with
/// it; without a cover the card is as tall as its words.
pub struct BookCard<'a, M> {
    pub book: &'a CurrentBook,
    pub open: M,
}

impl<M: Clone + 'static> View<M> for BookCard<'_, M> {
    fn body(self) -> impl View<M> {
        let book = self.book;
        let small = Font::ui_small();
        let progress = book
            .percent
            .map(|percent| ReadingProgress { percent }.padding_edges(Edges::TOP, PROGRESS_GAP));
        let words = VStack::new(0)
            .push(Text::new("Continue reading").font(small))
            .push(Text::new(book.title.as_str()).bold())
            .push(Text::new(book.author.as_str()).font(small))
            .push(progress);
        let cover = book.cover.map(|shape| BookCover {
            path: &book.path,
            shape,
        });
        HStack::new(COVER_GAP)
            .align(Alignment::Center)
            .push(cover)
            .push(words.flexible())
            .padding(PAD)
            .frame(NATURAL.max_width(INFINITY).alignment(Alignment2D::LEADING))
            .background(Shape::Rounded(CARD_RADIUS), Paint::Stroke(2, Ink::Black))
            .on_tap(self.open)
            .focus_ring()
            .shape(Shape::Rounded(CARD_RADIUS))
    }
}

/// The least height the card needs: its words, with the progress bar, in
/// its padding. A page keeps this much room for it, and the cover grows
/// into whatever is more.
pub fn book_card_least() -> i32 {
    let (small, body) = (Font::ui_small().line_height(), Font::ui().line_height());
    // "Continue reading", the title, the author, then the bar and its figure.
    let progress = PROGRESS_GAP + BAR.max(small);
    small + body + small + progress + 2 * PAD
}

/// How far the book is read: a rounded bar, black over light grey, then its
/// percentage.
struct ReadingProgress {
    percent: u32,
}

/// The bar's height.
const BAR: i32 = 10;

impl<M: 'static> View<M> for ReadingProgress {
    fn body(self) -> impl View<M> {
        let percent = self.percent as i32;
        let bar = Canvas::new(move |pen: &Pen, bounds: Rect| {
            pen.fill(bounds, Shape::Capsule, Ink::LightGrey);
            if percent > 0 {
                let read = (bounds.width() * percent / 100).max(BAR);
                let read = Rect::new(bounds.x(), bounds.y(), read, bounds.height());
                pen.fill(read, Shape::Capsule, Ink::Black);
            }
        });
        let figure = Text::new(xpui::join!(self.percent, "%")).font(Font::ui_small());
        hstack![10; bar.frame(NATURAL.height(BAR)).flexible(), figure].align(Alignment::Center)
    }
}
