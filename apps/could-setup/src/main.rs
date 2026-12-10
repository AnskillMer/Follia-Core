mod flow;

#[cfg(target_os = "redox")]
mod native;
#[cfg(target_os = "redox")]
mod system;

fn main() {
    #[cfg(target_os = "redox")]
    if let Err(err) = native::run() {
        eprintln!("Could Setup: {err:#}");
        std::process::exit(1);
    }
    #[cfg(not(target_os = "redox"))]
    {
        eprintln!("Could Setup runs in a Could OS live or first-boot session.");
        std::process::exit(1);
    }
}
