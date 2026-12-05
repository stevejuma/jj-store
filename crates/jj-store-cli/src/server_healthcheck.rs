use jj_store_jj::operation_stores::AuthorityResult;
use jj_store_server::config::{Access, Config};
use reqwest::header::{CONTENT_TYPE, HOST, ORIGIN};
use std::{net::SocketAddr, time::Duration};
use url::{Position, Url};

const MAX_BOOTSTRAP_BYTES: usize = 1024 * 1024;

pub async fn check(config: &Config) -> AuthorityResult<()> {
    if !config.reverse_proxy || !matches!(config.access, Access::Authenticated { .. }) {
        return Err("container healthcheck requires authenticated reverse-proxy serving".into());
    }
    probe(config.bind, &config.public_url).await
}

async fn probe(bind: SocketAddr, public_url: &str) -> AuthorityResult<()> {
    let public = Url::parse(public_url).map_err(|_| "healthcheck public URL is invalid")?;
    let authority = &public[Position::BeforeHost..Position::AfterPort];
    let origin = public.origin().ascii_serialization();
    let loopback = match bind {
        SocketAddr::V4(address) => {
            SocketAddr::new(std::net::Ipv4Addr::LOCALHOST.into(), address.port())
        }
        SocketAddr::V6(address) => {
            SocketAddr::new(std::net::Ipv6Addr::LOCALHOST.into(), address.port())
        }
    };
    let endpoint = format!("http://{loopback}/v1/bootstrap");
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(4))
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .build()
        .map_err(|_| "healthcheck client unavailable")?;
    let mut response = client
        .get(endpoint)
        .header(HOST, authority)
        .header(ORIGIN, origin)
        .header("x-jj-store-protocol", "1")
        .send()
        .await
        .map_err(|_| "hosted listener unavailable")?;
    if response.status() != reqwest::StatusCode::OK
        || !response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("application/json"))
        || response
            .content_length()
            .is_some_and(|length| length > MAX_BOOTSTRAP_BYTES as u64)
    {
        return Err("hosted listener readiness rejected".into());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "hosted listener readiness unavailable")?
    {
        if body.len().saturating_add(chunk.len()) > MAX_BOOTSTRAP_BYTES {
            return Err("hosted listener readiness exceeded its response bound".into());
        }
        body.extend_from_slice(&chunk);
    }
    let value: serde_json::Value =
        serde_json::from_slice(&body).map_err(|_| "hosted listener readiness is invalid")?;
    if value["version"] != 1
        || value["access_mode"] != "authenticated"
        || value["storage"]["ready"] != true
    {
        return Err("hosted listener storage is not ready".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, http::HeaderMap, routing::get};

    async fn listener(ready: bool) -> SocketAddr {
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = socket.local_addr().unwrap();
        let app = Router::new().route(
            "/v1/bootstrap",
            get(move |headers: HeaderMap| async move {
                assert_eq!(headers[HOST], "jj.ju.ma");
                assert_eq!(headers[ORIGIN], "https://jj.ju.ma");
                assert_eq!(headers["x-jj-store-protocol"], "1");
                axum::Json(serde_json::json!({
                    "version": 1,
                    "access_mode": "authenticated",
                    "storage": { "ready": ready }
                }))
            }),
        );
        tokio::spawn(async move { axum::serve(socket, app).await.unwrap() });
        address
    }

    #[tokio::test]
    async fn hosted_probe_requires_admitted_bootstrap_and_ready_storage() {
        assert!(
            probe(listener(true).await, "https://jj.ju.ma/")
                .await
                .is_ok()
        );
        assert!(
            probe(listener(false).await, "https://jj.ju.ma/")
                .await
                .is_err()
        );
    }
}
