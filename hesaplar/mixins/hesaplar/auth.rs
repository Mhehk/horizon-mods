// `auth::current()`: the account picked in Hesaplar's menu wins over the
// launcher's; with none picked, the game's own answer is used.
fn hesaplar_auth() -> core::ops::ControlFlow<Option<Arc<AuthSession>>> {
    match hesaplar_override::get() {
        Some(picked) => core::ops::ControlFlow::Break(Some(picked)),
        None => core::ops::ControlFlow::Continue(()),
    }
}
