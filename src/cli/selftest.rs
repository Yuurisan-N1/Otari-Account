use std::path::Path;

use crate::net::proxy::Proxy;
use crate::support::error::AppResult;
use crate::support::log::format::{lg, ly};

pub fn run(root: &Path) -> AppResult<()> {
    ly(&format!(
        "The project root was located at {}",
        root.display()
    ));

    let proxy = Proxy::parse("http://user:pass@203.0.113.1:1080")?;
    if !proxy.masked().contains("203*****1") {
        return Err(crate::support::error::AppError::config(
            "the proxy mask is not the canon shape",
        ));
    }
    lg("The proxy parser masked a test address correctly");

    let token = crate::maildrop::parse::token::find(
        "open https://otari.ai/dashboard/verify#token=placeholder_token_value_here now",
    );
    if token.is_none() {
        return Err(crate::support::error::AppError::config(
            "the verification token parser found nothing",
        ));
    }
    lg("The verification token parser read a sample link");

    let password = crate::hatch::password(14);
    if password.chars().count() < 13 {
        return Err(crate::support::error::AppError::config(
            "the password builder returned a short value",
        ));
    }
    lg("The password builder produced a long mixed value");

    let text = crate::support::log::format::clean_text("Key Name #1", "none");
    if text.contains('#') {
        return Err(crate::support::error::AppError::config(
            "the text cleaner kept a banned symbol",
        ));
    }
    lg("The text cleaner removed the banned symbols");

    if crate::pipe::exit::slot_for(4, 3) != Some(1) {
        return Err(crate::support::error::AppError::config(
            "the proxy slot math is wrong",
        ));
    }
    lg("The proxy slot rotation stays inside the list");

    Ok(())
}
