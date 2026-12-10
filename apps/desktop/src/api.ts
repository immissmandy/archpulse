import i18n from "./i18n";
import { invoke, isTauri } from "@tauri-apps/api/core";
export function call<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  if (!isTauri())
    return Promise.reject({
      code: "MissingDependency",
      details: "bridgeMissing",
    });
  return invoke<T>(command, args);
}
export function errorText(error: unknown): string {
  if (typeof error === "object" && error !== null) {
    const e = error as Record<string, unknown>;
    return `${e.code ?? "InternalError"}: ${e.details ?? JSON.stringify(e)}${e.changed ? " · "+i18n.t("changesMayRemain") : ""}`;
  }
  return String(error);
}
export function download(name: string, data: unknown) {
  const blob = new Blob(
    [typeof data === "string" ? data : JSON.stringify(data, null, 2)],
    { type: "application/json" },
  );
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
export function bytes(n: number, language = "en"): string {
  if (!Number.isFinite(n)) return "—";
  const units = ["B", "KiB", "MiB", "GiB", "TiB"];
  const i = Math.min(
    4,
    Math.max(
      0,
      Math.floor(Math.log(Math.max(1, Math.abs(n))) / Math.log(1024)),
    ),
  );
  return `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(n / 1024 ** i)} ${units[i]}`;
}
