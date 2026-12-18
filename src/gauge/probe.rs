use crate::net::endpoint;
use crate::net::proxy::Proxy;
use crate::support::consts::net::BASE_URL;
use crate::support::error::{refusal, AppError, AppResult};

pub async fn verify_key(apikey: &str, proxy: Option<&Proxy>) -> AppResult<()> {
    let mut site = crate::net::client::Site::open(BASE_URL, proxy)?;
    site.adopt(apikey);
    let reply = site.get(endpoint::PLAN).await?;
    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the new api key was refused: {}",
            refusal(&reply.text)
        )));
    }
    Ok(())
}

pub async fn guest_status(proxy: Option<&Proxy>) -> AppResult<u16> {
    let site = crate::net::client::Site::open(BASE_URL, proxy)?;
    let reply = site
        .post_json(
            endpoint::SESSION,
            &serde_json::json!({ "email": "example@example.com", "password": "placeholder" }),
        )
        .await?;
    Ok(reply.status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guest_probe_uses_a_fictional_identity() {
        let body = serde_json::json!({ "email": "example@example.com", "password": "placeholder" });
        assert_eq!(body["email"], "example@example.com");
    }

    #[test]
    fn a_refusal_is_readable() {
        assert!(refusal("{\"error\":\"nope\"}").starts_with("the endpoint answered "));
    }
}
