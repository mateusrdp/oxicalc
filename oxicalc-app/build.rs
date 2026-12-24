fn main() {
    // The UI tests find elements by accessible label, which needs debug
    // metadata. Release builds leave it out.
    let testable = std::env::var("PROFILE").is_ok_and(|profile| profile == "debug");
    let config = slint_build::CompilerConfiguration::new().with_debug_info(testable);
    slint_build::compile_with_config("ui/app.slint", config).expect("failed to compile the UI");
}
