fn main() {
    // The headless UI tests (ui_tests.rs) drive real pointer clicks through
    // i-slint-backend-testing's ElementHandle API, which matches elements by
    // id and therefore needs the debug info the Slint compiler emits when
    // `SLINT_EMIT_DEBUG_INFO` is set at build time. Debug builds only — the
    // generated-code metadata is test scaffolding, not shipped behavior.
    // `set_var` is `unsafe` in edition 2024; a build script runs before any
    // threads exist, so the process-wide env write is safe here.
    if std::env::var("PROFILE").unwrap_or_default() == "debug" {
        unsafe {
            std::env::set_var("SLINT_EMIT_DEBUG_INFO", "1");
        }
    }
    slint_build::compile("ui/app.slint").expect("failed to compile ui/app.slint");
}
