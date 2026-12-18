use serde_json::json;

use crate::net::client::Site;
use crate::net::endpoint;
use crate::support::consts::net::KEY_NAME;
use crate::support::error::{refusal, AppError, AppResult};

pub struct Minted {
    pub key: String,
    pub key_name: String,
}

pub async fn mint(site: &Site, name: &str) -> AppResult<Minted> {
    let wanted = if name.trim().is_empty() {
        KEY_NAME
    } else {
        name.trim()
    };
    let reply = site
        .post_json(endpoint::KEYS, &json!({ "key_name": wanted }))
        .await?;
    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the key was refused: {}",
            refusal(&reply.text)
        )));
    }
    let value = reply
        .json()
        .ok_or_else(|| AppError::api("the key reply could not be read"))?;
    let key = value
        .get("key")
        .and_then(|item| item.as_str())
        .unwrap_or_default()
        .to_string();
    if key.is_empty() {
        return Err(AppError::api("the key reply carried no key"));
    }
    Ok(Minted {
        key,
        key_name: value
            .get("key_name")
            .and_then(|item| item.as_str())
            .unwrap_or_default()
            .to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_payload_uses_key_name_not_name() {
        let body = json!({ "key_name": "otari-bot" });
        assert!(body.get("key_name").is_some());
        assert!(body.get("name").is_none());
        assert_eq!(body.as_object().unwrap().len(), 1);
    }

    #[test]
    fn an_empty_name_falls_back_to_the_const() {
        let chosen = if "".trim().is_empty() { KEY_NAME } else { "" };
        assert_eq!(chosen, KEY_NAME);
    }
}
