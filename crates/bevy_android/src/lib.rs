//! Provides Android functionality for Bevy Engine.

#[cfg(target_os = "android")]
pub use android_activity;

/// Retains the Activity currently owning the native UI loop.
#[cfg(target_os = "android")]
pub static ANDROID_APP: AndroidAppSlot = AndroidAppSlot(std::sync::Mutex::new(None));

/// Owns the current Activity independently of the process runtime.
#[cfg(target_os = "android")]
pub struct AndroidAppSlot(std::sync::Mutex<Option<android_activity::AndroidApp>>);

#[cfg(target_os = "android")]
impl AndroidAppSlot {
    /// Returns the Activity attached to the UI loop.
    pub fn get(&self) -> Option<android_activity::AndroidApp> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    /// Attaches the Activity starting the UI loop.
    pub fn set(&self, app: android_activity::AndroidApp) {
        *self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(app);
    }

    /// Releases the exiting Activity without clearing a newer UI attachment.
    pub fn clear(&self, app: &android_activity::AndroidApp) {
        let mut current = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if current.as_ref().is_some_and(|current| current.activity_as_ptr() == app.activity_as_ptr()) {
            *current = None;
        }
    }
}
