import { create } from "zustand";
import type { Snapshot, Task, Settings } from "./types";
export const defaults: Settings = {
  language: "en",
  theme: "dark",
  accent: "#00D9FF",
  interval_ms: 2000,
  reduced_motion: false,
  expert: false,
  retention_days: 90,
};
interface State {
  page: string;
  snapshot: Snapshot | null;
  task: Task | null;
  samples: { at: number; cpu: number; ram: number }[];
  settings: Settings;
  setPage: (v: string) => void;
  setSnapshot: (v: Snapshot) => void;
  setTask: (v: Task) => void;
  setSettings: (v: Settings) => void;
}
export const useApp = create<State>((set) => ({
  page: "dashboard",
  snapshot: null,
  task: null,
  samples: [],
  settings: defaults,
  setPage: (page) => set({ page }),
  setSnapshot: (snapshot) =>
    set((s) => ({
      snapshot,
      samples: [
        ...s.samples,
        {
          at: snapshot.timestamp,
          cpu: snapshot.cpu,
          ram:
            100 *
            (1 -
              (snapshot.memory.MemAvailable ?? 0) /
                (snapshot.memory.MemTotal || 1)),
        },
      ].slice(-60),
    })),
  setTask: (task) => set({ task }),
  setSettings: (settings) => set({ settings }),
}));
