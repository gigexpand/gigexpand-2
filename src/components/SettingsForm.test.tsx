import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { Settings } from "../types";
import { SettingsForm } from "./SettingsForm";

const defaults: Settings = {
  schemaVersion: 1,
  driveLetter: "G",
  driveLabel: "GigExpand",
  chunkSizeMib: 256,
  cacheDir: "C:\\Users\\me\\AppData\\Local\\io.github.gigexpand.desktop\\engine-cache",
  cacheMaxSizeGib: 10,
  startEngineOnLaunch: true,
};

describe("SettingsForm", () => {
  it("shows the current settings with accessible labels", () => {
    render(<SettingsForm settings={defaults} onSave={vi.fn()} />);
    expect(screen.getByLabelText("Drive letter")).toHaveValue("G");
    expect(screen.getByLabelText("Drive name")).toHaveValue("GigExpand");
    expect(screen.getByLabelText("Chunk size (MiB)")).toHaveValue(256);
    expect(screen.getByLabelText("Cache size limit (GiB)")).toHaveValue(10);
    expect(screen.getByLabelText("Start the engine when GigExpand opens")).toBeChecked();
  });

  it("saves the edited settings", async () => {
    const user = userEvent.setup();
    const onSave = vi.fn(async (s: Settings) => ({ settings: s, restartRequired: false }));
    render(<SettingsForm settings={defaults} onSave={onSave} />);
    await user.selectOptions(screen.getByLabelText("Drive letter"), "K");
    await user.clear(screen.getByLabelText("Drive name"));
    await user.type(screen.getByLabelText("Drive name"), "My Cloud");
    await user.click(screen.getByLabelText("Start the engine when GigExpand opens"));
    await user.click(screen.getByRole("button", { name: "Save settings" }));
    expect(onSave).toHaveBeenCalledWith({
      ...defaults,
      driveLetter: "K",
      driveLabel: "My Cloud",
      startEngineOnLaunch: false,
    });
    expect(await screen.findByText("Settings saved.")).toBeInTheDocument();
  });

  it("asks for an engine restart when the cache folder changed", async () => {
    const user = userEvent.setup();
    const onSave = vi.fn(async (s: Settings) => ({ settings: s, restartRequired: true }));
    render(<SettingsForm settings={defaults} onSave={onSave} />);
    await user.click(screen.getByRole("button", { name: "Save settings" }));
    expect(await screen.findByText(/Restart the engine/)).toBeInTheDocument();
  });

  it("shows field errors from the back end next to the field", async () => {
    const user = userEvent.setup();
    const onSave = vi.fn(async () => {
      throw {
        code: "invalid",
        message: "Some settings are not valid.",
        fields: [{ field: "driveLabel", message: "Enter a drive name." }],
      };
    });
    render(<SettingsForm settings={defaults} onSave={onSave} />);
    await user.clear(screen.getByLabelText("Drive name"));
    await user.click(screen.getByRole("button", { name: "Save settings" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Some settings are not valid.");
    const input = screen.getByLabelText("Drive name");
    expect(input).toHaveAttribute("aria-invalid", "true");
    expect(input).toHaveAccessibleDescription("Enter a drive name.");
  });
});
