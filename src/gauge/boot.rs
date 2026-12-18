use crate::support::consts::net::{BASE_URL, SITE_ORIGIN};
use crate::support::error::{AppError, AppResult};

pub async fn boot(proxy: Option<&crate::net::proxy::Proxy>) -> AppResult<()> {
    if !BASE_URL.starts_with("https://") {
        return Err(AppError::config("the base url is not secure"));
    }
    if !SITE_ORIGIN.starts_with("https://") {
        return Err(AppError::config("the site origin is not secure"));
    }
    let site = crate::net::client::Site::open(BASE_URL, proxy)?;
    let reply = site.get("/models").await?;
    if reply.status == 0 {
        return Err(AppError::network("the host did not answer at all"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_url_is_the_working_host() {
        assert!(BASE_URL.starts_with("https://otari.ai/api/v1"));
    }

    #[test]
    fn the_api_subdomain_is_never_used() {
        assert!(!BASE_URL.contains("api.otari.ai"));
        assert!(!SITE_ORIGIN.contains("api.otari.ai"));
    }
}
