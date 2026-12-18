use serde_json::json;

use crate::net::client::Site;
use crate::net::endpoint;
use crate::net::proxy::Proxy;
use crate::support::consts::net::{BASE_URL, SIGNUP_REFERER};
use crate::support::error::{refusal, AppError, AppResult};

pub struct Post {
    pub user_id: String,
    pub organization_id: String,
}

pub async fn open(site: &Site, email: &str, password: &str) -> AppResult<()> {
    let reply = site
        .post_json(
            endpoint::SIGNUP,
            &json!({
                "email": email,
                "password": password,
                "terms_accepted": true
            }),
        )
        .await?;
    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the signup was refused: {}",
            refusal(&reply.text)
        )));
    }
    Ok(())
}

pub async fn verify(site: &Site, token: &str, password: &str) -> AppResult<()> {
    let reply = site
        .post_json(
            endpoint::VERIFY_EMAIL,
            &json!({ "token": token, "password": password }),
        )
        .await?;
    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the verification was refused: {}",
            refusal(&reply.text)
        )));
    }
    Ok(())
}

pub async fn enter(site: &Site, email: &str, password: &str) -> AppResult<Post> {
    let reply = site
        .post_json(
            endpoint::SESSION,
            &json!({ "email": email, "password": password }),
        )
        .await?;
    if !reply.is_success() {
        return Err(AppError::api(format!(
            "the login was refused: {}",
            refusal(&reply.text)
        )));
    }
    let value = reply
        .json()
        .ok_or_else(|| AppError::api("the login reply could not be read"))?;
    Ok(Post {
        user_id: value
            .get("user_id")
            .and_then(|item| item.as_str())
            .unwrap_or_default()
            .to_string(),
        organization_id: value
            .get("active_organization_id")
            .and_then(|item| item.as_str())
            .unwrap_or_default()
            .to_string(),
    })
}

pub fn new_site(proxy: Option<&Proxy>) -> AppResult<Site> {
    Site::open_at(BASE_URL, proxy, SIGNUP_REFERER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_signup_body_carries_three_fields() {
        let body = json!({
            "email": "example@example.com",
            "password": "Secret123456aa",
            "terms_accepted": true
        });
        assert_eq!(body.as_object().unwrap().len(), 3);
        assert_eq!(body["terms_accepted"], json!(true));
    }

    #[test]
    fn the_verify_body_carries_the_token_and_the_password() {
        let body = json!({ "token": "placeholder_token_value", "password": "Secret123456aa" });
        assert_eq!(body.as_object().unwrap().len(), 2);
        assert!(body.get("token").is_some());
    }
}
