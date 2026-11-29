//! Phantom entrypoint. The shell runs only with `--features shell`;
//! the default build keeps the pure core testable on any machine.

// An android build without the shell feature produces a cdylib with
// no exports: every module dead-strips away and the runtime loads an
// empty library. Refuse that state at compile time instead of at
// first launch on a device.
#[cfg(all(target_os = "android", not(feature = "shell")))]
compile_error!("android builds need --features shell");

fn main() {
    #[cfg(feature = "shell")]
    {
        phantom_mobile::shell::run();
        return;
    }
    #[cfg(not(feature = "shell"))]
    {
        println!("phantom-mobile core; run with --features shell to launch the shell");
    }
}
