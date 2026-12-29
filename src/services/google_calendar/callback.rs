use tiny_http::Server;
use tiny_http::ListenAddr;

pub fn start_server() -> anyhow::Result<(Server, ListenAddr)> {
    let server = Server::http("127.0.0.1:0")
        .map_err(|e| anyhow::anyhow!("{}", e))?;
    let address = server.server_addr();

    Ok((server, address))
}

pub fn wait_for_callback(server: &Server) -> anyhow::Result<(String, String)>{
    let request = server.recv()?;
    let callback_url = format!("http://localhost{}", request.url());
    let parsed_url = oauth2::url::Url::parse(&callback_url)?;
    request.respond(
        tiny_http::Response::from_string("Authentification reçue. Vous pouvez fermer cette fenêtre.")
    )?;
    let code = get_query_param(&parsed_url, "code")?;       
    let state = get_query_param(&parsed_url, "state")?;
    Ok((code, state))
}

fn get_query_param(url: &oauth2::url::Url, param: &str) -> anyhow::Result<String> {
    let value_from_key = url.query_pairs()
        .find(|(key, _)| key == param)
        .map(|(_, value)| value.to_string())
        .ok_or_else(|| anyhow::anyhow!("{} non trouvé dans l'URL", param))?;
        Ok(value_from_key)
}