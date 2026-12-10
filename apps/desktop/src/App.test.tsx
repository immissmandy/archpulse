// @vitest-environment jsdom
import React from "react";
import { beforeEach, afterEach, describe, it, expect, vi } from "vitest";
import {
  render,
  screen,
  fireEvent,
  waitFor,
  cleanup,
} from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import App from "./App";
import i18n, { resources } from "./i18n";
import { useApp, defaults } from "./store";
import { bytes } from "./api";
import type { Snapshot, Task } from "./types";
const native = vi.hoisted(() => ({
  enabled: true,
  invoke: vi.fn(),
  listen: vi.fn(async () => () => {}),
}));
vi.mock("@tauri-apps/api/core", () => ({
  isTauri: () => native.enabled,
  invoke: native.invoke,
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: native.listen }));
vi.mock("./Charts", () => ({
  default: () => React.createElement("div", { "data-testid": "chart" }),
}));
const sample: Snapshot = {
  timestamp: 100,
  distribution: "Fixture Linux",
  kernel: "fixture-kernel",
  hostname: "fixture-host",
  desktop: "Fixture",
  session: "test",
  cpu_model: "Fixture CPU",
  cpu: 12.5,
  cores: [12.5],
  frequency: 3000,
  uptime: 3600,
  memory: { MemTotal: 8 * 1024 ** 3, MemAvailable: 4 * 1024 ** 3 },
  pressure: "some avg10=0.00",
  swap: "Filename Type Size Used Priority",
  volumes: [
    {
      name: "fixture",
      mount: "/",
      filesystem: "fixturefs",
      total: 1000,
      available: 500,
      removable: false,
    },
  ],
  processes: [
    {
      pid: 42,
      start_time: 1,
      identity: "12345",
      can_signal: true,
      parent: null,
      name: "fixture-process",
      cpu: 5,
      memory: 1024,
      status: "Sleeping",
      user: "1000",
      executable: "/fixture",
    },
  ],
  sensors: [],
  gpus: [],
  networks: [],
  batteries: [],
  hardware: {},
  capabilities: [],
};
const plan = {
  id: "fixture-plan",
  root: "/fixture/cache",
  created_at: 100,
  examined: 1,
  estimated_bytes: 4096,
  risk: "Safe",
  reversible: false,
  files: [
    {
      name: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.png",
      bytes: 12,
      allocated: 4096,
    },
  ],
};
const task: Task = {
  id: "fixture-scan",
  status: "Completed",
  completed_steps: 6,
  total_steps: 6,
  examined: 1,
  warnings: [],
  result: { thumbnail_plan: plan },
  error: null,
};
beforeEach(async () => {
  native.enabled = true;
  native.invoke.mockReset();
  native.invoke.mockImplementation(async (command: string) => {
    switch (command) {
      case "snapshot":
        return structuredClone(sample);
      case "settings":
        return defaults;
      case "scan":
        return structuredClone(task);
      case "history":
        return [];
      case "autostart":
      case "startup_backups":
        return [];
      case "query":
        return "fixture source output";
      case "clean":
        return { removed: 1 };
      default:
        return null;
    }
  });
  useApp.setState({
    page: "dashboard",
    snapshot: null,
    task: null,
    samples: [],
    settings: defaults,
  });
  await i18n.changeLanguage("en");
});
afterEach(cleanup);
async function loaded() {
  render(<App />);
  await screen.findByText("12.5%");
}
describe("native UI contracts with explicit fixtures", () => {
  it("loads native metrics, navigation and bounded history", async () => {
    await loaded();
    expect(screen.getByText("12.5%")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Process Manager" }));
    expect(await screen.findByText("fixture-process")).toBeInTheDocument();
    expect(screen.getByText("RSS")).toBeInTheDocument();
    for (let i = 0; i < 100; i++) useApp.getState().setSnapshot(sample);
    expect(useApp.getState().samples).toHaveLength(60);
  });
  it("runs scan, reviews plan, dry-runs and requires deletion confirmation", async () => {
    await loaded();
    fireEvent.click(screen.getByRole("button", { name: "Scan system" }));
    await screen.findByText("Analysis finished");
    fireEvent.click(screen.getByRole("button", { name: "Deep Clean" }));
    expect(await screen.findByText("/fixture/cache")).toBeInTheDocument();
    const remove = screen.getByRole("button", {
      name: "Delete selected files",
    });
    expect(remove).toBeDisabled();
    fireEvent.click(screen.getAllByRole("checkbox")[1]);
    fireEvent.click(screen.getByRole("button", { name: "Dry run" }));
    await waitFor(() =>
      expect(native.invoke).toHaveBeenCalledWith("clean", {
        selected: [plan.files[0].name],
        dryRun: true,
      }),
    );
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "Delete selected files" }),
      ).toBeEnabled(),
    );
    fireEvent.click(remove);
    expect(screen.getByRole("alertdialog")).toBeInTheDocument();
    expect(
      native.invoke.mock.calls.filter(
        ([cmd, args]) => cmd === "clean" && !args.dryRun,
      ),
    ).toHaveLength(0);
    fireEvent.click(screen.getByRole("button", { name: "Confirm" }));
    await waitFor(() =>
      expect(native.invoke).toHaveBeenCalledWith("clean", {
        selected: [plan.files[0].name],
        dryRun: false,
      }),
    );
  });
  it("saves validated settings through backend and changes language and theme", async () => {
    await loaded();
    fireEvent.click(screen.getByRole("button", { name: "Settings" }));
    fireEvent.change(screen.getByLabelText("Language"), {
      target: { value: "de" },
    });
    fireEvent.change(screen.getByLabelText("Theme"), {
      target: { value: "amoled" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save settings" }));
    await waitFor(() => expect(i18n.language).toBe("de"));
    expect(screen.getByRole("status")).toHaveTextContent("Lokal gespeichert");
    expect(document.documentElement.dataset.theme).toBe("amoled");
    expect(native.invoke).toHaveBeenCalledWith("save_settings", {
      settings: { ...defaults, language: "de", theme: "amoled" },
    });
  });
  it("shows dependency failures without fabricated success", async () => {
    await loaded();
    native.invoke.mockImplementation(async (command: string) => {
      if (command === "query")
        throw { code: "MissingDependency", details: "/usr/bin/snapper" };
      return null;
    });
    fireEvent.click(screen.getByRole("button", { name: "Recovery Center" }));
    fireEvent.click(screen.getByRole("button", { name: "Run inspection" }));
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "MissingDependency",
    );
  });
  it("submits only read-only scheduling configuration", async () => {
    await loaded();
    fireEvent.click(screen.getByRole("button", { name: "Auto Maintenance" }));
    fireEvent.click(screen.getByRole("button", { name: "Enable schedule" }));
    await waitFor(() =>
      expect(native.invoke).toHaveBeenCalledWith("schedule", {
        config: { enabled: true, frequency: "weekly", ac_only: true },
      }),
    );
  });
  it("explains absence of native bridge", async () => {
    native.enabled = false;
    render(<App />);
    expect(
      screen.getByText(/browser preview has no system bridge/),
    ).toBeInTheDocument();
    expect(native.invoke).not.toHaveBeenCalled();
  });
  it("confirms exact process identity before closing a selected program",async()=>{await loaded();fireEvent.click(screen.getByRole("button",{name:"Process Manager"}));fireEvent.click(screen.getByRole("button",{name:"Close fixture-process"}));expect(screen.getByRole("alertdialog")).toHaveTextContent("Unsaved work may be lost");expect(native.invoke.mock.calls.filter(([cmd])=>cmd==="terminate_process")).toHaveLength(0);fireEvent.click(screen.getByRole("button",{name:"Confirm"}));await waitFor(()=>expect(native.invoke).toHaveBeenCalledWith("terminate_process",{pid:42,identity:"12345",force:false}));});
  it("keeps dictionary key sets consistent and sizes localized", () => {
    expect(Object.keys(resources.de.translation).sort()).toEqual(
      Object.keys(resources.en.translation).sort(),
    );
    expect(Object.keys(resources["pt-BR"].translation).sort()).toEqual(
      Object.keys(resources.en.translation).sort(),
    );
    expect(bytes(1536, "de")).toBe("1,5 KiB");
    expect(bytes(Number.NaN)).toBe("—");
  });
});
