use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{ffi::c_void, path::Path};
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{LocalFree, HLOCAL},
        Security::Cryptography::{
            CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        },
    },
};

pub(crate) struct SettingsStore {
    connection: Connection,
}

#[derive(Serialize)]
pub(crate) struct SettingsView {
    pub(crate) has_api_key: bool,
    pub(crate) download_dir: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ManualPlayer {
    pub display_name: String,
    pub region: String,
    pub team_name: String,
    pub role: String,
    pub game_name: String,
    pub tag_line: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct PlayerAccountView {
    pub id: i64,
    pub display_name: String,
    pub region: String,
    pub team_name: String,
    pub role: String,
    pub game_name: String,
    pub tag_line: String,
    pub enabled: bool,
    pub source: String,
    pub puuid: String,
}

#[derive(Debug, Serialize, Clone)]
pub(crate) struct MonitorLog {
    pub created_at: String,
    pub level: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct MonitorSnapshot {
    pub monitored_accounts: usize,
    pub discovered_replays: usize,
    pub downloaded_replays: usize,
    pub pending_replays: usize,
    pub failed_replays: usize,
    pub recent_logs: Vec<MonitorLog>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ImportSummary {
    pub players: usize,
    pub accounts: usize,
    pub skipped: usize,
}

impl SettingsStore {
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let connection = Connection::open(path).map_err(|error| error.to_string())?;
        connection
            .execute_batch("CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL); CREATE TABLE IF NOT EXISTS pro_players (id INTEGER PRIMARY KEY, display_name TEXT NOT NULL, region TEXT NOT NULL, team_name TEXT NOT NULL DEFAULT '', team_logo_url TEXT NOT NULL DEFAULT '', role TEXT NOT NULL DEFAULT '', source TEXT NOT NULL DEFAULT 'starz-public', created_at TEXT NOT NULL, updated_at TEXT NOT NULL, UNIQUE(display_name, region)); CREATE TABLE IF NOT EXISTS player_accounts (id INTEGER PRIMARY KEY, player_id INTEGER NOT NULL, game_name TEXT NOT NULL, tag_line TEXT NOT NULL, puuid TEXT NOT NULL DEFAULT '', source TEXT NOT NULL DEFAULT 'starz-public', enabled INTEGER NOT NULL DEFAULT 1, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, UNIQUE(player_id, game_name, tag_line)); CREATE TABLE IF NOT EXISTS replays (id INTEGER PRIMARY KEY, puuid TEXT NOT NULL, match_id TEXT NOT NULL DEFAULT '', replay_url TEXT NOT NULL UNIQUE, local_path TEXT NOT NULL DEFAULT '', status TEXT NOT NULL, error_message TEXT NOT NULL DEFAULT '', created_at TEXT NOT NULL, updated_at TEXT NOT NULL); CREATE TABLE IF NOT EXISTS monitor_logs (id INTEGER PRIMARY KEY, level TEXT NOT NULL, message TEXT NOT NULL, created_at TEXT NOT NULL);")
            .map_err(|error| error.to_string())?;
        Ok(Self { connection })
    }

    pub(crate) fn save(&self, api_key: &str, download_dir: &str) -> Result<(), String> {
        self.set("download_dir", download_dir)?;
        if !api_key.trim().is_empty() {
            self.set("api_key", &protect(api_key)?)?;
        }
        Ok(())
    }

    pub(crate) fn api_key(&self) -> Result<Option<String>, String> {
        self.value("api_key")?
            .map(|value| unprotect(&value))
            .transpose()
    }

    #[cfg(test)]
    pub(crate) fn raw_value(&self, key: &str) -> Result<String, String> {
        self.value(key)?
            .ok_or_else(|| format!("missing setting: {key}"))
    }

    pub(crate) fn download_dir(&self) -> Result<String, String> {
        Ok(self
            .value("download_dir")?
            .unwrap_or_else(|| "replays".to_owned()))
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.connection
            .execute(
                "INSERT INTO settings(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                (key, value),
            )
            .map_err(|error| error.to_string())?;
        Ok(())
    }

    fn value(&self, key: &str) -> Result<Option<String>, String> {
        self.connection
            .query_row("SELECT value FROM settings WHERE key=?1", [key], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|error| error.to_string())
    }

    pub(crate) fn list_accounts(&self, query: &str) -> Result<Vec<PlayerAccountView>, String> {
        let q = format!("%{}%", query.trim());
        let mut stmt = self.connection.prepare("SELECT a.id,p.display_name,p.region,p.team_name,p.role,a.game_name,a.tag_line,a.enabled,a.source,a.puuid FROM player_accounts a JOIN pro_players p ON p.id=a.player_id WHERE p.display_name LIKE ?1 OR a.game_name LIKE ?1 OR a.tag_line LIKE ?1 ORDER BY p.team_name,p.display_name,a.id").map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([q], |r| {
                Ok(PlayerAccountView {
                    id: r.get(0)?,
                    display_name: r.get(1)?,
                    region: r.get(2)?,
                    team_name: r.get(3)?,
                    role: r.get(4)?,
                    game_name: r.get(5)?,
                    tag_line: r.get(6)?,
                    enabled: r.get::<_, i64>(7)? != 0,
                    source: r.get(8)?,
                    puuid: r.get(9)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    pub(crate) fn insert_replay(&self, puuid: &str, replay_url: &str) -> bool {
        self.connection.execute("INSERT OR IGNORE INTO replays(puuid,replay_url,status,created_at,updated_at) VALUES (?1,?2,'pending',?3,?3)", (puuid, replay_url, now())).map(|changed| changed == 1).unwrap_or(false)
    }

    pub(crate) fn set_replay_status(
        &self,
        replay_url: &str,
        status: &str,
        local_path: &str,
        error_message: &str,
    ) -> Result<(), String> {
        self.connection.execute("UPDATE replays SET status=?1,local_path=?2,error_message=?3,updated_at=?4 WHERE replay_url=?5", (status, local_path, error_message, now(), replay_url)).map_err(|e| e.to_string()).map(|_| ())
    }

    pub(crate) fn log(&self, level: &str, message: &str) -> Result<(), String> {
        self.connection
            .execute(
                "INSERT INTO monitor_logs(level,message,created_at) VALUES (?1,?2,?3)",
                (level, message, now()),
            )
            .map_err(|e| e.to_string())
            .map(|_| ())
    }

    pub(crate) fn monitor_snapshot(&self) -> Result<MonitorSnapshot, String> {
        let monitored_accounts = self
            .connection
            .query_row(
                "SELECT COUNT(*) FROM player_accounts WHERE enabled=1",
                [],
                |r| r.get::<_, i64>(0),
            )
            .map_err(|e| e.to_string())? as usize;
        let count = |status: Option<&str>| -> Result<usize, String> {
            let value: i64 = match status {
                Some(status) => self.connection.query_row(
                    "SELECT COUNT(*) FROM replays WHERE status=?1",
                    [status],
                    |r| r.get(0),
                ),
                None => self
                    .connection
                    .query_row("SELECT COUNT(*) FROM replays", [], |r| r.get(0)),
            }
            .map_err(|e| e.to_string())?;
            Ok(value as usize)
        };
        let mut stmt = self
            .connection
            .prepare("SELECT created_at,level,message FROM monitor_logs ORDER BY id DESC LIMIT 20")
            .map_err(|e| e.to_string())?;
        let recent_logs = stmt
            .query_map([], |r| {
                Ok(MonitorLog {
                    created_at: r.get(0)?,
                    level: r.get(1)?,
                    message: r.get(2)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        Ok(MonitorSnapshot {
            monitored_accounts,
            discovered_replays: count(None)?,
            downloaded_replays: count(Some("downloaded"))?,
            pending_replays: count(Some("pending"))?,
            failed_replays: count(Some("failed"))?,
            recent_logs,
        })
    }

    pub(crate) fn add_manual(&self, p: &ManualPlayer) -> Result<(), String> {
        let now = "manual";
        self.connection.execute("INSERT INTO pro_players(display_name,region,team_name,role,source,created_at,updated_at) VALUES (?1,?2,?3,?4,'manual',?5,?5) ON CONFLICT(display_name,region) DO UPDATE SET team_name=excluded.team_name,role=excluded.role,updated_at=excluded.updated_at", (&p.display_name,&p.region,&p.team_name,&p.role,now)).map_err(|e| e.to_string())?;
        let id: i64 = self
            .connection
            .query_row(
                "SELECT id FROM pro_players WHERE display_name=?1 AND region=?2",
                (&p.display_name, &p.region),
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        self.connection.execute("INSERT OR IGNORE INTO player_accounts(player_id,game_name,tag_line,source,created_at,updated_at) VALUES (?1,?2,?3,'manual',?4,?4)", (id,&p.game_name,&p.tag_line,now)).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(crate) fn set_enabled(&self, id: i64, enabled: bool) -> Result<(), String> {
        self.connection
            .execute(
                "UPDATE player_accounts SET enabled=?1 WHERE id=?2",
                (enabled as i64, id),
            )
            .map_err(|e| e.to_string())
            .map(|_| ())
    }

    pub(crate) fn set_account_puuid(&self, id: i64, puuid: &str) -> Result<(), String> {
        self.connection
            .execute(
                "UPDATE player_accounts SET puuid=?1,updated_at=?2 WHERE id=?3",
                (puuid, now(), id),
            )
            .map_err(|e| e.to_string())
            .map(|_| ())
    }

    pub(crate) fn set_account_puuid_by_identity(
        &self,
        game_name: &str,
        tag_line: &str,
        puuid: &str,
    ) -> Result<(), String> {
        self.connection
            .execute(
                "UPDATE player_accounts SET puuid=?1,updated_at=?2 WHERE game_name=?3 AND tag_line=?4",
                (puuid, now(), game_name, tag_line),
            )
            .map_err(|e| e.to_string())
            .map(|_| ())
    }

    pub(crate) fn import_starz(&self) -> Result<ImportSummary, String> {
        let payload: serde_json::Value = reqwest::blocking::get("https://starz.ymcg.cc/api/data")
            .map_err(|e| e.to_string())?
            .json()
            .map_err(|e| e.to_string())?;
        let teams = payload
            .get("teams")
            .and_then(|v| v.as_array())
            .ok_or("STARZ 数据格式无效")?;
        let mut players = 0;
        let mut accounts = 0;
        let mut skipped = 0;
        for team in teams {
            let region = team
                .get("region")
                .and_then(|v| v.as_str())
                .unwrap_or("GLOBAL");
            let team_name = team.get("name").and_then(|v| v.as_str()).unwrap_or("主播");
            for player in team
                .get("players")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default()
            {
                let name = player
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                if name.is_empty() {
                    skipped += 1;
                    continue;
                }
                players += 1;
                self.connection.execute("INSERT INTO pro_players(display_name,region,team_name,role,source,created_at,updated_at) VALUES (?1,?2,?3,?4,'starz-public','starz','starz') ON CONFLICT(display_name,region) DO UPDATE SET team_name=excluded.team_name,role=excluded.role,updated_at='starz'", (&name,region,team_name,player.get("role").and_then(|v|v.as_str()).unwrap_or(""))).map_err(|e|e.to_string())?;
                let id: i64 = self
                    .connection
                    .query_row(
                        "SELECT id FROM pro_players WHERE display_name=?1 AND region=?2",
                        (&name, region),
                        |r| r.get(0),
                    )
                    .map_err(|e| e.to_string())?;
                for account in player
                    .get("accounts")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default()
                {
                    let game = account
                        .get("gameName")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim();
                    let tag = account
                        .get("tagLine")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim();
                    if game.is_empty() || tag.is_empty() {
                        skipped += 1;
                        continue;
                    }
                    self.connection.execute("INSERT INTO player_accounts(player_id,game_name,tag_line,puuid,source,created_at,updated_at) VALUES (?1,?2,?3,?4,'starz-public','starz','starz') ON CONFLICT(player_id,game_name,tag_line) DO UPDATE SET puuid=excluded.puuid,updated_at='starz'",(id,game,tag,account.get("puuid").and_then(|v|v.as_str()).unwrap_or(""))).map_err(|e|e.to_string())?;
                    accounts += 1;
                }
            }
        }
        Ok(ImportSummary {
            players,
            accounts,
            skipped,
        })
    }
}

fn now() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_owned())
}

fn protect(value: &str) -> Result<String, String> {
    let input = blob(value.as_bytes());
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &input,
            PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .map_err(|error| error.to_string())?;
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(output.pbData.cast::<c_void>())));
        Ok(STANDARD.encode(bytes))
    }
}

fn unprotect(value: &str) -> Result<String, String> {
    let encrypted = STANDARD.decode(value).map_err(|error| error.to_string())?;
    let input = blob(&encrypted);
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .map_err(|error| error.to_string())?;
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(output.pbData.cast::<c_void>())));
        String::from_utf8(bytes).map_err(|error| error.to_string())
    }
}

fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr().cast_mut(),
    }
}
