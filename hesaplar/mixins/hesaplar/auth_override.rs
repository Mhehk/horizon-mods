// Hesaplar (mihehk): the account picked in the account menu. `auth::current()`
// returns it instead of the one the game started with (see auth.rs helper).
use std::sync::{Arc, Mutex};

static PICKED: Mutex<Option<Arc<super::AuthSession>>> = Mutex::new(None);

/// Plays as `session` from now on (the next server joined uses it).
pub fn set(session: super::AuthSession) {
    *PICKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(session));
}

/// The account picked in the menu, if any.
pub fn get() -> Option<Arc<super::AuthSession>> {
    PICKED.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
