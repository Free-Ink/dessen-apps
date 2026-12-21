//! The box every statistic sits in: a rounded outline, a small caption at
//! its top left, and what it shows under the caption.

use alloc::borrow::Cow;
use xpui::prelude::*;
use xpui::{Alignment, Alignment2D, Description, Font};

use crate::views::sizes::{CARD_RADIUS, PAD};

/// Between the caption and what the card shows.
const CAPTION_GAP: i32 = 6;

/// `content` under `caption`, in a box with rounded corners; `accessory`,
/// when given, ends the caption's row on the right (the heatmap's legend).
pub struct Card<'a, M> {
    caption: Cow<'a, str>,
    content: AnyView<'a, M>,
    accessory: Option<AnyView<'a, M>>,
}

impl<'a, M: 'static> Card<'a, M> {
    pub fn new(caption: impl Into<Cow<'a, str>>, content: impl View<M> + 'a) -> Self {
        Card {
            caption: caption.into(),
            content: content.boxed(),
            accessory: None,
        }
    }

    /// `view` on the right of the caption's row.
    pub fn accessory(mut self, view: impl View<M> + 'a) -> Self {
        self.accessory = Some(view.boxed());
        self
    }
}

impl<M: 'static> View<M> for Card<'_, M> {
    fn body(self) -> impl View<M> {
        // Reported for the screen tests by its caption: `card "Most read"`.
        let report = Description::new("card", &self.caption);
        // The caption takes what the accessory leaves, and a long one is
        // cut short there: measured alone, it would take the whole row and
        // push the accessory, or the gap, past the card.
        let caption = Text::new(self.caption)
            .font(Font::ui_small())
            .frame(NATURAL.max_width(INFINITY).alignment(Alignment2D::LEADING));
        let head = HStack::new(PAD)
            .align(Alignment::Center)
            .push(caption)
            .push(self.accessory);
        let inside = Insets {
            top: PAD / 2,
            right: PAD,
            bottom: PAD,
            left: PAD,
        };
        VStack::new(CAPTION_GAP)
            .push(head)
            .push(self.content)
            .padding(inside)
            // Exactly as wide as offered, never wider: a grid's tiles and a
            // page's cards keep to their column and the margin, whatever
            // their words.
            .frame(
                NATURAL
                    .min_width(0)
                    .max_width(INFINITY)
                    .alignment(Alignment2D::TOP_LEADING),
            )
            .background(Shape::Rounded(CARD_RADIUS), Paint::Stroke(1, Ink::Black))
            .describe(report)
    }
}
