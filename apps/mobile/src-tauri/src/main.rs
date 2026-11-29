//! Phantom entrypoint. The shell runs only with `--features shell`;
//! the default build keeps the pure core testable on any machine.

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
