fn main() {
    #[cfg(not(target_os = "android"))]
    {
        if let Err(err) = shkmcode::run_desktop() {
            eprintln!("ShkmCode failed to start: {err}");
            std::process::exit(1);
        }
    }
}
