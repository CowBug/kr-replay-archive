mod riot;
mod settings;

use riot::{DownloadSummary, MatchSummary, ReplayResponse};
use settings::{
    ImportSummary, ManualPlayer, MonitorSnapshot, PlayerAccountView, SettingsStore, SettingsView,
};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

fn is_within_recent_days(timestamp_ms: i64, now_seconds: i64, days: i64) -> bool {
    timestamp_ms > 0 && timestamp_ms >= (now_seconds - days * 24 * 60 * 60) * 1000
}

#[tauri::command]
fn health_check() -> &'static str {
    "ok"
}

fn settings_view(store: &SettingsStore) -> Result<SettingsView, String> {
    Ok(SettingsView {
        has_api_key: store.api_key()?.is_some(),
        download_dir: store.download_dir()?,
    })
}

fn app_settings_store(app: &AppHandle) -> Result<SettingsStore, String> {
    let path = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .join("archive.db");
    SettingsStore::open(&path)
}

fn download_root(store: &SettingsStore) -> Result<std::path::PathBuf, String> {
    let configured = std::path::PathBuf::from(store.download_dir()?);
    if configured.is_absolute() {
        return Ok(configured);
    }
    let current = std::env::current_dir().map_err(|e| e.to_string())?;
    Ok(
        if current.file_name().and_then(|name| name.to_str()) == Some("src-tauri") {
            current.parent().unwrap_or(&current).join(configured)
        } else {
            current.join(configured)
        },
    )
}

fn deduplicate_urls(urls: Vec<String>) -> Vec<String> {
    // ponytail: O(n²) scan, replay lists are small; use HashSet if payloads grow.
    let mut unique = Vec::new();
    for url in urls {
        if !unique.contains(&url) {
            unique.push(url);
        }
    }
    unique
}

fn is_http_400(error: &str) -> bool {
    error.contains("HTTP 400")
}

fn fetch_replays_for_account(
    store: &SettingsStore,
    api_key: &str,
    region: &str,
    puuid: &str,
    game_name: &str,
    tag_line: &str,
    account_id: Option<i64>,
) -> Result<(ReplayResponse, String), String> {
    if puuid.trim().is_empty() && !game_name.trim().is_empty() && !tag_line.trim().is_empty() {
        let fresh_puuid = riot::resolve_account(api_key, region, game_name, tag_line)?;
        if let Some(account_id) = account_id {
            store.set_account_puuid(account_id, &fresh_puuid)?;
        } else {
            store.set_account_puuid_by_identity(game_name, tag_line, &fresh_puuid)?;
        }
        let response = riot::fetch_replays(api_key, region, &fresh_puuid)?;
        return Ok((response, fresh_puuid));
    }
    match riot::fetch_replays(api_key, region, puuid) {
        Ok(response) => Ok((response, puuid.to_owned())),
        Err(error)
            if is_http_400(&error)
                && !game_name.trim().is_empty()
                && !tag_line.trim().is_empty() =>
        {
            let fresh_puuid = riot::resolve_account(api_key, region, game_name, tag_line)?;
            if let Some(account_id) = account_id {
                store.set_account_puuid(account_id, &fresh_puuid)?;
            } else {
                store.set_account_puuid_by_identity(game_name, tag_line, &fresh_puuid)?;
            }
            let response = riot::fetch_replays(api_key, region, &fresh_puuid)?;
            Ok((response, fresh_puuid))
        }
        Err(error) => Err(error),
    }
}

fn resolve_query_puuid(
    store: &SettingsStore,
    api_key: &str,
    region: &str,
    puuid: &str,
    game_name: &str,
    tag_line: &str,
) -> Result<String, String> {
    if !game_name.trim().is_empty() && !tag_line.trim().is_empty() {
        let fresh_puuid = riot::resolve_account(api_key, region, game_name, tag_line)?;
        store.set_account_puuid_by_identity(game_name, tag_line, &fresh_puuid)?;
        Ok(fresh_puuid)
    } else if !puuid.trim().is_empty() {
        Ok(puuid.to_owned())
    } else {
        Err("缺少 Riot ID，无法查询对局".into())
    }
}

#[tauri::command]
fn list_player_accounts(app: AppHandle, query: String) -> Result<Vec<PlayerAccountView>, String> {
    app_settings_store(&app)?.list_accounts(&query)
}
#[tauri::command]
fn import_starz_players(app: AppHandle) -> Result<ImportSummary, String> {
    app_settings_store(&app)?.import_starz()
}
#[tauri::command]
fn add_manual_player(app: AppHandle, player: ManualPlayer) -> Result<(), String> {
    if player.display_name.trim().is_empty()
        || player.game_name.trim().is_empty()
        || player.tag_line.trim().is_empty()
    {
        return Err("选手名、游戏名和标签不能为空".into());
    }
    app_settings_store(&app)?.add_manual(&player)
}
#[tauri::command]
fn set_player_enabled(app: AppHandle, id: i64, enabled: bool) -> Result<(), String> {
    app_settings_store(&app)?.set_enabled(id, enabled)
}

#[tauri::command]
fn get_settings(app: AppHandle) -> Result<SettingsView, String> {
    settings_view(&app_settings_store(&app)?)
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    api_key: String,
    download_dir: String,
) -> Result<SettingsView, String> {
    let store = app_settings_store(&app)?;
    store.save(
        &api_key,
        if download_dir.trim().is_empty() {
            "replays"
        } else {
            &download_dir
        },
    )?;
    settings_view(&store)
}

#[tauri::command]
fn get_player_replays(
    app: AppHandle,
    puuid: String,
    region: String,
    game_name: Option<String>,
    tag_line: Option<String>,
) -> Result<ReplayResponse, String> {
    let store = app_settings_store(&app)?;
    let api_key = store
        .api_key()?
        .ok_or_else(|| "请先在设置中保存 Riot API Key".to_owned())?;
    fetch_replays_for_account(
        &store,
        &api_key,
        &region,
        &puuid,
        game_name.as_deref().unwrap_or(""),
        tag_line.as_deref().unwrap_or(""),
        None,
    )
    .map(|(response, _)| response)
}

#[tauri::command]
async fn get_player_matches(
    app: AppHandle,
    puuid: String,
    region: String,
    game_name: Option<String>,
    tag_line: Option<String>,
) -> Result<Vec<MatchSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        get_player_matches_blocking(app, puuid, region, game_name, tag_line)
    })
    .await
    .map_err(|error| format!("对局查询后台任务失败: {error}"))?
}

fn get_player_matches_blocking(
    app: AppHandle,
    puuid: String,
    region: String,
    game_name: Option<String>,
    tag_line: Option<String>,
) -> Result<Vec<MatchSummary>, String> {
    let store = app_settings_store(&app)?;
    let api_key = store
        .api_key()?
        .ok_or_else(|| "请先在设置中保存 Riot API Key".to_owned())?;
    let actual_puuid = resolve_query_puuid(
        &store,
        &api_key,
        &region,
        &puuid,
        game_name.as_deref().unwrap_or(""),
        tag_line.as_deref().unwrap_or(""),
    )?;
    let match_ids = riot::fetch_match_ids(&api_key, &region, &actual_puuid, 100)?;
    let now_seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_secs() as i64;
    let mut matches = Vec::with_capacity(match_ids.len());
    let mut last_error = None;
    for match_id in match_ids {
        match riot::fetch_match(&api_key, &region, &match_id) {
            Ok(detail) if is_within_recent_days(detail.game_start_timestamp, now_seconds, 30) => {
                matches.push(detail)
            }
            Ok(detail) if detail.game_start_timestamp > 0 => break,
            Err(error) => last_error = Some(error),
            Ok(_) => {}
        }
    }
    if matches.is_empty() {
        return Err(last_error.unwrap_or_else(|| "Riot Match API 未返回对局详情".to_owned()));
    }
    Ok(matches)
}

#[tauri::command]
fn download_player_replays(
    app: AppHandle,
    puuid: String,
    region: String,
    game_name: Option<String>,
    tag_line: Option<String>,
) -> Result<DownloadSummary, String> {
    let store = app_settings_store(&app)?;
    let api_key = store
        .api_key()?
        .ok_or_else(|| "请先在设置中保存 Riot API Key".to_owned())?;
    let replay = fetch_replays_for_account(
        &store,
        &api_key,
        &region,
        &puuid,
        game_name.as_deref().unwrap_or(""),
        tag_line.as_deref().unwrap_or(""),
        None,
    )?
    .0;
    let directory = download_root(&store)?;
    riot::download_replays(&api_key, &replay, &directory)
}

#[tauri::command]
fn download_replay(
    app: AppHandle,
    puuid: String,
    region: String,
    replay_url: String,
    game_name: Option<String>,
    tag_line: Option<String>,
) -> Result<DownloadSummary, String> {
    let store = app_settings_store(&app)?;
    let api_key = store
        .api_key()?
        .ok_or_else(|| "请先在设置中保存 Riot API Key".to_owned())?;
    let directory = download_root(&store)?;
    let original = ReplayResponse {
        total: 1,
        match_file_urls: vec![replay_url.clone()],
    };
    let result = riot::download_replays(&api_key, &original, &directory);
    let summary = match result {
        Ok(summary) => summary,
        Err(first_error) => {
            let match_id = riot::replay_match_id(&replay_url)?;
            let (fresh, _) = fetch_replays_for_account(
                &store,
                &api_key,
                &region,
                &puuid,
                game_name.as_deref().unwrap_or(""),
                tag_line.as_deref().unwrap_or(""),
                None,
            )?;
            let fresh_url = fresh
                .match_file_urls
                .into_iter()
                .find(|url| riot::replay_match_id(url).ok().as_deref() == Some(match_id.as_str()))
                .ok_or(first_error)?;
            riot::download_replays(
                &api_key,
                &ReplayResponse {
                    total: 1,
                    match_file_urls: vec![fresh_url],
                },
                &directory,
            )?
        }
    };
    if let Some(path) = summary.files.first() {
        store.insert_replay(&puuid, &replay_url);
        store.set_replay_status(&replay_url, "downloaded", path, "")?;
    }
    Ok(summary)
}

#[tauri::command]
fn download_player_match(
    app: AppHandle,
    puuid: String,
    region: String,
    match_id: String,
    player_name: String,
    game_name: String,
    tag_line: String,
) -> Result<DownloadSummary, String> {
    let store = app_settings_store(&app)?;
    let api_key = store
        .api_key()?
        .ok_or_else(|| "请先在设置中保存 Riot API Key".to_owned())?;
    let actual_puuid =
        resolve_query_puuid(&store, &api_key, &region, &puuid, &game_name, &tag_line)?;
    let replay = riot::fetch_replays(&api_key, &region, &actual_puuid)?;
    let replay_url = replay
        .match_file_urls
        .iter()
        .find(|url| riot::replay_match_id(url).ok().as_deref() == Some(match_id.as_str()))
        .cloned()
        .ok_or_else(|| format!("官方接口未返回对局 {match_id} 的可下载回放"))?;
    let detail = riot::fetch_match(&api_key, &region, &match_id)?;
    let directory = download_root(&store)?;
    let target = riot::archive_path(
        &directory,
        &player_name,
        &game_name,
        &tag_line,
        &detail,
        &actual_puuid,
    );
    let local_path = match riot::download_url_to_path(&api_key, &replay_url, &target) {
        Ok(path) => path,
        Err(first_error) => {
            let fresh = riot::fetch_replays(&api_key, &region, &actual_puuid)?;
            let fresh_url = fresh
                .match_file_urls
                .into_iter()
                .find(|url| riot::replay_match_id(url).ok().as_deref() == Some(match_id.as_str()))
                .ok_or(first_error)?;
            riot::download_url_to_path(&api_key, &fresh_url, &target)?
        }
    };
    let summary = DownloadSummary {
        total: 1,
        downloaded: 1,
        files: vec![local_path],
    };
    if let Some(path) = summary.files.first() {
        store.insert_replay(&actual_puuid, &replay_url);
        store.set_replay_status(&replay_url, "downloaded", path, "")?;
    }
    Ok(summary)
}

#[tauri::command]
fn get_monitor_snapshot(app: AppHandle) -> Result<MonitorSnapshot, String> {
    app_settings_store(&app)?.monitor_snapshot()
}

#[tauri::command]
fn scan_monitored_players(app: AppHandle) -> Result<MonitorSnapshot, String> {
    let store = app_settings_store(&app)?;
    let api_key = store
        .api_key()?
        .ok_or_else(|| "请先在设置中保存 Riot API Key".to_owned())?;
    let directory = download_root(&store)?;
    let accounts = store.list_accounts("")?;
    for account in accounts.into_iter().filter(|account| account.enabled) {
        if account.puuid.trim().is_empty() {
            store.log(
                "WARN",
                &format!("账号 {} 缺少 PUUID，已跳过扫描", account.game_name),
            )?;
            continue;
        }
        let (replay, actual_puuid) = match fetch_replays_for_account(
            &store,
            &api_key,
            &account.region,
            &account.puuid,
            &account.game_name,
            &account.tag_line,
            Some(account.id),
        ) {
            Ok(replay) => replay,
            Err(error) => {
                store.log(
                    "ERROR",
                    &format!("{} 扫描失败: {}", account.display_name, error),
                )?;
                continue;
            }
        };
        for url in deduplicate_urls(replay.match_file_urls) {
            if !store.insert_replay(&actual_puuid, &url) {
                store.log("INFO", &format!("已跳过重复回放 {}", url))?;
                continue;
            }
            let match_id = match riot::replay_match_id(&url) {
                Ok(value) => value,
                Err(error) => {
                    store.set_replay_status(&url, "failed", "", &error)?;
                    store.log("ERROR", &format!("回放 {} 解析失败: {}", url, error))?;
                    continue;
                }
            };
            match riot::fetch_match(&api_key, &account.region, &match_id).and_then(|detail| {
                let target = riot::archive_path(
                    &directory,
                    &account.display_name,
                    &account.game_name,
                    &account.tag_line,
                    &detail,
                    &actual_puuid,
                );
                riot::download_url_to_path(&api_key, &url, &target).map(|path| (detail, path))
            }) {
                Ok((_, path)) => {
                    store.set_replay_status(&url, "downloaded", &path, "")?;
                    store.log("INFO", &format!("回放 {} 下载完成", url))?;
                }
                Err(error) => {
                    store.set_replay_status(&url, "failed", "", &error)?;
                    store.log("ERROR", &format!("回放 {} 下载失败: {}", url, error))?;
                }
            }
        }
    }
    store.monitor_snapshot()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            health_check,
            get_settings,
            save_settings,
            list_player_accounts,
            import_starz_players,
            add_manual_player,
            set_player_enabled,
            get_player_replays,
            get_player_matches,
            download_player_replays,
            download_replay,
            download_player_match,
            get_monitor_snapshot,
            scan_monitored_players
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::{
        deduplicate_urls, health_check, is_http_400, is_within_recent_days, settings_view,
    };
    use crate::riot::{
        account_path, archive_path, match_ids_path, parse_match_summary, regional_host,
        replay_filename, replay_match_id, MatchSummary, ReplayResponse,
    };
    use crate::settings::SettingsStore;
    use std::fs;

    #[test]
    fn health_check_returns_ok() {
        assert_eq!(health_check(), "ok");
    }

    #[test]
    fn settings_store_encrypts_api_key() {
        let path =
            std::env::temp_dir().join(format!("kr-replay-settings-{}.db", std::process::id()));
        let _ = fs::remove_file(&path);
        let store = SettingsStore::open(&path).unwrap();
        store.save("secret-key", "D:/replays").unwrap();
        assert_ne!(store.raw_value("api_key").unwrap(), "secret-key");
        assert_eq!(store.api_key().unwrap().as_deref(), Some("secret-key"));
        drop(store);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn settings_default_replay_root_is_replays() {
        let path =
            std::env::temp_dir().join(format!("kr-replay-default-{}.db", std::process::id()));
        let _ = fs::remove_file(&path);
        let store = SettingsStore::open(&path).unwrap();
        assert_eq!(store.download_dir().unwrap(), "replays");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn settings_view_exposes_only_configuration_state() {
        let path =
            std::env::temp_dir().join(format!("kr-replay-settings-view-{}.db", std::process::id()));
        let _ = fs::remove_file(&path);
        let store = SettingsStore::open(&path).unwrap();
        store.save("secret-key", "D:/replays").unwrap();
        let view = settings_view(&store).unwrap();
        assert!(view.has_api_key);
        assert_eq!(view.download_dir, "D:/replays");
        drop(store);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn riot_region_routes_to_asia_for_kr() {
        assert_eq!(regional_host("KR").unwrap(), "asia.api.riotgames.com");
    }

    #[test]
    fn pro_league_region_labels_route_to_asia() {
        assert_eq!(regional_host("LCK").unwrap(), "asia.api.riotgames.com");
        assert_eq!(regional_host("LPL").unwrap(), "asia.api.riotgames.com");
    }

    #[test]
    fn riot_id_path_is_encoded_for_account_lookup() {
        assert_eq!(
            account_path("Pro Name", "KR #1"),
            "/riot/account/v1/accounts/by-riot-id/Pro%20Name/KR%20%231"
        );
    }

    #[test]
    fn match_history_path_requests_bounded_recent_ids() {
        assert_eq!(
            match_ids_path("puuid-faker", 30),
            "/lol/match/v5/matches/by-puuid/puuid-faker/ids?start=0&count=30"
        );
    }

    #[test]
    fn match_summary_maps_participants_for_query_cards() {
        let detail = parse_match_summary(
            "KR_123456789",
            serde_json::json!({
                "info": {
                    "platformId": "KR",
                    "gameStartTimestamp": 1750000000000i64,
                    "gameDuration": 1935,
                    "gameVersion": "15.12.1",
                    "queueId": 420,
                    "participants": [{
                        "puuid": "puuid-faker",
                        "riotIdGameName": "hide on bush",
                        "championName": "Ahri",
                        "teamId": 100,
                        "kills": 8,
                        "deaths": 2,
                        "assists": 11,
                        "win": true
                    }]
                }
            }),
        )
        .unwrap();
        assert_eq!(detail.match_id, "KR_123456789");
        assert_eq!(detail.participants[0].riot_id, "hide on bush");
        assert_eq!(detail.participants[0].kills, 8);
        assert!(detail.participants[0].win);
    }

    #[test]
    fn archive_path_uses_player_account_patch_and_match_metadata() {
        let detail = MatchSummary {
            match_id: "KR_123456789".into(),
            platform_id: "KR".into(),
            game_start_timestamp: 0,
            game_duration_seconds: 1935,
            game_version: "15.12.1".into(),
            queue_id: 420,
            participants: vec![crate::riot::MatchParticipant {
                puuid: "puuid-faker".into(),
                riot_id: "hide on bush".into(),
                champion_name: "Ahri".into(),
                team_id: 100,
                kills: 8,
                deaths: 2,
                assists: 11,
                damage: 31200,
                win: true,
            }],
        };
        assert_eq!(
            archive_path(
                std::path::Path::new(r"D:\KR Replay Archive"),
                "Faker",
                "hide on bush",
                "KR1",
                &detail,
                "puuid-faker",
            ),
            std::path::PathBuf::from(
                r"D:\KR Replay Archive\Faker\hide on bush#KR1\15.12\KR_123456789_Ahri_胜_32m15s.rofl"
            )
        );
    }

    #[test]
    fn bad_request_errors_can_trigger_puuid_refresh() {
        assert!(is_http_400(
            "Riot Replay API 请求失败: HTTP 400 Bad Request"
        ));
        assert!(!is_http_400(
            "Riot Replay API 请求失败: HTTP 401 Unauthorized"
        ));
    }

    #[test]
    fn recent_match_filter_uses_thirty_days() {
        let now = 1_750_000_000;
        assert!(is_within_recent_days(
            (now - 29 * 24 * 60 * 60) * 1000,
            now,
            30
        ));
        assert!(!is_within_recent_days(
            (now - 31 * 24 * 60 * 60) * 1000,
            now,
            30
        ));
    }

    #[test]
    fn replay_match_id_comes_from_rofl_url() {
        assert_eq!(
            replay_match_id("https://cdn.example/KR_1234567890.rofl?token=x").unwrap(),
            "KR_1234567890"
        );
    }

    #[test]
    fn replay_response_uses_riot_field_names() {
        let response: ReplayResponse = serde_json::from_str(
            r#"{"total":1,"matchFileURLs":["https://replays.example/abc.rofl"]}"#,
        )
        .unwrap();
        assert_eq!(response.total, 1);
        assert_eq!(
            response.match_file_urls[0],
            "https://replays.example/abc.rofl"
        );
    }

    #[test]
    fn replay_filename_uses_safe_url_tail() {
        assert_eq!(
            replay_filename("https://cdn.example/replays/abc.rofl?token=x", 0),
            "abc.rofl"
        );
        assert_eq!(replay_filename("https://cdn.example/", 2), "replay-3.rofl");
    }

    #[test]
    fn replay_urls_are_deduplicated_before_scan() {
        let urls = vec![
            "https://replays.example/a.rofl".to_owned(),
            "https://replays.example/a.rofl".to_owned(),
            "https://replays.example/b.rofl".to_owned(),
        ];
        assert_eq!(
            deduplicate_urls(urls),
            vec![
                "https://replays.example/a.rofl".to_owned(),
                "https://replays.example/b.rofl".to_owned()
            ]
        );
    }

    #[test]
    fn replay_record_is_unique_and_counts_as_pending() {
        let path =
            std::env::temp_dir().join(format!("kr-replay-replays-{}.db", std::process::id()));
        let _ = fs::remove_file(&path);
        let store = SettingsStore::open(&path).unwrap();
        assert!(store.insert_replay("puuid-1", "https://replays.example/a.rofl"));
        assert!(!store.insert_replay("puuid-1", "https://replays.example/a.rofl"));
        let stats = store.monitor_snapshot().unwrap();
        assert_eq!(stats.discovered_replays, 1);
        assert_eq!(stats.pending_replays, 1);
        drop(store);
        let _ = fs::remove_file(path);
    }
}
