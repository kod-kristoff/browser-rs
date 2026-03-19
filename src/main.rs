use env_logger::Env;

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("trace")).init();
    if let Err(err) = run() {
        log::error!("{err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), anyhow::Error> {
    log::trace!("run!");
    Ok(())
}
