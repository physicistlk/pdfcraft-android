//! Counting the windows of this app in the process, and why the preferences are written as it runs.
//!
//! # Why the preferences are not written only on the way out
//!
//! The desktop shells write their preferences from `eframe::App::on_exit`, which eframe calls when
//! the event loop ends. **Android never gives that ending.** An app is swiped away from Recents
//! and the process is killed where it stands; a low-memory kill looks the same; and winit's
//! Android backend does not even forward the activity's `onDestroy` (its
//! `src/platform_impl/android/mod.rs` logs `TODO: forward onDestroy notification to application`
//! and carries on). So the shell calls `PdfCraftApp::flush_settings` on a timer and when the
//! window loses focus; the app's own settings store (`crate::settings`) does the atomic write.
//!
//! # The window count
//!
//! A second window is a second `android_main` on its own thread (a second Activity), so this
//! counts loops rather than apps: the shell registers one at the start and drops it when its loop
//! ends. It is what tells a window whether ending it should end the *process* (the last window) or
//! just itself.

use std::sync::atomic::{AtomicUsize, Ordering};

/// How many windows of this app are running in this process.
static WINDOWS: AtomicUsize = AtomicUsize::new(0);

/// The number of windows this process has running, including the calling one.
///
/// Not every shell has a quit path to ask (`GridCraft` ends its process directly), so this is
/// allowed to go uncalled there.
#[allow(dead_code)]
pub fn windows() -> usize {
    WINDOWS.load(Ordering::Relaxed)
}

/// Count a window: the returned guard *is* the registration, and dropping it (when `android_main`
/// returns) uncounts it.
pub fn counted_window() -> Window {
    WINDOWS.fetch_add(1, Ordering::Relaxed);
    Window
}

/// One running window; see [`counted_window`].
pub struct Window;

impl Drop for Window {
    fn drop(&mut self) {
        WINDOWS.fetch_sub(1, Ordering::Relaxed);
    }
}
