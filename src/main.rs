mod app;
mod config;
mod constants;
mod localization;
mod models;
mod services;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let command = args.get(1).map(String::as_str);

    match command {
        Some("--init") => app::init().await?,
        None => app::run().await?,
        Some(other) => anyhow::bail!("Unknown argument: {}", other),
    }

    Ok(())
}
