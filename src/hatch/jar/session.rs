use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::hatch::jar::imprint::Device;
use crate::support::consts::app::SESSION_FILE;
use crate::support::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub email: String,
    pub password: String,
    pub apikey: String,
    pub user_id: String,
    pub organization_id: String,
    pub created_at: i64,
    pub device: Device,
}

impl Session {
    pub fn read_all(path: &Path) -> AppResult<Vec<Session>> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => {
                return Err(AppError::config(format!(
                    "{} could not be read: {}",
                    SESSION_FILE, err
                )))
            }
        };
        if text.trim().is_empty() {
            return Ok(Vec::new());
        }
        let rows: Vec<Session> = serde_json::from_str(&text).map_err(|err| {
            AppError::config(format!("{} is not a row list: {}", SESSION_FILE, err))
        })?;
        Ok(rows)
    }

    pub fn append(path: &Path, row: &Session) -> AppResult<()> {
        let mut rows = Session::read_all(path)?;
        rows.retain(|known| known.email != row.email);
        rows.push(row.clone());
        Session::write_all(path, &rows)
    }

    pub fn write_all(path: &Path, rows: &[Session]) -> AppResult<()> {
        let text = serde_json::to_string_pretty(rows)
            .map_err(|_| AppError::config("the session rows could not be written"))?;
        std::fs::write(path, text).map_err(|err| {
            AppError::config(format!("{} could not be written: {}", SESSION_FILE, err))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("otari-jar-{}-{}", std::process::id(), name));
        let _ = std::fs::create_dir_all(&dir);
        dir.join(SESSION_FILE)
    }

    fn row(email: &str, key: &str) -> Session {
        Session {
            email: email.to_string(),
            password: "Secret123456aa".to_string(),
            apikey: key.to_string(),
            user_id: "user_placeholder".to_string(),
            organization_id: "org_placeholder".to_string(),
            created_at: 1_700_000_000,
            device: Device::plain(),
        }
    }

    #[test]
    fn a_missing_file_reads_as_no_rows() {
        let path = scratch("missing");
        assert!(Session::read_all(&path).unwrap().is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn the_same_email_is_replaced_not_repeated() {
        let path = scratch("replace");
        Session::append(&path, &row("example@example.com", "otk_v1_us_one")).unwrap();
        Session::append(&path, &row("example@example.com", "otk_v1_us_two")).unwrap();
        let rows = Session::read_all(&path).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].apikey, "otk_v1_us_two");
        assert_eq!(rows[0].device.platform, "\"Windows\"");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_second_account_is_added_beside_the_first() {
        let path = scratch("beside");
        Session::append(&path, &row("example@example.com", "otk_v1_us_one")).unwrap();
        Session::append(&path, &row("second@example.com", "otk_v1_us_two")).unwrap();
        let rows = Session::read_all(&path).unwrap();
        assert_eq!(rows.len(), 2);
        let _ = std::fs::remove_file(&path);
    }
}
