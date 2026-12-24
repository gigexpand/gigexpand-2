import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "./App";
import type { Api } from "./api";
import type { AppInfo, EngineStatus, Settings } from "./types";

const stopped: EngineStatus = {
  state: "stopped",
  version: null,
  rcUrl: null,
  pid: null,
  startedAtMs: null,
  uptimeSecs: null,
  restartCount: 0,
  consecutiveFailures: 0,
  nextRestartInMs: null,
  lastError: null,
};
const running: EngineStatus = {
  ...stopped,
  state: "running",
  version: "v1.76.0-gigexpand",
  rcUrl: "http://127.0.0.1:5000/",
  pid: 7,
  startedAtMs: Date.now(),
  uptimeSecs: 0,
};
const settings: Settings = {
  schemaVersion: 1,
  driveLetter: "G",
  driveLabel: "GigExpand",
  chunkSizeMib: 256,
  cacheDir: "/tmp/cache",
  cacheMaxSizeGib: 10,
  startEngineOnLaunch: true,
};
const info = { version: "0.1.0", logDir: "/home/me/.local/share/gigexpand/logs", settingsWarning: null } as AppInfo;

function fakeApi() {
  let emit: (s: EngineStatus) => void = () => undefined;
  const api = {
    appInfo: vi.fn(async () => info),
    engineStatus: vi.fn(async () => stopped),
    engineStart: vi.fn(async () => ({ ...stopped, state: "starting" as const })),
    engineStop: vi.fn(async () => stopped),
    engineRestart: vi.fn(async () => running),
    getSettings: vi.fn(async () => settings),
    updateSettings: vi.fn(async (s: Settings) => ({ settings: s, restartRequired: false })),
    openLogFolder: vi.fn(async () => info.logDir),
    onEngineStatus: vi.fn(async (cb: (s: EngineStatus) => void) => {
      emit = cb;
      return () => undefined;
    }),
  } satisfies Api;
  return { api, emit: (s: EngineStatus) => emit(s) };
}

describe("App", () => {
  it("loads status, settings and the log folder", async () => {
    const { api } = fakeApi();
    render(<App api={api} />);
    expect(await screen.findByText("Stopped")).toBeInTheDocument();
    expect(screen.getByRole("img", { name: "GigExpand" })).toBeInTheDocument();
    expect(screen.getByTestId("log-dir")).toHaveTextContent(info.logDir);
    expect(await screen.findByLabelText("Drive name")).toHaveValue("GigExpand");
  });

  it("starts the engine and follows status events", async () => {
    const user = userEvent.setup();
    const { api, emit } = fakeApi();
    render(<App api={api} />);
    await screen.findByText("Stopped");
    await user.click(screen.getByRole("button", { name: "Start" }));
    expect(api.engineStart).toHaveBeenCalledOnce();
    expect(await screen.findByText("Starting…")).toBeInTheDocument();
    act(() => emit(running));
    await waitFor(() => expect(screen.getByRole("status")).toHaveTextContent("Running"));
    expect(screen.getByTestId("engine-version")).toHaveTextContent("v1.76.0-gigexpand");
  });

  it("reports a back end that can't be reached", async () => {
    const { api } = fakeApi();
    api.appInfo.mockRejectedValueOnce("IPC unavailable");
    render(<App api={api} />);
    expect(await screen.findByRole("alert")).toHaveTextContent("IPC unavailable");
  });

  it("opens the log folder", async () => {
    const user = userEvent.setup();
    const { api } = fakeApi();
    render(<App api={api} />);
    await user.click(await screen.findByRole("button", { name: "Open log folder" }));
    await waitFor(() => expect(api.openLogFolder).toHaveBeenCalledOnce());
  });
});
