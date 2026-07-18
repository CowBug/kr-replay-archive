import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";
import App from "./App";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock("@tauri-apps/api/core", () => ({ invoke }));

function openSettings() {
  fireEvent.click(screen.getByRole("button", { name: "设置" }));
}

beforeEach(() => {
  invoke.mockReset();
  invoke.mockImplementation((command: string) => {
    if (command === "get_settings") {
      return Promise.resolve({ has_api_key: false, download_dir: "replays" });
    }
    return Promise.resolve("ok");
  });
});

test("点击检查连接后显示 Rust 返回的状态", async () => {
  render(<App />);
  openSettings();
  fireEvent.click(screen.getByRole("button", { name: "检查连接" }));
  expect(await screen.findByText("状态：ok")).toBeInTheDocument();
});

test("检查连接失败时显示失败状态", async () => {
  invoke.mockImplementation((command: string) => {
    if (command === "get_settings") {
      return Promise.resolve({ has_api_key: false, download_dir: "replays" });
    }
    return Promise.reject(new Error("unavailable"));
  });
  render(<App />);
  openSettings();
  fireEvent.click(screen.getByRole("button", { name: "检查连接" }));
  expect(await screen.findByText("状态：连接失败")).toBeInTheDocument();
});

test("读取设置时不回显 API Key", async () => {
  invoke.mockImplementation((command: string) => {
    if (command === "get_settings") {
      return Promise.resolve({ has_api_key: true, download_dir: "D:/replays", api_key: "secret-key" });
    }
    return Promise.resolve("ok");
  });
  render(<App />);
  openSettings();
  expect(await screen.findByText("API Key：已配置")).toBeInTheDocument();
  expect(screen.getByLabelText("Riot API Key")).toHaveValue("");
  expect(screen.queryByDisplayValue("secret-key")).not.toBeInTheDocument();
});

test("保存设置时将新值传给 Rust Command", async () => {
  invoke.mockImplementation((command: string) => {
    if (command === "get_settings") {
      return Promise.resolve({ has_api_key: false, download_dir: "replays" });
    }
    if (command === "save_settings") {
      return Promise.resolve({ has_api_key: true, download_dir: "D:/replays" });
    }
    return Promise.resolve("ok");
  });
  render(<App />);
  openSettings();
  await screen.findByLabelText("Riot API Key");
  fireEvent.change(screen.getByLabelText("Riot API Key"), { target: { value: "new-key" } });
  fireEvent.change(screen.getByLabelText("回放根目录"), { target: { value: "D:/replays" } });
  fireEvent.click(screen.getByRole("button", { name: "保存设置" }));
  expect(await screen.findByText("设置已保存")).toBeInTheDocument();
  expect(invoke).toHaveBeenCalledWith("save_settings", { apiKey: "new-key", downloadDir: "D:/replays" });
});

test("默认进入监控中心", async () => {
  render(<App />);

  expect(screen.getByRole("heading", { name: "监控中心" })).toBeInTheDocument();
  expect(screen.getByText("LOCAL REPLAY MONITORING CONSOLE")).toBeInTheDocument();
  expect(screen.queryByRole("heading", { name: "监控账号" })).not.toBeInTheDocument();
});

test("可进入选手对局查询页面", () => {
  render(<App />);

  fireEvent.click(screen.getAllByRole("button", { name: "选手对局查询" })[0]);

  expect(screen.getByRole("heading", { name: "选手对局查询" })).toBeInTheDocument();
  expect(screen.getByLabelText("查询选手名称")).toBeInTheDocument();
});

test("选手账号库只有点击搜索才查询", () => {
  invoke.mockImplementation((command: string) => {
    if (command === "get_settings") return Promise.resolve({ has_api_key: false, download_dir: "replays" });
    if (command === "list_player_accounts") return Promise.resolve([]);
    return Promise.resolve("ok");
  });
  render(<App />);
  fireEvent.click(screen.getAllByRole("button", { name: "选手账号库" })[0]);
  const callsBeforeTyping = invoke.mock.calls.filter(([command]) => command === "list_player_accounts").length;
  fireEvent.change(screen.getByLabelText("搜索选手账号"), { target: { value: "Faker" } });
  expect(invoke.mock.calls.filter(([command]) => command === "list_player_accounts")).toHaveLength(callsBeforeTyping);
  fireEvent.click(screen.getByRole("button", { name: "搜索" }));
  expect(invoke).toHaveBeenCalledWith("list_player_accounts", { query: "Faker" });
});

test("账号搜索返回异常数据时页面不黑屏", async () => {
  invoke.mockImplementation((command: string) => {
    if (command === "get_settings") return Promise.resolve({ has_api_key: false, download_dir: "replays" });
    if (command === "list_player_accounts") return Promise.resolve(null);
    return Promise.resolve("ok");
  });
  render(<App />);
  fireEvent.click(screen.getAllByRole("button", { name: "选手账号库" })[0]);
  fireEvent.change(screen.getByLabelText("搜索选手账号"), { target: { value: "Faker" } });
  fireEvent.click(screen.getByRole("button", { name: "搜索" }));
  expect(await screen.findByRole("heading", { name: "职业选手（韩服）账号数据库" })).toBeInTheDocument();
});

test("选择选手后调用 Riot 回放查询并显示对局 URL", async () => {
  invoke.mockImplementation((command: string) => {
    if (command === "get_settings") return Promise.resolve({ has_api_key: true, download_dir: "data/replays" });
    if (command === "get_monitor_snapshot") return Promise.resolve({ monitored_accounts: 1, discovered_replays: 0, downloaded_replays: 0, pending_replays: 0, failed_replays: 0, recent_logs: [] });
    if (command === "list_player_accounts") return Promise.resolve([{ id: 1, display_name: "Faker", region: "KR", team_name: "T1", role: "MID", game_name: "hide on bush", tag_line: "KR1", puuid: "puuid-faker", enabled: true, source: "manual" }]);
    if (command === "get_player_matches") return Promise.resolve([{ match_id: "KR_123456789", platform_id: "KR", game_start_timestamp: 1750000000000, game_duration_seconds: 1935, game_version: "15.12.1", queue_id: 420, participants: [{ puuid: "puuid-faker", riot_id: "hide on bush", champion_name: "Ahri", team_id: 100, kills: 8, deaths: 2, assists: 11, damage: 31200, win: true }] }]);
    return Promise.resolve("ok");
  });
  render(<App />);
  fireEvent.click(screen.getAllByRole("button", { name: "选手对局查询" })[0]);
  fireEvent.click(screen.getByRole("button", { name: /Faker · T1/ }));

  expect(await screen.findByText("KR_123456789")).toBeInTheDocument();
  expect(screen.getByText("hide on bush")).toBeInTheDocument();
  expect(invoke).toHaveBeenCalledWith("get_player_matches", { puuid: "puuid-faker", region: "KR", gameName: "hide on bush", tagLine: "KR1" });
  fireEvent.click(screen.getByRole("button", { name: "下载此局回放" }));
  expect(await screen.findByRole("button", { name: "已下载" })).toBeInTheDocument();
  expect(invoke).toHaveBeenCalledWith("download_player_match", { puuid: "puuid-faker", region: "KR", matchId: "KR_123456789", playerName: "Faker", gameName: "hide on bush", tagLine: "KR1" });
});

test("手动输入完整 Riot ID 时不依赖账号库也能查询", async () => {
  invoke.mockImplementation((command: string, args?: { query?: string }) => {
    if (command === "get_settings") return Promise.resolve({ has_api_key: true, download_dir: "replays" });
    if (command === "get_monitor_snapshot") return Promise.resolve({ monitored_accounts: 0, discovered_replays: 0, downloaded_replays: 0, pending_replays: 0, failed_replays: 0, recent_logs: [] });
    if (command === "list_player_accounts") {
      expect(args).toEqual({ query: "aierlanlaozhu" });
      return Promise.resolve([]);
    }
    if (command === "get_player_matches") return Promise.resolve([]);
    return Promise.resolve("ok");
  });
  render(<App />);
  fireEvent.click(screen.getAllByRole("button", { name: "选手对局查询" })[0]);
  fireEvent.change(screen.getByLabelText("查询选手名称"), { target: { value: "aierlanlaozhu#KR1" } });
  fireEvent.click(screen.getByRole("button", { name: "搜索" }));
  expect(await screen.findByText("暂无历史对局")).toBeInTheDocument();
  expect(invoke).toHaveBeenCalledWith("get_player_matches", { puuid: "", region: "KR", gameName: "aierlanlaozhu", tagLine: "KR1" });
});

test("Riot ID 查询会显示账号库中的职业选手名", async () => {
  invoke.mockImplementation((command: string) => {
    if (command === "get_settings") return Promise.resolve({ has_api_key: true, download_dir: "replays" });
    if (command === "get_monitor_snapshot") return Promise.resolve({ monitored_accounts: 0, discovered_replays: 0, downloaded_replays: 0, pending_replays: 0, failed_replays: 0, recent_logs: [] });
    if (command === "list_player_accounts") return Promise.resolve([{ id: 1, display_name: "Faker", region: "KR", team_name: "T1", role: "MID", game_name: "hide on bush", tag_line: "KR1", puuid: "puuid-faker", enabled: true, source: "manual" }]);
    if (command === "get_player_matches") return Promise.resolve([]);
    return Promise.resolve("ok");
  });
  render(<App />);
  fireEvent.click(screen.getAllByRole("button", { name: "选手对局查询" })[0]);
  fireEvent.change(screen.getByLabelText("查询选手名称"), { target: { value: "Hide on bush#KR1" } });
  fireEvent.click(screen.getByRole("button", { name: "搜索" }));
  expect(await screen.findByText("暂无历史对局")).toBeInTheDocument();
  expect(screen.getByRole("region", { name: "已匹配选手" })).toHaveTextContent("Faker");
  expect(screen.getByRole("region", { name: "已匹配选手" })).toHaveTextContent("hide on bush#KR1");
});

test("输入时只显示本地匹配，不触发对局查询", async () => {
  invoke.mockImplementation((command: string) => {
    if (command === "get_settings") return Promise.resolve({ has_api_key: false, download_dir: "replays" });
    if (command === "get_monitor_snapshot") return Promise.resolve({ monitored_accounts: 0, discovered_replays: 0, downloaded_replays: 0, pending_replays: 0, failed_replays: 0, recent_logs: [] });
    if (command === "list_player_accounts") return Promise.resolve([{ id: 1, display_name: "Faker", region: "KR", team_name: "T1", role: "MID", game_name: "hide on bush", tag_line: "KR1", puuid: "puuid-faker", enabled: true, source: "manual" }]);
    return Promise.resolve([]);
  });
  render(<App />);
  fireEvent.click(screen.getAllByRole("button", { name: "选手对局查询" })[0]);
  fireEvent.change(screen.getByLabelText("查询选手名称"), { target: { value: "Hide on bush#KR1" } });
  expect(await screen.findByRole("button", { name: /hide on bush.*KR1/ })).toBeInTheDocument();
  expect(screen.getByText("搜索选手名称，查看对局记录")).toBeInTheDocument();
  expect(invoke).not.toHaveBeenCalledWith("get_player_matches", expect.anything());
});

test("设置入口承载现有本地设置功能", async () => {
  render(<App />);

  openSettings();

  expect(await screen.findByLabelText("Riot API Key")).toBeInTheDocument();
  expect(screen.getAllByRole("heading", { name: "设置" })).toHaveLength(2);
});

test("STARZ 控件图标不替代中文可访问名称", () => {
  render(<App />);

  for (const name of ["监控中心", "选手账号库", "设置", "选手对局查询"]) {
    expect(screen.getAllByRole("button", { name })[0].querySelector("svg")).toBeInTheDocument();
  }
});
