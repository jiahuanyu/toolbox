import { create } from "zustand";
import { load, type Store } from "@tauri-apps/plugin-store";
import { inDesktopApp } from "../lib/desktop";
import type { AppSettings } from "../types";

const defaults: AppSettings = {
  outputDirectory: "",
  ocrMode: "auto",
  ocrLanguages: ["chi_sim", "eng"],
  openAfterComplete: false,
  theme: "light"
};

let settingsStore: Store | undefined;

interface SettingsState extends AppSettings {
  initialized: boolean;
  initialize: () => Promise<void>;
  update: (patch: Partial<AppSettings>) => Promise<void>;
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  ...defaults,
  initialized: false,
  initialize: async () => {
    if (get().initialized) return;
    if (!inDesktopApp) {
      const raw = localStorage.getItem("toolbox.settings");
      set({ ...(raw ? JSON.parse(raw) : defaults), initialized: true });
      return;
    }
    settingsStore = await load("settings.json", {
      defaults: { settings: defaults },
      autoSave: 150
    });
    const saved = await settingsStore.get<AppSettings>("settings");
    set({ ...defaults, ...saved, initialized: true });
  },
  update: async (patch) => {
    const next = { ...get(), ...patch };
    const serializable: AppSettings = {
      outputDirectory: next.outputDirectory,
      ocrMode: next.ocrMode,
      ocrLanguages: next.ocrLanguages,
      openAfterComplete: next.openAfterComplete,
      theme: next.theme
    };
    set(patch);
    if (settingsStore) {
      await settingsStore.set("settings", serializable);
    } else {
      localStorage.setItem("toolbox.settings", JSON.stringify(serializable));
    }
  }
}));
