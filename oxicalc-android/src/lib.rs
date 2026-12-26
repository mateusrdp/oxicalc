//! Starts OxiCalc on Android. Everything else is in `oxicalc-app`.

/// Called by the system's `NativeActivity`, again each time the app is reopened.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    use slint::android::android_activity::WindowManagerFlags;

    // The keypad types everything, so the window does without an input method. With one,
    // the text of an attached keyboard arrives as an edit of the input line, past the key
    // handling, even while a panel is open.
    app.set_window_flags(
        WindowManagerFlags::ALT_FOCUSABLE_IM,
        WindowManagerFlags::empty(),
    );
    let state_dir = app.internal_data_path();
    slint::android::init(app).expect("Slint starts once per activity");
    oxicalc_app::run(state_dir).expect("the window can be shown");
}
