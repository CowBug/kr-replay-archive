import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ChevronDown, ExternalLink, Grid2X2, Search, Settings, Trophy, UserSearch, Users, X } from "lucide-react";
import "./App.css";

type SettingsView = {
  has_api_key: boolean;
  download_dir: string;
};
type Player = { id:number; display_name:string; region:string; team_name:string; role:string; game_name:string; tag_line:string; enabled:boolean; source:string; puuid:string };
type MonitorLog = { created_at:string; level:string; message:string };
type MonitorSnapshot = { monitored_accounts:number; discovered_replays:number; downloaded_replays:number; pending_replays:number; failed_replays:number; recent_logs:MonitorLog[] };
type MatchParticipant = { puuid:string; riot_id:string; champion_name:string; team_id:number; kills:number; deaths:number; assists:number; damage:number; win:boolean };
type MatchSummary = { match_id:string; platform_id:string; game_start_timestamp:number; game_duration_seconds:number; game_version:string; queue_id:number; participants:MatchParticipant[] };
export default function App() {
  const [status, setStatus] = useState("未检查");
  const [apiKey, setApiKey] = useState("");
  const [downloadDir, setDownloadDir] = useState("replays");
  const [hasApiKey, setHasApiKey] = useState(false);
  const [settingsStatus, setSettingsStatus] = useState("");
  const [activePage, setActivePage] = useState<"monitor" | "query" | "players" | "settings">("monitor");
  const [players, setPlayers] = useState<Player[]>([]);
  const [playerQuery, setPlayerQuery] = useState("");
  const [playerMessage, setPlayerMessage] = useState("");
  const [manual, setManual] = useState({display_name:"", region:"KR", team_name:"", role:"", game_name:"", tag_line:""});
  const [expandedPlayer, setExpandedPlayer] = useState<string | null>(null);
  const [queryName, setQueryName] = useState("");
  const [searchInput, setSearchInput] = useState("");
  const [suggestedPlayers, setSuggestedPlayers] = useState<Player[]>([]);
  const [queryMatches, setQueryMatches] = useState<MatchSummary[]>([]);
  const [queryPage, setQueryPage] = useState(0);
  const [selectedPlayer, setSelectedPlayer] = useState<Player | null>(null);
  const [queryStatus, setQueryStatus] = useState("");
  const [queryLoading, setQueryLoading] = useState(false);
  const [queryContext, setQueryContext] = useState({ puuid: "", region: "", playerName: "", gameName: "", tagLine: "" });
  const [downloadStatus, setDownloadStatus] = useState<Record<string, string>>({});
  const [monitor, setMonitor] = useState<MonitorSnapshot>({ monitored_accounts:0, discovered_replays:0, downloaded_replays:0, pending_replays:0, failed_replays:0, recent_logs:[] });
  const [scanStatus, setScanStatus] = useState("");

  function applySettings(settings: SettingsView) {
    setHasApiKey(settings.has_api_key);
    setDownloadDir(settings.download_dir);
  }

  useEffect(() => {
    invoke<SettingsView>("get_settings")
      .then(applySettings)
      .catch(() => setSettingsStatus("读取失败"));
  }, []);

  async function loadMonitor() {
    try {
      const snapshot = await invoke<MonitorSnapshot>("get_monitor_snapshot");
      setMonitor(snapshot);
    } catch {
      setScanStatus("读取监控数据失败");
    }
  }

  useEffect(() => { loadMonitor(); }, []);

  function updateSearchInput(value: string) {
    setSearchInput(value);
    setQueryStatus("");
    setQueryMatches([]);
    setQueryPage(0);
    setSelectedPlayer(null);
    const hashIndex = value.indexOf("#");
    const lookup = (hashIndex > 0 ? value.slice(0, hashIndex) : value).trim();
    if (!lookup) {
      setSuggestedPlayers([]);
      return;
    }
    invoke<unknown>("list_player_accounts", { query: lookup })
      .then(result => setSuggestedPlayers(Array.isArray(result) ? (result as Player[]).slice(0, 5) : []))
      .catch(() => setSuggestedPlayers([]));
  }

  async function queryPlayer(name = searchInput) {
    const requestedName = name.trim();
    setQueryName(requestedName);
    setSearchInput(requestedName);
    setSuggestedPlayers([]);
    setQueryMatches([]);
    setQueryPage(0);
    setSelectedPlayer(null);
    if (!requestedName) {
      setQueryStatus("请输入选手名称");
      return;
    }
    setQueryLoading(true);
    setQueryStatus("查询中...");
    try {
      const hashIndex = requestedName.indexOf("#");
      const riotGameName = hashIndex > 0 ? requestedName.slice(0, hashIndex).trim() : "";
      const riotTagLine = hashIndex > 0 ? requestedName.slice(hashIndex + 1).trim() : "";
      const accounts = await invoke<unknown>("list_player_accounts", { query: riotGameName || requestedName });
      if (!Array.isArray(accounts)) {
        setQueryStatus("账号查询返回数据异常");
        return;
      }
      const playerAccounts = accounts as Player[];
      const player = playerAccounts.find(account => (riotTagLine ? account.game_name.toLocaleLowerCase() === riotGameName.toLocaleLowerCase() && account.tag_line.toLocaleLowerCase() === riotTagLine.toLocaleLowerCase() : account.display_name.toLocaleLowerCase() === requestedName.toLocaleLowerCase() || account.game_name.toLocaleLowerCase() === requestedName.toLocaleLowerCase())) || (riotTagLine ? { id: 0, display_name: riotGameName, region: "KR", team_name: "", role: "", game_name: riotGameName, tag_line: riotTagLine, enabled: true, source: "riot-id", puuid: "" } : undefined);
      if (!player) {
        setQueryStatus(`账号库中未找到 ${requestedName}`);
        return;
      }
      setSelectedPlayer(player);
      setQueryContext({ puuid: player.puuid, region: player.region, playerName: player.display_name, gameName: player.game_name, tagLine: player.tag_line });
      const matches = await invoke<MatchSummary[]>("get_player_matches", { puuid: player.puuid, region: player.region, gameName: player.game_name, tagLine: player.tag_line });
      setQueryMatches(Array.isArray(matches) ? matches : []);
      setQueryStatus(matches.length ? `找到最近 ${matches.length} 场对局` : "暂无历史对局");
    } catch (error) {
      setQueryStatus(typeof error === "string" ? error : "查询失败，请检查 Riot API Key");
    } finally {
      setQueryLoading(false);
    }
  }

  async function downloadMatch(matchId: string) {
    setDownloadStatus(current => ({ ...current, [matchId]: "下载中..." }));
    try {
      await invoke("download_player_match", { puuid: queryContext.puuid, region: queryContext.region, matchId, playerName: queryContext.playerName, gameName: queryContext.gameName, tagLine: queryContext.tagLine });
      setDownloadStatus(current => ({ ...current, [matchId]: "已下载" }));
    } catch (error) {
      setDownloadStatus(current => ({ ...current, [matchId]: typeof error === "string" ? error : "下载失败" }));
    }
  }

  function formatMatchTime(timestamp: number) { return timestamp ? new Date(timestamp).toLocaleString("zh-CN", { month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit" }) : "—"; }
  function queueName(queueId: number) { return queueId === 420 ? "单排/双排" : queueId === 440 ? "灵活组排" : "召唤师峡谷"; }
  function renderMatch(match: MatchSummary) {
    const blue = match.participants.filter(player => player.team_id === 100);
    const red = match.participants.filter(player => player.team_id === 200);
    const winningTeam = match.participants.find(player => player.win)?.team_id;
    const renderTeam = (players: MatchParticipant[], team: "blue" | "red") => <section>{players.map(player => <div className={`match-player-row ${team}`} key={`${match.match_id}-${player.puuid}`}><div className="champion-art">{player.champion_name.slice(0, 2)}</div><div className="player-identity"><strong>{player.riot_id}</strong><small>{player.champion_name}</small></div><b className="rank-badge">{player.team_id === 100 ? "蓝" : "红"}</b><span className="kda">{player.kills} / {player.deaths} / {player.assists}</span><div className="damage"><small>输出伤害</small><span>{(player.damage / 1000).toFixed(1)}k</span><i /></div></div>)}</section>;
    return <article className={`match-card ${winningTeam === 200 ? "red-win" : ""}`} key={match.match_id}><header className="match-card-header"><div><small># 对局 ID<strong>{match.match_id}</strong></small><small>结束时间<strong>{formatMatchTime(match.game_start_timestamp)}</strong></small><small>游戏模式<strong className="mode-tag">{queueName(match.queue_id)}</strong></small><small>对局时长<strong>{Math.floor(match.game_duration_seconds / 60)}分 {match.game_duration_seconds % 60}秒</strong></small></div><strong className="match-result">♜ {winningTeam === 200 ? "红色方胜利" : "蓝色方胜利"}</strong><button type="button" className="download-button" onClick={() => downloadMatch(match.match_id)} disabled={downloadStatus[match.match_id] === "下载中..."}>{downloadStatus[match.match_id] || "下载此局回放"}</button></header><div className="match-teams">{renderTeam(blue, "blue")}{renderTeam(red, "red")}</div></article>;
  }

  async function scanMonitor() {
    setScanStatus("扫描中...");
    try {
      const snapshot = await invoke<MonitorSnapshot>("scan_monitored_players");
      setMonitor(snapshot);
      setScanStatus("扫描完成");
    } catch (error) {
      setScanStatus(typeof error === "string" ? error : "扫描失败");
    }
  }

  async function checkConnection() {
    try {
      setStatus(await invoke<string>("health_check"));
    } catch {
      setStatus("连接失败");
    }
  }

  async function saveSettings() {
    try {
      const settings = await invoke<SettingsView>("save_settings", { apiKey, downloadDir });
      applySettings(settings);
      setApiKey("");
      setSettingsStatus("设置已保存");
    } catch {
      setSettingsStatus("保存失败");
    }
  }

  async function loadPlayers(query = playerQuery) { try { const result = await invoke<unknown>("list_player_accounts", { query }); setPlayers(Array.isArray(result) ? result as Player[] : []); setPlayerMessage(Array.isArray(result) ? "" : "账号查询返回数据异常"); } catch { setPlayerMessage("读取选手账号失败"); } }
  async function addPlayer() { try { await invoke("add_manual_player", { player: manual }); setManual({display_name:"",region:"KR",team_name:"",role:"",game_name:"",tag_line:""}); setPlayerMessage("已添加选手账号"); await loadPlayers(); } catch { setPlayerMessage("添加失败，请检查必填项"); } }
  const visualPlayers = players.length ? players : [
    { id: 1, display_name: "Faker", region: "LCK", team_name: "T1", role: "MID", game_name: "hide on bush", tag_line: "KR1", enabled: true, source: "starz-public", puuid: "" },
    { id: 2, display_name: "Chovy", region: "LCK", team_name: "Gen.G", role: "MID", game_name: "Chovy", tag_line: "KR1", enabled: true, source: "starz-public", puuid: "" },
    { id: 3, display_name: "Ruler", region: "LCK", team_name: "Gen.G", role: "BOT", game_name: "Ruler", tag_line: "KR1", enabled: true, source: "starz-public", puuid: "" },
    { id: 4, display_name: "Zeus", region: "LCK", team_name: "HLE", role: "TOP", game_name: "Zeus", tag_line: "KR1", enabled: true, source: "starz-public", puuid: "" },
  ];
  const teamGroups = Object.values(visualPlayers.reduce<Record<string, { name: string; region: string; players: Array<{ player: typeof visualPlayers[number]; accounts: typeof visualPlayers }>}>>((groups, player) => { const key = player.team_name || "自由人"; groups[key] ??= { name: key, region: player.region, players: [] }; const existing = groups[key].players.find(item => item.player.display_name === player.display_name); if (existing) existing.accounts.push(player); else groups[key].players.push({ player, accounts: [player] }); return groups; }, {}));
  const roleIcon = (role: string) => ({ TOP: "top", JUG: "jungle", JUNGLE: "jungle", MID: "mid", BOT: "bottom", ADC: "bottom", SUP: "support", SUPPORT: "support" }[role.toUpperCase()] || "support");
  const teamLogo = (name: string) => `/assets/starz/${name.replace(/[^A-Za-z0-9_-]/g, "_")}.png`;
  const totalQueryPages = Math.max(1, Math.ceil(queryMatches.length / 10));
  const visibleMatches = queryMatches.slice(queryPage * 10, queryPage * 10 + 10);

  return (
    <main className="app-shell">
      <header className={`topbar ${activePage === "players" ? "player-topbar" : ""}`}>
        <div className="brand"><div className="brand-mark"><Trophy aria-hidden="true" /></div><div><strong>{activePage === "players" ? "KR REPLAY ARCHIVE" : "KR REPLAY ARCHIVE"}</strong><span>{activePage === "players" ? "英雄联盟职业选手（韩服）账号数据库" : "英雄联盟职业选手对局追踪系统"}</span></div></div>
        <nav aria-label="主导航"><button type="button" className={`nav-link ${activePage === "monitor" ? "active" : ""}`} onClick={() => setActivePage("monitor")}><Trophy aria-hidden="true" />监控中心</button><button type="button" className={`nav-link ${activePage === "query" ? "active" : ""}`} onClick={() => setActivePage("query")}><UserSearch aria-hidden="true" />选手对局查询</button><button type="button" className={`nav-link ${activePage === "players" ? "active" : ""}`} onClick={() => { setActivePage("players"); loadPlayers(""); }}><Users aria-hidden="true" />选手账号库</button><button type="button" className={`nav-link ${activePage === "settings" ? "active" : ""}`} onClick={() => setActivePage("settings")}><Settings aria-hidden="true" />设置</button></nav>
        {activePage === "players" && <div className="player-header-actions"><div className="player-search"><Search aria-hidden="true" /><input aria-label="搜索选手账号" placeholder="检索选手或账号..." value={playerQuery} onChange={e => setPlayerQuery(e.currentTarget.value)} onKeyDown={e => { if (e.key === "Enter") loadPlayers(); }} />{playerQuery && <button type="button" onClick={() => setPlayerQuery("")}><X /></button>}</div><button type="button" className="player-search-submit" onClick={() => loadPlayers()}>搜索</button><div className="region-select"><select aria-label="赛区筛选"><option>全部赛区</option><option>LCK</option><option>LPL</option></select><ChevronDown /></div><button type="button" className="add-player-top" onClick={addPlayer}>添加选手</button></div>}
      </header>

      {activePage === "monitor" && <section className="monitor-page" aria-label="监控中心"><div className="page-heading"><div><h1><Grid2X2 aria-hidden="true" />监控中心</h1><p>LOCAL REPLAY MONITORING CONSOLE</p></div><button type="button" className="monitor-toggle" onClick={scanMonitor}>手动扫描</button></div><div className="monitor-stats"><article><small>监控账号</small><strong>{monitor.monitored_accounts}</strong><span>启用账号</span></article><article><small>发现对局</small><strong>{monitor.discovered_replays}</strong><span>本地记录</span></article><article><small>下载成功</small><strong>{monitor.downloaded_replays}</strong><span>已归档</span></article><article><small>待处理</small><strong>{monitor.pending_replays}</strong><span>待下载</span></article></div><section className="monitor-panel"><header><h2>回放下载状态</h2><span>本地数据库</span></header><div className="download-summary"><span>已下载 <b>{monitor.downloaded_replays}</b></span><span>待处理 <b>{monitor.pending_replays}</b></span><span>失败 <b className="danger">{monitor.failed_replays}</b></span></div></section><section className="monitor-panel monitor-logs"><header><h2>运行日志</h2><span>最近事件</span></header>{monitor.recent_logs.length ? monitor.recent_logs.map((log, index) => <div className="log-line" key={`${log.created_at}-${index}`}><time>{log.created_at}</time><b className={log.level === "ERROR" ? "log-warn" : "log-ok"}>{log.level}</b><span>{log.message}</span></div>) : <p>暂无监控日志</p>}<p aria-live="polite">状态：{scanStatus || status}</p></section></section>}

      {activePage === "query" && <section className="query-page" aria-label="选手对局查询"><div className="query-heading"><div className="query-title"><Grid2X2 aria-hidden="true" /><div><h1>选手对局查询</h1><p>PROFESSIONAL PLAYER DATA EXPLORER</p></div></div></div><div className="query-search"><Search aria-hidden="true" /><input aria-label="查询选手名称" placeholder="输入选手名称，如 ShowMaker、Faker..." value={searchInput} onChange={e => updateSearchInput(e.currentTarget.value)} onKeyDown={e => { if (e.key === "Enter") queryPlayer(); }} />{searchInput && <button type="button" className="query-clear" aria-label="清除搜索" onClick={() => updateSearchInput("")}><X /></button>}<button type="button" onClick={() => queryPlayer()} disabled={queryLoading}>{queryLoading ? "查询中..." : "搜索"}</button></div>{suggestedPlayers.length > 0 && <section className="query-suggestions" aria-label="账号匹配结果">{suggestedPlayers.map(player => <button type="button" key={player.id} onClick={() => { setSearchInput(`${player.game_name}#${player.tag_line}`); setSuggestedPlayers([]); }}><strong>{player.game_name}#{player.tag_line} <span>★</span></strong><small>{player.display_name} · {player.team_name || "自由人"} · {player.region}</small></button>)}</section>}{selectedPlayer && <section className="query-player-selection" aria-label="已匹配选手"><div className="query-player-icon"><UserSearch aria-hidden="true" /></div><div><strong>{selectedPlayer.display_name}</strong><span>{selectedPlayer.game_name}#{selectedPlayer.tag_line}</span><small>{selectedPlayer.team_name || "自由人"} · {selectedPlayer.region}</small></div></section>}<p className="hot-label">热门选手 · 点击快速查询</p><div className="hot-players">{["Faker · T1", "ShowMaker · DK", "Peyz · T1", "Bin · BLG", "Knight · BLG", "Chovy · GEN", "Oner · T1", "Viper · BLG", "Taeyoon · BFX", "xiaohuangren · 自由人", "Rookie · IG", "Doran · T1", "JackeyLove · TES", "Tarzan · AL", "Meiko · IG", "369 · TES", "Jwei · EDG", "Zeus · HLE", "Ruler · GEN", "GALA · JDG"].map(name => <button type="button" key={name} onClick={() => queryPlayer(name.split(" · ")[0])} disabled={queryLoading}><span>★</span>{name}</button>)}</div>{queryMatches.length ? <><header className="query-match-heading"><h2>{selectedPlayer?.display_name.toUpperCase() || queryName} · 近30天 {queryMatches.length} 场对局</h2><span>第 {queryPage + 1} / {totalQueryPages} 页</span></header><section className="match-panel" aria-label="对局列表">{visibleMatches.map(renderMatch)}</section><div className="query-pagination"><button type="button" onClick={() => setQueryPage(page => page - 1)} disabled={queryPage === 0}>上一页</button><span>第 {queryPage + 1} / {totalQueryPages} 页</span><button type="button" onClick={() => setQueryPage(page => page + 1)} disabled={queryPage + 1 >= totalQueryPages}>下一页</button></div></> : <section className="query-empty"><UserSearch aria-hidden="true" /><h2>{queryStatus || "搜索选手名称，查看对局记录"}</h2><p>或点击上方热门选手快速查询</p></section>}</section>}

      {activePage === "players" && <section className="player-page" aria-label="选手账号库"><main className="player-database"><div className="database-heading"><Grid2X2 aria-hidden="true" /><div><h2>职业选手（韩服）账号数据库</h2><p>Professional Player Database</p></div><span /></div><p aria-live="polite">{playerMessage}</p><div className="team-grid">{teamGroups.map(team => <article className="team-card" key={team.name}><header><div className="team-logo"><img src={teamLogo(team.name)} alt="" onError={e => { e.currentTarget.style.display = "none"; }} /><span>{team.name.slice(0, 3).toUpperCase()}</span></div><div className="team-heading"><h3>{team.name}</h3><b>{team.region}</b></div></header><div className="team-players">{team.players.map(({ player, accounts }) => { const key = `${team.name}:${player.display_name}`; return <div className="directory-player-wrap" key={key}><div className={`directory-player ${expandedPlayer === key ? "expanded" : ""}`} onClick={() => setExpandedPlayer(expandedPlayer === key ? null : key)}><div className="directory-player-main"><img className="role-icon" src={`/assets/starz/${roleIcon(player.role)}.png`} alt={player.role} /><strong>{player.display_name}</strong>{accounts.length > 1 && <em>{accounts.length} 个账号</em>}</div><button type="button" aria-label={`切换 ${player.display_name} 监控`} onClick={async e=>{e.stopPropagation();await invoke("set_player_enabled",{id:player.id,enabled:!player.enabled});loadPlayers()}}>{player.enabled ? "★" : "☆"}</button><ChevronDown className="directory-chevron" /></div>{expandedPlayer === key && <div className="account-details">{accounts.map(account => <button type="button" className="account-detail-card" key={account.id} onClick={() => navigator.clipboard?.writeText(`${account.game_name}#${account.tag_line}`)}><span className="account-detail-name">{account.game_name}<b>#{account.tag_line}</b></span><small>点击复制 ID</small><span className="account-external"><ExternalLink /></span></button>)}</div>}</div>; })}</div></article>)}</div></main></section>}

      {activePage === "settings" && (
          <section className="starz-page" aria-label="设置"><div className="page-heading"><div><h1><Settings aria-hidden="true" />设置</h1><p>APPLICATION PREFERENCES</p></div></div>
          <section className="starz-panel settings-panel">
            <h2>设置</h2>
            <p>管理本地回放归档的自定义选项。</p>
            <section className="settings" aria-label="设置">
              <label>
                Riot API Key
                <input type="password" value={apiKey} onChange={(event) => setApiKey(event.currentTarget.value)} placeholder="留空则保留当前 Key" />
              </label>
              <p>API Key：{hasApiKey ? "已配置" : "未配置"}</p>
              <label>
                回放根目录
                <input aria-label="回放根目录" value={downloadDir} onChange={(event) => setDownloadDir(event.currentTarget.value)} />
              </label>
              <button type="button" onClick={saveSettings}>保存设置</button>
              <button type="button" onClick={checkConnection}>检查连接</button>
              <p aria-live="polite">{settingsStatus}</p>
              <p aria-live="polite">状态：{status}</p>
            </section>
          </section>
          </section>
      )}
    </main>
  );
}
