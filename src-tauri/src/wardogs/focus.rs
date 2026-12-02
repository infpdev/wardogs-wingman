use std::sync::atomic::{AtomicBool, Ordering};

static GAME_FOCUSED: AtomicBool = AtomicBool::new(false);

pub fn is_game_focused() -> bool {
    GAME_FOCUSED.load(Ordering::Relaxed)
}

pub fn set_game_focused(focused: bool) {
    GAME_FOCUSED.store(focused, Ordering::Relaxed);
}
