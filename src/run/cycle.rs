use std::time::Duration;

use crate::hatch::jar::session::Session;
use crate::support::cfg::loader::Setup;
use crate::support::consts::app::STEP_RETRY_MILLIS;
use crate::support::error::{AppError, AppResult};
use crate::support::log::format::{clean_text, countdown, gap, lg, lr, ly, mask_email, mask_key};

pub async fn run(setup: &Setup) -> AppResult<()> {
    let mut attempt = 0usize;

    loop {
        ly(&format!("Starting automation cycle number {}", attempt + 1));
        report(&once(setup, attempt).await, attempt + 1);
        attempt += 1;
        gap();
        countdown(setup.config.sleep_seconds(), "Next cycle starts in").await;
    }
}

pub async fn batch(setup: &Setup, target: usize) -> AppResult<()> {
    let target = target.max(1);
    let mut made = 0usize;
    let mut attempt = 0usize;

    while made < target {
        ly(&format!("Starting automation cycle number {}", attempt + 1));
        match once(setup, attempt).await {
            Ok(()) => {
                made += 1;
                lg(&format!(
                    "Cycle {} minted key {} of the batch target {}",
                    attempt + 1,
                    made,
                    target
                ));
            }
            Err(err) => {
                lr(&format!(
                    "Cycle {} stopped after {} keys with {}",
                    attempt + 1,
                    made,
                    clean_text(&err.to_string(), "an unknown reason")
                ));
                tokio::time::sleep(Duration::from_millis(STEP_RETRY_MILLIS)).await;
            }
        }
        attempt += 1;
        if made < target {
            gap();
        }
    }

    lg(&format!("The batch target of {} keys was reached", target));
    Ok(())
}

pub fn target_from(value: Option<&String>) -> AppResult<usize> {
    let raw = match value {
        Some(raw) => raw.trim().to_string(),
        None => return Err(AppError::config("create needs a number of keys")),
    };

    let count: usize = raw
        .parse()
        .map_err(|_| AppError::config("the batch count has to be a whole number"))?;

    if count == 0 {
        return Err(AppError::config("the batch count has to be at least one"));
    }

    if count > 500 {
        return Err(AppError::config("the batch count can not exceed 500"));
    }

    Ok(count)
}

fn report(outcome: &AppResult<()>, cycle: usize) {
    match outcome {
        Ok(()) => lg(&format!(
            "Automation cycle number {} produced one api key",
            cycle
        )),
        Err(err) => lr(&format!(
            "Automation cycle number {} stopped {}",
            cycle,
            clean_text(&err.to_string(), "for an unknown reason")
        )),
    }
}

async fn once(setup: &Setup, index: usize) -> AppResult<()> {
    let proxy = setup.proxy_for(index);
    if let Some(proxy) = proxy {
        ly(&format!("Using proxy {}", proxy.masked()));
    }

    let mailbox = crate::maildrop::allot(proxy).await?;
    ly(&format!(
        "Temp mailbox was created {}",
        mask_email(&mailbox.address)
    ));

    let password = crate::hatch::password(14);
    let site = crate::hatch::new_site(proxy)?;

    crate::hatch::open(&site, &mailbox.address, &password).await?;
    lg("Signup was accepted and the link is on its way");

    let token = mailbox.await_token().await?;
    lg("Verification link was found in the inbox");

    crate::hatch::verify(&site, &token, &password).await?;
    lg("Mailbox was verified for the new account");

    let post = crate::hatch::enter(&site, &mailbox.address, &password).await?;
    lg("Login session was established for the account");

    let minted = crate::keyring::mint(&site, "").await?;
    lg(&format!(
        "Api key was minted under the name {}",
        minted.key_name
    ));

    crate::gauge::probe::verify_key(&minted.key, proxy).await?;
    lg(&format!(
        "The new api key {} was accepted by the endpoint",
        mask_key(&minted.key)
    ));

    crate::support::cfg::loader::append_key(&setup.apikey_path(), &minted.key)?;

    let row = Session {
        email: mailbox.address.clone(),
        password,
        apikey: minted.key,
        user_id: post.user_id,
        organization_id: post.organization_id,
        created_at: chrono::Utc::now().timestamp(),
        device: crate::hatch::jar::imprint::Device::plain(),
    };
    Session::append(&setup.session_path(), &row)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_count_is_refused() {
        assert!(target_from(None).is_err());
    }

    #[test]
    fn a_written_count_is_read() {
        assert_eq!(target_from(Some(&"7".to_string())).unwrap(), 7);
    }

    #[test]
    fn zero_and_words_are_refused() {
        assert!(target_from(Some(&"0".to_string())).is_err());
        assert!(target_from(Some(&"many".to_string())).is_err());
    }

    #[test]
    fn an_absurd_count_is_refused() {
        assert!(target_from(Some(&"100000".to_string())).is_err());
    }
}
