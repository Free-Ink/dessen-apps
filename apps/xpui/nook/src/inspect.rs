//! What nook reports of itself for the screen tests, `dsn test` (the
//! `inspect` feature): its bookcase as one grid, read by the scenarios'
//! checks. Test builds only.

use alloc::string::String;

use crate::board::{Board, Content};

/// The cubbies, a row at a time from the top, rows apart by `/`: `.` empty,
/// `B` a book, `P` a plant, `!` a plant touching another, `x` crossed out.
pub fn cells(board: &Board) -> String {
    let mut out = String::new();
    for cell in 0..board.side * board.side {
        if cell > 0 && cell % board.side == 0 {
            out.push('/');
        }
        out.push(match board.content(cell) {
            Content::Empty => '.',
            Content::Book => 'B',
            Content::Plant if board.crowded(cell) => '!',
            Content::Plant => 'P',
            Content::Mark => 'x',
        });
    }
    out
}

/// The numbers along one side, in order, and how each lane stands against its
/// number (`short`, `met` or `over`): "2,0,1" and "short,met,met".
pub fn lanes(numbers: &[u8], have: impl Fn(usize) -> u8) -> (String, String) {
    let (mut values, mut states) = (String::new(), String::new());
    for (lane, &want) in numbers.iter().enumerate() {
        if lane > 0 {
            values.push(',');
            states.push(',');
        }
        values.push_str(&kit::join!(u32::from(want)));
        states.push_str(match have(lane).cmp(&want) {
            core::cmp::Ordering::Less => "short",
            core::cmp::Ordering::Equal => "met",
            core::cmp::Ordering::Greater => "over",
        });
    }
    (values, states)
}
