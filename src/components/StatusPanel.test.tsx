import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { EngineStatus } from "../types";
import { StatusPanel, type StatusPanelProps } from "./StatusPanel";

const NOW = 1_800_000_000_000;

function status(over: Partial<EngineStatus> = {}): EngineStatus {
  return {
    state: "running",
    version: "v1.76.0-gigexpand",
    rcUrl: "http://127.0.0.1:41234/",
    pid: 4242,
    startedAtMs: NOW - 125_000,
    uptimeSecs: 125,
    restartCount: 2,
    consecutiveFailures: 0,
    nextRestartInMs: null,
    lastError: null,
    ...over,
  };
}

function setup(over: Partial<StatusPanelProps> = {}) {
  const props: StatusPanelProps = {
    status: status(),
    now: NOW,
    busy: false,
    error: null,
    onStart: vi.fn(),
    onStop: vi.fn(),
    onRestart: vi.fn(),
    ...over,
  };
  render(<StatusPanel {...props} />);
  return props;
}

const button = (name: string) => screen.getByRole("button", { name });

describe("StatusPanel", () => {
  it("shows a running engine with its details", () => {
    setup();
    expect(screen.getByRole("status")).toHaveTextContent("Running");
    expect(screen.getByTestId("engine-version")).toHaveTextContent("v1.76.0-gigexpand");
    expect(screen.getByTestId("engine-address")).toHaveTextContent("http://127.0.0.1:41234/");
    expect(screen.getByTestId("engine-uptime")).toHaveTextContent("2 min 05 s");
    expect(screen.getByTestId("engine-restarts")).toHaveTextContent("2");
    expect(document.querySelector(".status-light")).toHaveClass("status-running");
  });

  it("never shows credentials in the address", () => {
    setup();
    expect(screen.getByTestId("engine-address").textContent).not.toMatch(/@|pass/i);
  });

  it("enables only the buttons that make sense while running", () => {
    setup();
    expect(button("Start")).toBeDisabled();
    expect(button("Stop")).toBeEnabled();
    expect(button("Restart")).toBeEnabled();
  });

  it("offers Start when stopped and shows no uptime", () => {
    setup({ status: status({ state: "stopped", version: null, rcUrl: null, pid: null, startedAtMs: null }) });
    expect(screen.getByRole("status")).toHaveTextContent("Stopped");
    expect(button("Start")).toBeEnabled();
    expect(button("Stop")).toBeDisabled();
    expect(button("Restart")).toBeDisabled();
    expect(screen.getByTestId("engine-uptime")).toHaveTextContent("–");
    expect(document.querySelector(".status-light")).toHaveClass("status-stopped");
  });

  it("explains a crash and the scheduled restart", () => {
    setup({
      status: status({
        state: "crashed",
        pid: null,
        startedAtMs: null,
        lastError: "engine exited unexpectedly (signal: 9)",
        nextRestartInMs: 4000,
      }),
    });
    expect(screen.getByRole("status")).toHaveTextContent("Stopped unexpectedly");
    expect(screen.getByTestId("engine-error")).toHaveTextContent("engine exited unexpectedly (signal: 9) Trying again in 4 s.");
    expect(button("Start")).toBeEnabled();
    expect(button("Stop")).toBeEnabled();
    expect(document.querySelector(".status-light")).toHaveClass("status-crashed");
  });

  it("uses a distinct light for an unhealthy engine", () => {
    setup({ status: status({ state: "unhealthy" }) });
    expect(screen.getByRole("status")).toHaveTextContent("Not responding");
    expect(document.querySelector(".status-light")).toHaveClass("status-unhealthy");
  });

  it("calls the handlers", async () => {
    const user = userEvent.setup();
    const props = setup();
    await user.click(button("Stop"));
    await user.click(button("Restart"));
    expect(props.onStop).toHaveBeenCalledOnce();
    expect(props.onRestart).toHaveBeenCalledOnce();
    expect(props.onStart).not.toHaveBeenCalled();
  });

  it("disables all buttons while busy and shows command errors", () => {
    setup({ busy: true, error: "the engine supervisor is not running" });
    for (const name of ["Start", "Stop", "Restart"]) expect(button(name)).toBeDisabled();
    expect(screen.getByRole("alert")).toHaveTextContent("the engine supervisor is not running");
  });

  it("shows a loading state before the first status arrives", () => {
    setup({ status: null });
    expect(screen.getByRole("status")).toHaveTextContent("Loading…");
  });
});
