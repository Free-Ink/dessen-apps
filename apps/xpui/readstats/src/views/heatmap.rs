//! The heatmap: a square per day, a column per week, shaded by how long
//! the day's reading was.

use xpui::prelude::*;
use xpui::{Canvas, Font, Pen, Rect, Size};

use crate::model::LATER;
use crate::model::heatmap::{heat_cell, heat_fit, heat_heights, heat_rows, heat_spacing};
use crate::views::Card;

/// "Last N weeks": a column per week, newest on the right and Sunday on
/// top, each day's level as a shade, with the four shades in a legend
/// beside the caption. Offered less height than its rows need, the
/// squares get smaller, down to 6 pixels, and the grid stays centred.
pub struct HeatmapCard<'a> {
    /// The weeks shown, each day's level from 0 to 3 or `LATER`.
    pub weeks: &'a [[u8; 7]],
}

impl<M: 'static> View<M> for HeatmapCard<'_> {
    fn body(self) -> impl View<M> {
        let small_line = Font::ui_small().line_height();
        let (cell, spacing) = heat_cell(small_line);
        let pitch = cell + spacing;
        let weeks = self.weeks;
        let days = Canvas::new(move |pen: &Pen, bounds: Rect| {
            let side = heat_fit(bounds.height(), small_line);
            let gap = heat_spacing(side);
            let step = side + gap;
            // The grid centred in the box.
            let left = bounds.x() + (bounds.width() - weeks.len() as i32 * step + gap) / 2;
            let top = bounds.y() + (bounds.height() - heat_rows(side)) / 2;
            for (week, levels) in weeks.iter().enumerate() {
                for (day, &level) in levels.iter().enumerate() {
                    if level == LATER {
                        continue;
                    }
                    let x = left + week as i32 * step;
                    let y = top + day as i32 * step;
                    shade(pen, Rect::new(x, y, side, side), level);
                }
            }
        })
        .sized(move |offered: Size| {
            // The rows' height, or less when that is all there is.
            let (least, most) = heat_heights(small_line);
            Size::new(offered.width, offered.height.clamp(least, most))
        });
        let legend = Canvas::new(move |pen: &Pen, bounds: Rect| {
            for level in 0..4 {
                let x = bounds.x() + i32::from(level) * pitch;
                shade(pen, Rect::new(x, bounds.y(), cell, cell), level);
            }
        });
        let caption = xpui::join!("Last ", weeks.len(), " weeks");
        Card::new(caption, days.flexible())
            .accessory(legend.frame(NATURAL.width(4 * pitch - spacing).height(cell)))
    }
}

/// One day's square: a black outline for no reading, then filled light
/// grey, dark grey and black as the reading grows.
fn shade(pen: &Pen, square: Rect, level: u8) {
    match level {
        0 => pen.stroke(square, Shape::Rect, 1, Ink::Black),
        1 => pen.fill(square, Shape::Rect, Ink::LightGrey),
        2 => pen.fill(square, Shape::Rect, Ink::Grey),
        _ => pen.fill(square, Shape::Rect, Ink::Black),
    }
}
