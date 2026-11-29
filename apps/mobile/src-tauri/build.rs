fn main() {
    // The tauri glue only runs when the shell feature is enabled; the
    // pure core (default build) never touches platform glue.
    if std::env::var_os("CARGO_FEATURE_SHELL").is_some() {
        tauri_build::build();
    }
}
