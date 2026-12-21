//! Four figures in cards: the summary on top, the totals at the end.

use xpui::prelude::*;
use xpui::{Alignment2D, Font, Grid, ViewThatFits};

use crate::model::Tile;
use crate::views::Card;
use crate::views::sizes::GAP;

/// Four [`FigureTile`]s, in one row when `wide`, else two rows of two.
pub struct TileGrid<'a> {
    pub tiles: &'a [Tile; 4],
    pub wide: bool,
}

impl<M: 'static> View<M> for TileGrid<'_> {
    fn body(self) -> impl View<M> {
        let tiles = self.tiles;
        let columns = if self.wide { 4 } else { 2 };
        Grid::new(columns, tiles.len(), move |cell| {
            let (caption, figure) = &tiles[cell.index];
            FigureTile {
                caption,
                figure: figure.as_str(),
            }
        })
        .spacing(GAP, GAP)
    }
}

/// A caption and its figure, large and bold: in the title font when it
/// fits, else in the body font, on a line as tall as the title font's so
/// a row of tiles lines up.
struct FigureTile<'a> {
    caption: &'a str,
    figure: &'a str,
}

impl<M: 'static> View<M> for FigureTile<'_> {
    fn body(self) -> impl View<M> {
        let large = Font::title().bold();
        let figure = ViewThatFits::new(
            Text::new(self.figure).font(large),
            Text::new(self.figure).font(Font::ui().bold()),
        )
        .frame(
            NATURAL
                .height(large.line_height())
                .alignment(Alignment2D::LEADING),
        );
        Card::new(self.caption, figure)
    }
}
