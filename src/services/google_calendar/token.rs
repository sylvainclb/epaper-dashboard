pub fn save_refresh_token(
    token: &str,
    path: impl AsRef<std::path::Path>,
) -> anyhow::Result<()> {
    std::fs::write(path, token)?;
    Ok(())
}