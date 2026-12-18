use crate::support::cfg::loader::Setup;
use crate::support::error::AppResult;
use crate::support::log::format::{lg, ly};

pub async fn run(setup: &Setup) -> AppResult<()> {
    let proxy = setup.proxy_for(0);
    if let Some(proxy) = proxy {
        ly(&format!("Using proxy {}", proxy.masked()));
    }

    let status = crate::gauge::probe::guest_status(proxy).await?;
    if status == 401 || status == 422 {
        lg("The auth endpoint answered as expected for a guest");
    } else {
        ly(&format!(
            "The auth endpoint answered with status {}",
            status
        ));
    }

    Ok(())
}
