use std::path::Path;

use crate::support::cfg::loader;
use crate::support::error::AppResult;
use crate::support::log::format::{lg, ly};

pub async fn execute(root: &Path) -> AppResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().map(|value| value.as_str()).unwrap_or("run");

    match command {
        "run" => {
            let setup = loader::load(root)?;
            crate::run::cycle::run(&setup).await
        }
        "create" | "enroll" => {
            let target = crate::run::cycle::target_from(args.get(1))?;
            let setup = loader::load(root)?;
            ly(&format!("This run will mint {} api keys", target));
            crate::run::cycle::batch(&setup, target).await
        }
        "probe" => {
            let setup = loader::load(root)?;
            crate::cli::probe::run(&setup).await
        }
        "selftest" => crate::cli::selftest::run(root),
        "check" => {
            let setup = loader::load(root)?;
            ly(&format!(
                "The setup holds {} keys and {} proxies",
                setup.keys.len(),
                setup.proxies.len()
            ));
            lg("The configuration and every input file were read");
            Ok(())
        }
        other => {
            ly(&format!("The command {} is not known here", other));
            ly("Use run create enroll probe selftest or check instead");
            Ok(())
        }
    }
}
