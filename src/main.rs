#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let command = args.get(1).map(String::as_str);

    match command {
        Some("--init") => epaper_dashboard::app::init().await?,
        None => epaper_dashboard::app::run().await?,
        Some(other) => anyhow::bail!("Unknown argument: {}", other),
    }

    Ok(())
}
