use std::cell::{
    Cell,
    RefCell,
};
use std::panic::AssertUnwindSafe;
use std::sync::Once;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

use crate::*;

/// Validated: a result outside the domain panics.
#[typekin::integral(
    without = konst,
    domain = ..=100,
    friend = Make for u16,
    overlay = core_overflow,
)]
pub(crate) struct Percent(u8);

/// Unvalidated: only Rust's arithmetic and the primitive's functions
/// panic.
#[typekin::integral(without = konst)]
pub(crate) struct Count(u8);

/// Text: its checked mutations panic in the `String` method on an invalid
/// index.
#[typekin::text]
pub(crate) struct Word(String);

/// A `Word` holding `é`, whose byte 1 is inside a character.
pub(crate) fn accented_word() -> Word {
    return Word::try_make(String::from("é")).unwrap();
}

thread_local! {
    /// Whether this thread's panic is the one `panic_location` captures.
    static CAPTURING: Cell<bool> = const { Cell::new(false) };
    /// Where that panic was reported.
    static LOCATION: RefCell<Option<(String, u32)>> =
        const { RefCell::new(None) };
}

/// How many panics the dispatcher handed to the previous hook.
static DELEGATED: AtomicUsize = AtomicUsize::new(0);

/// Installs, once per process, the hook that captures the panic of a
/// thread inside `panic_location` and hands every other panic to the hook
/// installed before it.
fn install_dispatcher() {
    static INSTALLED: Once = Once::new();
    INSTALLED.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if CAPTURING.get() {
                let location =
                    info.location().map(|it| (it.file().to_owned(), it.line()));
                LOCATION.set(location);
                return;
            }
            DELEGATED.fetch_add(1, Ordering::SeqCst);
            previous(info);
        }));
    });
}

/// The number of panics handed to the previous hook so far, by any thread.
pub(crate) fn delegated_panics() -> usize {
    return DELEGATED.load(Ordering::SeqCst);
}

/// Clears this thread's capture request and result, also on unwind.
struct CaptureGuard;

impl Drop for CaptureGuard {
    fn drop(&mut self) {
        CAPTURING.set(false);
        LOCATION.set(None);
    }
}

/// The file and line that the panic of `operation` reports. `operation`
/// runs exactly once.
pub(crate) fn panic_location<T>(
    operation: impl FnOnce() -> T
) -> (String, u32) {
    install_dispatcher();
    let _guard = CaptureGuard;
    LOCATION.set(None);
    CAPTURING.set(true);
    let result = std::panic::catch_unwind(AssertUnwindSafe(operation));
    CAPTURING.set(false);

    assert!(result.is_err(), "the operation did not panic");
    return LOCATION.take().expect("the panic reported no location");
}
