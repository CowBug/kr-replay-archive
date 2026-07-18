use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, thread::sleep, time::Duration};

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct ReplayResponse {
    pub total: i32,
    #[serde(rename = "matchFileURLs")]
    pub match_file_urls: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct AccountResponse {
    pub puuid: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct DownloadSummary {
    pub total: i32,
    pub downloaded: usize,
    pub files: Vec<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct MatchParticipant {
    pub puuid: String,
    pub riot_id: String,
    pub champion_name: String,
    pub team_id: i64,
    pub kills: i64,
    pub deaths: i64,
    pub assists: i64,
    pub damage: i64,
    pub win: bool,
}

#[derive(Debug, Serialize)]
pub(crate) struct MatchSummary {
    pub match_id: String,
    pub platform_id: String,
    pub game_start_timestamp: i64,
    pub game_duration_seconds: i64,
    pub game_version: String,
    pub queue_id: i64,
    pub participants: Vec<MatchParticipant>,
}

fn safe_component(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|character| {
            if matches!(
                character,
                '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
            ) {
                '_'
            } else {
                character
            }
        })
        .collect();
    cleaned.trim_matches(['.', ' ']).to_owned()
}

pub(crate) fn archive_path(
    root: &Path,
    player_name: &str,
    game_name: &str,
    tag_line: &str,
    detail: &MatchSummary,
    tracked_puuid: &str,
) -> std::path::PathBuf {
    let participant = detail
        .participants
        .iter()
        .find(|item| item.puuid == tracked_puuid)
        .or_else(|| detail.participants.first());
    let patch = detail
        .game_version
        .split('.')
        .take(2)
        .collect::<Vec<_>>()
        .join(".");
    let duration_seconds = detail.game_duration_seconds.max(0);
    let duration = format!("{}m{:02}s", duration_seconds / 60, duration_seconds % 60);
    let champion = participant
        .map(|item| item.champion_name.as_str())
        .unwrap_or("未知英雄");
    let result = if participant.map(|item| item.win).unwrap_or(false) {
        "胜"
    } else {
        "负"
    };
    root.join(safe_component(player_name))
        .join(safe_component(&format!("{game_name}#{tag_line}")))
        .join(safe_component(if patch.is_empty() {
            "未知补丁"
        } else {
            &patch
        }))
        .join(format!(
            "{}_{}_{}_{}.rofl",
            safe_component(&detail.match_id),
            safe_component(champion),
            result,
            duration
        ))
}

pub(crate) fn match_ids_path(puuid: &str, count: usize) -> String {
    format!(
        "/lol/match/v5/matches/by-puuid/{}/ids?start=0&count={count}",
        puuid.trim()
    )
}

pub(crate) fn parse_match_summary(
    match_id: &str,
    payload: serde_json::Value,
) -> Result<MatchSummary, String> {
    let info = payload
        .get("info")
        .ok_or_else(|| "Riot Match API 返回结构无效".to_owned())?;
    let participants = info
        .get("participants")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "Riot Match API 缺少参与者数据".to_owned())?
        .iter()
        .map(|item| MatchParticipant {
            puuid: item
                .get("puuid")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_owned(),
            riot_id: item
                .get("riotIdGameName")
                .and_then(|v| v.as_str())
                .or_else(|| item.get("summonerName").and_then(|v| v.as_str()))
                .unwrap_or("未知玩家")
                .to_owned(),
            champion_name: item
                .get("championName")
                .and_then(|v| v.as_str())
                .unwrap_or("未知英雄")
                .to_owned(),
            team_id: item
                .get("teamId")
                .and_then(|v| v.as_i64())
                .unwrap_or_default(),
            kills: item
                .get("kills")
                .and_then(|v| v.as_i64())
                .unwrap_or_default(),
            deaths: item
                .get("deaths")
                .and_then(|v| v.as_i64())
                .unwrap_or_default(),
            assists: item
                .get("assists")
                .and_then(|v| v.as_i64())
                .unwrap_or_default(),
            damage: item
                .get("totalDamageDealtToChampions")
                .and_then(|v| v.as_i64())
                .unwrap_or_default(),
            win: item.get("win").and_then(|v| v.as_bool()).unwrap_or(false),
        })
        .collect();
    Ok(MatchSummary {
        match_id: match_id.to_owned(),
        platform_id: info
            .get("platformId")
            .and_then(|v| v.as_str())
            .unwrap_or("KR")
            .to_owned(),
        game_start_timestamp: info
            .get("gameStartTimestamp")
            .and_then(|v| v.as_i64())
            .unwrap_or_default(),
        game_duration_seconds: info
            .get("gameDuration")
            .and_then(|v| v.as_i64())
            .unwrap_or_default(),
        game_version: info
            .get("gameVersion")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_owned(),
        queue_id: info
            .get("queueId")
            .and_then(|v| v.as_i64())
            .unwrap_or_default(),
        participants,
    })
}

pub(crate) fn regional_host(region: &str) -> Result<&'static str, String> {
    match region.trim().to_ascii_uppercase().as_str() {
        "AMERICAS" | "AMERICAS.API.RIOTGAMES.COM" => Ok("americas.api.riotgames.com"),
        "EUROPE" | "EUROPE.API.RIOTGAMES.COM" => Ok("europe.api.riotgames.com"),
        "ASIA" | "KR" | "JP" | "LCK" | "LPL" | "ASIA.API.RIOTGAMES.COM" => {
            Ok("asia.api.riotgames.com")
        }
        "SEA" | "SEA.API.RIOTGAMES.COM" => Ok("sea.api.riotgames.com"),
        other => Err(format!("不支持的 Riot 区域路由: {other}")),
    }
}

pub(crate) fn account_path(game_name: &str, tag_line: &str) -> String {
    format!(
        "/riot/account/v1/accounts/by-riot-id/{}/{}",
        encode_path_component(game_name),
        encode_path_component(tag_line)
    )
}

fn encode_path_component(value: &str) -> String {
    value
        .bytes()
        .flat_map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                vec![byte as char]
            }
            _ => format!("%{byte:02X}").chars().collect(),
        })
        .collect()
}

pub(crate) fn resolve_account(
    api_key: &str,
    region: &str,
    game_name: &str,
    tag_line: &str,
) -> Result<String, String> {
    if api_key.trim().is_empty() || game_name.trim().is_empty() || tag_line.trim().is_empty() {
        return Err("Riot API Key、游戏名和标签不能为空".into());
    }
    let host = regional_host(region)?;
    let url = format!(
        "https://{host}{}",
        account_path(game_name.trim(), tag_line.trim())
    );
    let response = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .header("X-Riot-Token", api_key)
        .send()
        .map_err(|e| e.to_string())?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().unwrap_or_default();
        return Err(format_http_error("Riot Account API", status, &body));
    }
    let account: AccountResponse = response.json().map_err(|e| e.to_string())?;
    if account.puuid.trim().is_empty() {
        return Err("Riot Account API 未返回有效 PUUID".into());
    }
    Ok(account.puuid)
}

pub(crate) fn fetch_replays(
    api_key: &str,
    region: &str,
    puuid: &str,
) -> Result<ReplayResponse, String> {
    if api_key.trim().is_empty() || puuid.trim().is_empty() {
        return Err("Riot API Key 和 PUUID 不能为空".into());
    }
    let host = regional_host(region)?;
    let url = format!(
        "https://{host}/lol/match/v5/matches/by-puuid/{}/replays",
        puuid.trim()
    );
    let response = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .header("X-Riot-Token", api_key)
        .send()
        .map_err(|e| e.to_string())?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().unwrap_or_default();
        return Err(format_http_error("Riot Replay API", status, &body));
    }
    response.json().map_err(|e| e.to_string())
}

pub(crate) fn fetch_match_ids(
    api_key: &str,
    region: &str,
    puuid: &str,
    count: usize,
) -> Result<Vec<String>, String> {
    if api_key.trim().is_empty() || puuid.trim().is_empty() {
        return Err("Riot API Key 和 PUUID 不能为空".into());
    }
    let host = regional_host(region)?;
    let url = format!("https://{host}{}", match_ids_path(puuid, count.min(100)));
    let response = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .header("X-Riot-Token", api_key)
        .send()
        .map_err(|e| e.to_string())?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().unwrap_or_default();
        return Err(format_http_error("Riot Match API", status, &body));
    }
    response.json().map_err(|e| e.to_string())
}

pub(crate) fn fetch_match(
    api_key: &str,
    region: &str,
    match_id: &str,
) -> Result<MatchSummary, String> {
    let host = regional_host(region)?;
    let url = format!("https://{host}/lol/match/v5/matches/{match_id}");
    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let mut response = None;
    let mut network_error = String::new();
    for attempt in 0..3 {
        match client.get(&url).header("X-Riot-Token", api_key).send() {
            Ok(candidate)
                if (candidate.status().is_server_error() || candidate.status().as_u16() == 429)
                    && attempt < 2 =>
            {
                sleep(Duration::from_secs(1 << attempt));
            }
            Ok(candidate) => {
                response = Some(candidate);
                break;
            }
            Err(error) if attempt < 2 => {
                network_error = error.to_string();
                sleep(Duration::from_secs(1 << attempt));
            }
            Err(error) => {
                network_error = error.to_string();
                break;
            }
        }
    }
    let response =
        response.ok_or_else(|| format!("Riot Match API 网络请求失败: {network_error}"))?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().unwrap_or_default();
        return Err(format_http_error("Riot Match API", status, &body));
    }
    parse_match_summary(match_id, response.json().map_err(|e| e.to_string())?)
}

fn format_http_error(service: &str, status: reqwest::StatusCode, body: &str) -> String {
    let detail = body.trim();
    if detail.is_empty() {
        format!("{service} 请求失败: HTTP {status}")
    } else {
        format!(
            "{service} 请求失败: HTTP {status} {}",
            detail.chars().take(500).collect::<String>()
        )
    }
}

pub(crate) fn replay_match_id(url: &str) -> Result<String, String> {
    for segment in url.split('?').next().unwrap_or("").split('/') {
        let candidate = segment
            .strip_suffix(".rofl")
            .or_else(|| segment.strip_suffix(".replay"))
            .unwrap_or(segment);
        let Some((prefix, suffix)) = candidate.rsplit_once('_') else {
            continue;
        };
        if !prefix.is_empty() && suffix.len() >= 5 && suffix.chars().all(|c| c.is_ascii_digit()) {
            return Ok(format!("{}_{}", prefix.to_ascii_uppercase(), suffix));
        }
    }
    Err("无法从回放 URL 提取 match_id".into())
}

pub(crate) fn replay_filename(url: &str, index: usize) -> String {
    let tail = url
        .rsplit('/')
        .next()
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("");
    let safe: String = tail
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .collect();
    if safe.is_empty() {
        format!("replay-{}.rofl", index + 1)
    } else {
        safe
    }
}

pub(crate) fn download_replays(
    api_key: &str,
    replay: &ReplayResponse,
    directory: &Path,
) -> Result<DownloadSummary, String> {
    fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    let client = Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;
    let mut files = Vec::new();
    for (index, url) in replay.match_file_urls.iter().enumerate() {
        let response = client
            .get(url)
            .header("X-Riot-Token", api_key)
            .send()
            .map_err(|e| e.to_string())?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("回放下载失败: HTTP {status}"));
        }
        let path = directory.join(replay_filename(url, index));
        fs::write(&path, response.bytes().map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        files.push(path.to_string_lossy().into_owned());
    }
    Ok(DownloadSummary {
        total: replay.total,
        downloaded: files.len(),
        files,
    })
}

pub(crate) fn download_url_to_path(
    api_key: &str,
    url: &str,
    target: &Path,
) -> Result<String, String> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let client = Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .get(url)
        .header("X-Riot-Token", api_key)
        .send()
        .map_err(|e| format!("回放下载网络异常: {e}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("回放下载失败: HTTP {status}"));
    }
    let bytes = response.bytes().map_err(|e| e.to_string())?;
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]).to_ascii_lowercase();
    if bytes.len() <= 1024
        || head.trim_start().starts_with("<html")
        || head.trim_start().starts_with("<?xml")
        || head.contains("<error")
    {
        return Err("下载内容不是有效的 ROFL 文件，可能是失效的预签名 URL".into());
    }
    let part = target.with_extension("part");
    fs::write(&part, bytes).map_err(|e| e.to_string())?;
    fs::rename(&part, target).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().into_owned())
}
