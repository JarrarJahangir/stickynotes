//! Keeps a saved note position on a screen that still exists.

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

/// How much of a note's top edge must be on screen for it to be reachable.
const GRAB: i32 = 40;

fn overlap(a: i32, a_len: u32, b: i32, b_len: u32) -> i32 {
    (a.saturating_add(a_len as i32)).min(b.saturating_add(b_len as i32)) - a.max(b)
}

/// Where to put `note`. The first screen is the primary one.
pub fn place(note: Rect, screens: &[Rect]) -> (i32, i32) {
    let reachable = screens.iter().any(|s| {
        overlap(note.x, note.w, s.x, s.w) >= GRAB && overlap(note.y, GRAB as u32, s.y, s.h) >= GRAB
    });
    match screens.first() {
        Some(primary) if !reachable => (primary.x + GRAB, primary.y + GRAB),
        _ => (note.x, note.y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: Rect = Rect { x: 0, y: 0, w: 1920, h: 1080 };
    const LEFT: Rect = Rect { x: -1280, y: 0, w: 1280, h: 1024 };

    fn note(x: i32, y: i32) -> Rect {
        Rect { x, y, w: 280, h: 300 }
    }

    #[test]
    fn note_on_missing_screen_moves_to_primary() {
        assert_eq!(place(note(2500, 100), &[MAIN]), (40, 40));
        assert_eq!(place(note(100, 100), &[MAIN]), (100, 100));
    }

    #[test]
    fn note_on_a_screen_left_of_the_primary_stays() {
        assert_eq!(place(note(-900, 50), &[MAIN, LEFT]), (-900, 50));
    }

    #[test]
    fn note_with_its_top_edge_off_screen_is_brought_back() {
        assert_eq!(place(note(100, -200), &[MAIN]), (40, 40));
    }

    #[test]
    fn unknown_screens_leave_the_note_alone() {
        assert_eq!(place(note(5, 6), &[]), (5, 6));
    }
}
