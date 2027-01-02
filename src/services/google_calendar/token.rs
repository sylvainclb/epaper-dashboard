pub fn save_refresh_token(token: &str, path: impl AsRef<std::path::Path>) -> anyhow::Result<()> {
    let path = path.as_ref();

    if token.trim().is_empty() {
        anyhow::bail!("Refresh token is empty");
    }

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    std::fs::write(path, token.trim())?;

    Ok(())
}

pub fn load_refresh_token(path: impl AsRef<std::path::Path>) -> anyhow::Result<String> {
    let token = std::fs::read_to_string(path)?;
    Ok(token.trim().to_string())
}
