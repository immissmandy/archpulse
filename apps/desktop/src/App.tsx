import { Atmosphere, SpotlightCard, Reactor } from "./components/Atmosphere";
import i18nInstance from "./i18n";
import { useEffect, useState, lazy, Suspense } from "react";
import { useTranslation } from "react-i18next";
import { isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { motion, MotionConfig } from "motion/react";
import {
  Activity,
  LayoutDashboard,
  ScanLine,
  Brush,
  MemoryStick,
  Layers,
  Gauge,
  Gamepad2,
  Rocket,
  Settings2,
  HardDrive,
  Package,
  Download,
  Terminal,
  Network,
  Cpu,
  Battery,
  HeartPulse,
  Shield,
  CalendarClock,
  ArchiveRestore,
  History,
  Settings,
  Search,
  ChevronLeft,
  ChevronRight,
  ArrowUpRight,
  ArrowRight,
  Check,
  AlertTriangle,
  X,
  Play,
  Square,
  LockKeyhole,
  PanelLeft,
  RefreshCw,
  FileJson,
  Trash2,
  CheckCircle2,
  Info,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { useApp, defaults } from "./store";
import { call, bytes, errorText, download } from "./api";
import type { Snapshot, Task, Plan, Settings as AppSettings } from "./types";
const StorageAnalysis = lazy(() => import("./StorageAnalysis"));
const Startup = lazy(() => import("./Startup"));
const Charts = lazy(() => import("./Charts"));
const groups: [string, [string, LucideIcon][]][] = [
  [
    "overview",
    [
      ["dashboard", LayoutDashboard],
      ["scan", ScanLine],
      ["health", HeartPulse],
    ],
  ],
  [
    "optimize",
    [
      ["clean", Brush],
      ["ram", MemoryStick],
      ["performance", Gauge],
      ["gaming", Gamepad2],
    ],
  ],
  [
    "manage",
    [
      ["process", Layers],
      ["startup", Rocket],
      ["services", Settings2],
      ["storage", HardDrive],
      ["apps", Package],
      ["updates", Download],
      ["kernel", Terminal],
    ],
  ],
  [
    "system",
    [
      ["network", Network],
      ["hardware", Cpu],
      ["battery", Battery],
      ["privacy", Shield],
      ["auto", CalendarClock],
      ["recovery", ArchiveRestore],
      ["history", History],
      ["settings", Settings],
    ],
  ],
];
const all = groups.flatMap(([, items]) => items);
type Notice = { text: string; error: boolean } | null;
function Card({
  children,
  className = "",
}: {
  children: React.ReactNode;
  className?: string;
}) {
  return <SpotlightCard className={className}>{children}</SpotlightCard>;
}
function Empty({ text }: { text: string }) {
  return (
    <div className="empty">
      <Info size={26} />
      <p>{text}</p>
    </div>
  );
}
function Confirm({
  text,
  onConfirm,
  onClose,
}: {
  text: string;
  onConfirm: () => void;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  useEffect(() => {
    const f = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  }, [onClose]);
  return (
    <div className="modal-backdrop" onClick={onClose}>
      <section
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="confirm-title"
        className="modal"
        onClick={(e) => e.stopPropagation()}
        onKeyDown={(e) => {
          if (e.key === "Tab") {
            const buttons =
              e.currentTarget.querySelectorAll<HTMLButtonElement>("button");
            if (e.shiftKey && document.activeElement === buttons[0]) {
              e.preventDefault();
              buttons[buttons.length - 1].focus();
            } else if (
              !e.shiftKey &&
              document.activeElement === buttons[buttons.length - 1]
            ) {
              e.preventDefault();
              buttons[0].focus();
            }
          }
        }}
      >
        <AlertTriangle className="warning" size={32} />
        <h2 id="confirm-title">{text}</h2>
        <div className="actions">
          <button autoFocus onClick={onClose}>
            {t("cancel")}
          </button>
          <button
            className="danger"
            onClick={() => {
              onClose();
              onConfirm();
            }}
          >
            {t("confirm")}
          </button>
        </div>
      </section>
    </div>
  );
}
export default function App() {
  const { t, i18n } = useTranslation();
  const state = useApp();
  const [collapsed, setCollapsed] = useState(false);
  const [search, setSearch] = useState("");
  const [notice, setNotice] = useState<Notice>(null);
  const [confirm, setConfirm] = useState<{
    text: string;
    action: () => void;
  } | null>(null);
  const [busy, setBusy] = useState(false);
  const [initialError, setInitialError] = useState("");
  const notify = (text: string, error = false) => setNotice({ text, error });
  const perform = async <T,>(
    action: () => Promise<T>,
    success?: string,
  ): Promise<T | undefined> => {
    try {
      setBusy(true);
      const result = await action();
      if (success) notify(success);
      return result;
    } catch (e) {
      notify(errorText(e), true);
      return undefined;
    } finally {
      setBusy(false);
    }
  };
  useEffect(() => {
    if (!isTauri()) return;
    let stopped = false;
    const cleanups: (() => void)[] = [];
    call<Snapshot>("snapshot")
      .then((s) => {
        if (!stopped) useApp.getState().setSnapshot(s);
      })
      .catch((e) => setInitialError(errorText(e)));
    call<AppSettings>("settings")
      .then((s) => {
        if (!stopped) {
          useApp.getState().setSettings(s);
          void i18nInstance.changeLanguage(s.language);
        }
      })
      .catch((e) => setInitialError(errorText(e)));
    for (const event of ["metrics", "task"]) {
      void listen<Snapshot | Task>(event, (e) => {
        if (!stopped) {
          if (event === "metrics")
            useApp.getState().setSnapshot(e.payload as Snapshot);
          else useApp.getState().setTask(e.payload as Task);
        }
      }).then((f) => {
        if (stopped) f();
        else cleanups.push(f);
      });
    }
    const visibility = () => {
      void call("visibility", {
        visible: document.visibilityState === "visible",
      }).catch((e) => setInitialError(errorText(e)));
    };
    document.addEventListener("visibilitychange", visibility);
    return () => {
      stopped = true;
      cleanups.forEach((f) => f());
      document.removeEventListener("visibilitychange", visibility);
    };
  }, []);
  useEffect(() => {
    document.documentElement.dataset.theme = state.settings.theme;
    document.documentElement.dataset.reduced = String(
      state.settings.reduced_motion,
    );
    document.documentElement.style.setProperty(
      "--accent",
      state.settings.accent,
    );
    document.documentElement.lang = i18n.language;
  }, [state.settings, i18n.language]);
  useEffect(() => {
    if (!notice) return;
    const id = setTimeout(() => setNotice(null), 8000);
    return () => clearTimeout(id);
  }, [notice]);
  const scan = () =>
    perform(async () => {
      state.setPage("scan");
      const task = await call<Task>("scan");
      state.setTask(task);
      return task;
    }, t("notification"));
  const ask = (text: string, action: () => void) =>
    setConfirm({ text, action });
  const s = state.snapshot;
  const rootVolume = s?.volumes.find((v) => v.mount === "/") ?? s?.volumes[0];
  const nav = (id: string) => {
    state.setPage(id);
    setSearch("");
    document.querySelector<HTMLElement>("main")?.focus();
  };
  return (
    <MotionConfig
      reducedMotion={state.settings.reduced_motion ? "always" : "user"}
    >
      <div className={`app ${collapsed ? "collapsed" : ""}`}>
        <Atmosphere />
        <aside className="sidebar">
          <div className="brand">
            <svg viewBox="0 0 42 42" aria-hidden="true">
              <path d="M4 33 20 5l17 28H27l-5-9-5 9Z" />
              <path className="pulse" d="M2 23h10l4-7 6 16 5-9h13" />
            </svg>
            {!collapsed && (
              <div>
                Arch<span>Pulse</span>
                <small>{t("tagline")}</small>
              </div>
            )}
          </div>
          <button
            className="collapse"
            aria-label={t(collapsed ? "expand" : "collapse")}
            onClick={() => setCollapsed(!collapsed)}
          >
            {collapsed ? <ChevronRight size={16} /> : <ChevronLeft size={16} />}
          </button>
          <nav aria-label={t("menu")}>
            {groups.map(([group, items]) => (
              <div className="nav-group" key={group}>
                {!collapsed && <div className="group-label">{t(group)}</div>}
                {items.map(([id, Icon]) => (
                  <button
                    key={id}
                    title={t(id)}
                    aria-current={state.page === id ? "page" : undefined}
                    className={state.page === id ? "active" : ""}
                    onClick={() => nav(id)}
                  >
                    {state.page === id && (
                      <motion.span
                        className="nav-active-surface"
                        layoutId="navigation-active"
                        transition={{
                          type: "spring",
                          stiffness: 380,
                          damping: 34,
                        }}
                      />
                    )}
                    <Icon size={18} />
                    {!collapsed && <span>{t(id)}</span>}
                    {id === "scan" && !collapsed && (
                      <span className="nav-dot" />
                    )}
                  </button>
                ))}
              </div>
            ))}
          </nav>
          <div className="local">
            <LockKeyhole size={15} />
            {!collapsed && (
              <span>
                {t("local")}
                <small>ArchPulse · 0.1.0</small>
              </span>
            )}
          </div>
        </aside>
        <div className="workspace">
          <header>
            <div className="breadcrumb">
              <PanelLeft size={18} />
              <span>ArchPulse</span>
              <ChevronRight size={12} />
              <strong>{t(state.page)}</strong>
            </div>
            <div className="search-box">
              <Search size={16} />
              <input
                aria-label={t("search")}
                placeholder={t("search")}
                value={search}
                onChange={(e) => setSearch(e.target.value)}
              />
              {search && (
                <div className="search-results">
                  {all
                    .filter(([id]) =>
                      t(id).toLowerCase().includes(search.toLowerCase()),
                    )
                    .map(([id, Icon]) => (
                      <button key={id} onClick={() => nav(id)}>
                        <Icon size={16} />
                        {t(id)}
                        <ArrowUpRight size={14} />
                      </button>
                    ))}
                  {s?.processes
                    .filter((p) =>
                      p.name.toLowerCase().includes(search.toLowerCase()),
                    )
                    .slice(0, 5)
                    .map((p) => (
                      <button key={p.pid} onClick={() => nav("process")}>
                        {p.name}
                        <small>PID {p.pid}</small>
                      </button>
                    ))}
                </div>
              )}
            </div>
            <div className="session">
              <span className={s ? "status-dot" : ""} />
              {s ? s.distribution : "ArchPulse"}
            </div>
          </header>
          <main tabIndex={-1}>
            <motion.div
              key={state.page}
              initial={{ opacity: 0, y: 12 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.32 }}
            >
              <div
                className={`page-heading ${state.page === "dashboard" ? "dashboard-hero" : ""}`}
              >
                <div>
                  <div className="eyebrow">
                    <span className="status-dot" />
                    {s ? t("live") : t("local")}
                  </div>
                  <h1 className="gradient-heading">
                    {state.page === "dashboard" ? t("welcome") : t(state.page)}
                  </h1>
                  <p>
                    {state.page === "dashboard"
                      ? t("subtitle")
                      : t(
                          (
                            {
                              scan: "scanHint",
                              clean: "cleanHint",
                              ram: "ramHint",
                              process: "processHint",
                              performance: "profileHint",
                              gaming: "gamingHint",
                              startup: "startupHint",
                              services: "serviceHint",
                              storage: "storageHint",
                              apps: "packageHint",
                              updates: "updateHint",
                              kernel: "packageHint",
                              network: "networkHint",
                              hardware: "capabilityHint",
                              battery: "batteryHint",
                              health: "healthHint",
                              privacy: "privacyHint",
                              auto: "autoHint",
                              recovery: "recoveryHint",
                              history: "historyHint",
                              settings: "local",
                            } as Record<string, string>
                          )[state.page] ?? "local",
                        )}
                  </p>
                </div>
                {state.page === "dashboard" && (
                  <button
                    className="primary"
                    disabled={busy || !s}
                    onClick={() => void scan()}
                  >
                    <ScanLine size={17} />
                    {t("runScan")}
                    <ArrowRight size={16} />
                  </button>
                )}
              </div>
              {!isTauri() ? (
                <Card>
                  <Empty text={t("bridgeMissing")} />
                </Card>
              ) : !s ? (
                <Card>
                  <Empty text={initialError || t("loading")} />
                </Card>
              ) : (
                <>
                  {state.page === "dashboard" && (
                    <>
                      <div className="metrics">
                        <Metric
                          title={t("cpu")}
                          value={`${s.cpu.toFixed(1)}%`}
                          caption={s.cpu_model}
                          icon={Cpu}
                          percent={s.cpu}
                        />
                        <Metric
                          title={t("memory")}
                          value={bytes(s.memory.MemAvailable, i18n.language)}
                          caption={`${bytes(s.memory.MemTotal, i18n.language)} ${t("total")}`}
                          icon={MemoryStick}
                          percent={
                            100 *
                            (1 - s.memory.MemAvailable / s.memory.MemTotal)
                          }
                          color="purple"
                        />
                        <Metric
                          title={t("disk")}
                          value={
                            rootVolume
                              ? bytes(rootVolume.available, i18n.language)
                              : t("unavailable")
                          }
                          caption={rootVolume?.filesystem ?? t("unavailable")}
                          icon={HardDrive}
                          percent={
                            rootVolume && rootVolume.total > 0
                              ? 100 *
                                (1 - rootVolume.available / rootVolume.total)
                              : null
                          }
                          color="green"
                        />
                        <Metric
                          title={t("uptime")}
                          value={`${Math.floor(s.uptime / 3600)}h ${Math.floor((s.uptime % 3600) / 60)}m`}
                          caption={s.kernel}
                          icon={Activity}
                          percent={null}
                          color="amber"
                        />
                      </div>
                      <div className="dashboard-grid">
                        <Card className="chart-card">
                          <div className="card-heading">
                            <div>
                              <h2>{t("load")}</h2>
                              <p>{t("last")}</p>
                            </div>
                            <span className="pill">
                              <span className="status-dot" />
                              {t("live")}
                            </span>
                          </div>
                          <Suspense fallback={<div className="skeleton" />}>
                            <Charts samples={state.samples} />
                          </Suspense>
                          <div className="chart-legend">
                            <span>
                              <i />
                              {t("cpu")}
                            </span>
                            <span>
                              <i className="purple" />
                              {t("used")} RAM
                            </span>
                          </div>
                        </Card>
                        <Card className="scan-card">
                          <Reactor />
                          <span className="tag">{t("readOnly")}</span>
                          <h2>{t("scanHint")}</h2>
                          <p>{t("scanBody")}</p>
                          <button
                            className="primary"
                            disabled={busy}
                            onClick={() => void scan()}
                          >
                            {t("start")}
                            <ArrowRight size={16} />
                          </button>
                        </Card>
                      </div>
                      <div className="dashboard-grid bottom">
                        <Card>
                          <div className="card-heading">
                            <h2>{t("processes")}</h2>
                            <button
                              className="text-button"
                              onClick={() => nav("process")}
                            >
                              {t("viewAll")}
                              <ArrowUpRight size={14} />
                            </button>
                          </div>
                          <ProcessTable processes={s.processes.slice(0, 5)} />
                        </Card>
                        <SystemInfo s={s} />
                      </div>
                    </>
                  )}
                  {state.page === "scan" && (
                    <Card className="scan-panel">
                      <div
                        className={`scan-orb ${state.task?.status === "Running" ? "running" : ""}`}
                      >
                        <svg viewBox="0 0 160 160" aria-hidden="true">
                          <circle className="track" cx="80" cy="80" r="68" />
                          <circle
                            className="progress"
                            cx="80"
                            cy="80"
                            r="68"
                            strokeDasharray={`${427 * (state.task ? state.task.completed_steps / state.task.total_steps : 0)} 427`}
                          />
                        </svg>
                        <div>
                          <ScanLine size={32} />
                          <strong>
                            {state.task
                              ? `${state.task.completed_steps} / ${state.task.total_steps}`
                              : "—"}
                          </strong>
                        </div>
                      </div>
                      <h2 aria-live="polite">
                        {t(
                          state.task?.status === "Running"
                            ? "analysing"
                            : state.task?.status === "Cancelled"
                              ? "cancelled"
                              : state.task
                                ? "completed"
                                : "pending",
                        )}
                      </h2>
                      <p>
                        {t("examined")}: {state.task?.examined ?? "—"}
                      </p>
                      <div className="actions">
                        <button
                          className="primary"
                          disabled={busy}
                          onClick={() => void scan()}
                        >
                          <Play size={16} />
                          {t("start")}
                        </button>
                        <button
                          disabled={state.task?.status !== "Running"}
                          onClick={() =>
                            void perform(() => call("cancel_scan"))
                          }
                        >
                          <Square size={14} />
                          {t("cancel")}
                        </button>
                      </div>
                      {state.task && (
                        <div className="scan-results">
                          {Object.entries(state.task.result).map(
                            ([key, value]) => (
                              <details key={key}>
                                <summary>
                                  <CheckCircle2 size={16} />
                                  {t(
                                    key === "thumbnail_plan"
                                      ? "thumbnail"
                                      : ((
                                          {
                                            failed_services: "failed",
                                            orphan_packages: "orphans",
                                            package_database: "integrity",
                                          } as Record<string, string>
                                        )[key] ?? key),
                                  )}
                                </summary>
                                <pre>
                                  {typeof value === "string"
                                    ? value
                                    : JSON.stringify(value, null, 2)}
                                </pre>
                              </details>
                            ),
                          )}
                          {state.task.warnings.length > 0 && (
                            <details>
                              <summary>
                                <AlertTriangle size={16} />
                                {t("warnings")} ({state.task.warnings.length})
                              </summary>
                              <pre>{state.task.warnings.join("\n")}</pre>
                            </details>
                          )}
                          <button onClick={() => nav("clean")}>
                            {t("plan")}
                            <ArrowRight size={16} />
                          </button>
                        </div>
                      )}
                    </Card>
                  )}
                  {(state.page === "clean" || state.page === "privacy") && (
                    <>
                      <Cleaner
                        plan={
                          state.task?.result.thumbnail_plan as Plan | undefined
                        }
                        busy={busy}
                        perform={perform}
                        ask={ask}
                        scan={scan}
                      />
                      {state.page === "clean" && (
                        <AdminCache perform={perform} ask={ask} busy={busy} />
                      )}
                    </>
                  )}
                  {state.page === "process" && (
                    <Card>
                      <ProcessTable
                        processes={s.processes}
                        searchable
                        perform={perform}
                        ask={ask}
                      />
                    </Card>
                  )}
                  {state.page === "ram" && (
                    <>
                      <div className="metrics">
                        <Metric
                          title={t("available")}
                          value={bytes(s.memory.MemAvailable)}
                          caption="MemAvailable"
                          percent={null}
                          icon={MemoryStick}
                        />
                        <Metric
                          title={t("total")}
                          value={bytes(s.memory.MemTotal)}
                          caption="MemTotal"
                          percent={null}
                          icon={MemoryStick}
                        />
                      </div>
                      <div className="dashboard-grid">
                        <Card>
                          <KeyValues
                            values={Object.fromEntries(
                              Object.entries(s.memory).map(([k, v]) => [
                                k,
                                bytes(v, i18n.language),
                              ]),
                            )}
                          />
                        </Card>
                        <div>
                          <Card>
                            <h2>{t("pressure")}</h2>
                            <pre>{s.pressure || t("unavailable")}</pre>
                            <h2>{t("swap")}</h2>
                            <pre>{s.swap || t("unavailable")}</pre>
                          </Card>
                          <Card>
                            <h2>{t("processes")}</h2>
                            <p>{t("memoryBoostHint")}</p>
                            <ProcessTable
                              processes={s.processes.slice(0, 8)}
                              searchable
                              perform={perform}
                              ask={ask}
                            />
                          </Card>
                        </div>
                      </div>
                    </>
                  )}
                  {state.page === "hardware" && (
                    <>
                      <SystemInfo s={s} />
                      {s.gpus?.map((g, i) => (
                        <Card key={i}>
                          <h2>{g.model ?? t("unavailable")}</h2>
                          <KeyValues
                            values={{
                              [t("source")]: g.vendor ?? t("unavailable"),
                              GPU:
                                g.usage === null
                                  ? t("unavailable")
                                  : `${g.usage.toFixed(1)}%`,
                              VRAM:
                                g.used_memory === null
                                  ? t("unavailable")
                                  : bytes(g.used_memory),
                              [t("total")]:
                                g.total_memory === null
                                  ? t("unavailable")
                                  : bytes(g.total_memory),
                            }}
                          />
                        </Card>
                      ))}
                      <div className="metrics sensor-grid">
                        {s.sensors.map((sensor) => (
                          <Metric
                            key={sensor.name}
                            title={sensor.name}
                            value={
                              sensor.temperature === null
                                ? t("unavailable")
                                : `${sensor.temperature.toFixed(1)} °C`
                            }
                            caption={
                              sensor.critical === null
                                ? ""
                                : `${sensor.critical} °C`
                            }
                            icon={Cpu}
                            percent={null}
                          />
                        ))}
                      </div>
                      <Card>
                        <h2>{t("cpu")}</h2>
                        <div className="core-grid">
                          {s.cores.map((v, i) => (
                            <div key={i}>
                              <small>CPU {i}</small>
                              <strong>{v.toFixed(0)}%</strong>
                              <meter min={0} max={100} value={v} />
                            </div>
                          ))}
                        </div>
                      </Card>
                      <Capabilities s={s} />
                    </>
                  )}
                  {state.page === "battery" &&
                    (s.batteries.length ? (
                      s.batteries.map((b) => (
                        <Card key={b.name}>
                          <h2>{b.name}</h2>
                          <KeyValues values={b.values} />
                        </Card>
                      ))
                    ) : (
                      <Card>
                        <Empty text={t("noBattery")} />
                      </Card>
                    ))}
                  {state.page === "storage" && (
                    <>
                      <div className="volume-grid">
                        {s.volumes.map((v, i) => (
                          <Card key={`${v.mount}-${i}`}>
                            <HardDrive size={24} />
                            <h2>{v.mount}</h2>
                            <p>
                              {v.name} · {v.filesystem}
                            </p>
                            <div className="volume-bar">
                              <span
                                style={{
                                  width: `${100 * (1 - v.available / (v.total || 1))}%`,
                                }}
                              />
                            </div>
                            <div className="split">
                              <strong>
                                {bytes(v.available, i18n.language)} {t("free")}
                              </strong>
                              <span>{bytes(v.total, i18n.language)}</span>
                            </div>
                          </Card>
                        ))}
                      </div>
                      <Suspense fallback={<div className="skeleton" />}>
                        <StorageAnalysis perform={perform} />
                      </Suspense>
                      <QueryPanel options={["trim"]} perform={perform} />
                    </>
                  )}
                  {state.page === "performance" && (
                    <>
                      <Card>
                        <KeyValues values={s.hardware} />
                      </Card>
                      <QueryPanel options={["power"]} perform={perform} />
                      <Capabilities s={s} />
                    </>
                  )}
                  {state.page === "gaming" && (
                    <>
                      <QueryPanel options={["gaming"]} perform={perform} />
                      <Capabilities s={s} />
                    </>
                  )}
                  {state.page === "startup" && (
                    <>
                      <Suspense fallback={<div className="skeleton" />}>
                        <Startup perform={perform} ask={ask} />
                      </Suspense>
                      <QueryPanel options={["startup"]} perform={perform} />
                    </>
                  )}
                  {state.page === "services" && (
                    <QueryPanel
                      options={[
                        "services",
                        "user-services",
                        "failed",
                        "journal-boots",
                      ]}
                      perform={perform}
                    />
                  )}
                  {(state.page === "apps" || state.page === "kernel") && (
                    <QueryPanel
                      options={
                        state.page === "apps"
                          ? ["packages", "foreign", "orphans", "flatpak"]
                          : ["kernels"]
                      }
                      perform={perform}
                    />
                  )}
                  {state.page === "updates" && (
                    <QueryPanel options={["updates"]} perform={perform} />
                  )}
                  {state.page === "network" && (
                    <>
                      <Card>
                        <KeyValues
                          values={Object.fromEntries(
                            s.networks.map((n) => [
                              n.name,
                              `${bytes(n.total_received)} ↓ / ${bytes(n.total_transmitted)} ↑`,
                            ]),
                          )}
                        />
                      </Card>
                      <QueryPanel options={["network"]} perform={perform} />
                    </>
                  )}
                  {state.page === "health" && (
                    <>
                      <QueryPanel
                        options={["failed", "integrity", "journal"]}
                        perform={perform}
                      />
                      <Capabilities s={s} />
                    </>
                  )}
                  {state.page === "recovery" && (
                    <QueryPanel options={["snapshots"]} perform={perform} />
                  )}
                  {state.page === "auto" && (
                    <Automation perform={perform} busy={busy} />
                  )}
                  {state.page === "history" && (
                    <HistoryPanel perform={perform} ask={ask} />
                  )}
                  {state.page === "settings" && (
                    <SettingsPanel perform={perform} busy={busy} />
                  )}
                </>
              )}
            </motion.div>
            <footer>
              <span>
                <Shield size={13} />
                {t("local")}
              </span>
              <span>
                {s ? `${s.hostname} · ${s.session}` : "ArchPulse"}
                <span className="footer-sep">/</span>0.1.0
              </span>
            </footer>
          </main>
        </div>
        {notice && (
          <div
            className={`toast ${notice.error ? "error" : ""}`}
            role={notice.error ? "alert" : "status"}
          >
            {notice.error ? <AlertTriangle size={19} /> : <Check size={19} />}
            <span>{t(notice.text)}</span>
            <button aria-label={t("close")} onClick={() => setNotice(null)}>
              <X size={16} />
            </button>
          </div>
        )}
        {confirm && (
          <Confirm
            text={confirm.text}
            onConfirm={confirm.action}
            onClose={() => setConfirm(null)}
          />
        )}
      </div>
    </MotionConfig>
  );
}
function Metric({
  title,
  value,
  caption,
  icon: Icon,
  percent,
  color = "cyan",
}: {
  title: string;
  value: string;
  caption: string;
  icon: LucideIcon;
  percent: number | null;
  color?: string;
}) {
  return (
    <Card className={`metric ${color}`}>
      <div className="metric-title">
        <span>{title}</span>
        <Icon size={18} />
      </div>
      <strong>
        <span className="metric-value" key={value}>
          {value}
        </span>
      </strong>
      <p title={caption}>{caption || "—"}</p>
      {percent !== null && (
        <div className="metric-bar">
          <motion.div
            initial={false}
            animate={{ width: `${Math.max(0, Math.min(100, percent))}%` }}
          />
        </div>
      )}
    </Card>
  );
}
function SystemInfo({ s }: { s: Snapshot }) {
  const { t } = useTranslation();
  return (
    <Card>
      <div className="card-heading">
        <h2>{t("systemInfo")}</h2>
        <Cpu size={18} />
      </div>
      <KeyValues
        values={{
          [t("system")]: s.distribution,
          [t("boot")]: s.kernel,
          [t("desktop")]: `${s.desktop} · ${s.session}`,
          [t("host")]: s.hostname,
          CPU: s.cpu_model,
          ...(s.hardware.product
            ? { [t("hardware")]: s.hardware.product }
            : {}),
        }}
      />
    </Card>
  );
}
function KeyValues({ values }: { values: Record<string, string> }) {
  const { t } = useTranslation();
  return (
    <dl>
      {Object.entries(values).map(([key, value]) => (
        <div key={key}>
          <dt>{key}</dt>
          <dd>{value || t("unavailable")}</dd>
        </div>
      ))}
    </dl>
  );
}
function ProcessTable({
  processes,
  searchable = false,
  perform,
  ask,
}: {
  processes: Snapshot["processes"];
  searchable?: boolean;
  perform?: Perform;
  ask?: Ask;
}) {
  const { t, i18n } = useTranslation();
  const [filter, setFilter] = useState("");
  const [sort, setSort] = useState<"memory" | "cpu">("memory");
  const [limit, setLimit] = useState(100);
  const expert = useApp((s) => s.settings.expert);
  const [closing, setClosing] = useState(false);
  const [termination, setTermination] = useState<unknown>(null);
  const runClose = async (p: Snapshot["processes"][number], force: boolean) => {
    if (!perform || !p.identity) return;
    setClosing(true);
    const result = await perform(() =>
      call("terminate_process", { pid: p.pid, identity: p.identity, force }),
    );
    if (result !== undefined) setTermination(result);
    setClosing(false);
  };
  const requestClose = (p: Snapshot["processes"][number], force: boolean) => {
    if (!ask) return;
    ask(t("closeWarning", { name: p.name }), () => {
      if (force) {
        ask(t("forceWarning", { name: p.name }), () => void runClose(p, true));
      } else void runClose(p, false);
    });
  };
  const rows = processes
    .filter((p) => p.name.toLowerCase().includes(filter.toLowerCase()))
    .sort((a, b) => b[sort] - a[sort]);
  return (
    <>
      {searchable && (
        <div className="toolbar">
          <input
            aria-label={t("filter")}
            placeholder={t("filter")}
            value={filter}
            onChange={(e) => {
              setFilter(e.target.value);
              setLimit(100);
            }}
          />
          <select
            aria-label={t("processes")}
            value={sort}
            onChange={(e) => setSort(e.target.value as "memory" | "cpu")}
          >
            <option value="memory">RAM</option>
            <option value="cpu">CPU</option>
          </select>
          <span>
            {rows.length} {t("count")}
          </span>
        </div>
      )}
      <div className="table-scroll">
        <table>
          <thead>
            <tr>
              <th>{t("name")}</th>
              <th>PID</th>
              <th>CPU</th>
              <th>RSS</th>
              {searchable && <th>{t("status")}</th>}
              {perform && <th>{t("actions")}</th>}
            </tr>
          </thead>
          <tbody>
            {rows.slice(0, searchable ? limit : 5).map((p) => (
              <tr key={`${p.pid}-${p.start_time}`}>
                <td title={p.executable ?? p.name}>
                  <span className="process-icon">
                    <Terminal size={13} />
                  </span>
                  {p.name}
                </td>
                <td>{p.pid}</td>
                <td>{p.cpu.toFixed(1)}%</td>
                <td>{bytes(p.memory, i18n.language)}</td>
                {searchable && <td>{p.status}</td>}
                {perform && (
                  <td>
                    <div className="process-actions">
                      <button
                        disabled={closing || !p.can_signal || !p.identity}
                        aria-label={t("closeProgram", { name: p.name })}
                        onClick={() => requestClose(p, false)}
                      >
                        {t("close")}
                      </button>
                      {expert && (
                        <button
                          className="danger"
                          disabled={closing || !p.can_signal || !p.identity}
                          aria-label={t("forceProgram", { name: p.name })}
                          onClick={() => requestClose(p, true)}
                        >
                          {t("force")}
                        </button>
                      )}
                    </div>
                  </td>
                )}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {searchable && rows.length > limit && (
        <button onClick={() => setLimit((n) => n + 100)}>
          {t("viewAll")} (+100)
        </button>
      )}
      {termination !== null && (
        <>
          <h3>{t("memoryBoostResult")}</h3>
          <p>{t("memoryMeasurement")}</p>
          <pre>{JSON.stringify(termination, null, 2)}</pre>
        </>
      )}
    </>
  );
}
type Perform = <T>(
  fn: () => Promise<T>,
  success?: string,
) => Promise<T | undefined>;
type Ask = (text: string, fn: () => void) => void;
function QueryPanel({
  options,
  perform,
}: {
  options: string[];
  perform: Perform;
}) {
  const { t } = useTranslation();
  const [kind, setKind] = useState(options[0]);
  const [output, setOutput] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [filter, setFilter] = useState("");
  const labels: Record<string, string> = {
    services: "systemServices",
    "user-services": "userServices",
    "journal-boots": "journalBoots",
  };
  const run = async () => {
    setBusy(true);
    setOutput(null);
    const r = await perform(() => call<string>("query", { kind }));
    if (r !== undefined) setOutput(r);
    setBusy(false);
  };
  return (
    <Card>
      <div className="card-heading">
        <h2>{t("readOnly")}</h2>
        <span className="pill">
          <Shield size={12} />
          {t("safe")}
        </span>
      </div>
      <div className="toolbar">
        <select
          aria-label={t("readOnly")}
          value={kind}
          onChange={(e) => {
            setKind(e.target.value);
            setOutput(null);
          }}
        >
          {options.map((k) => (
            <option value={k} key={k}>
              {t(labels[k] ?? k)}
            </option>
          ))}
        </select>
        <button className="primary" disabled={busy} onClick={() => void run()}>
          <RefreshCw size={15} className={busy ? "spin" : ""} />
          {t("query")}
        </button>
      </div>
      {output !== null ? (
        <>
          <div className="toolbar">
            <input
              placeholder={t("filter")}
              aria-label={t("filter")}
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
            />
            <button onClick={() => download(`archpulse-${kind}.txt`, output)}>
              <FileJson size={15} />
              {t("report")}
            </button>
          </div>
          <pre className="source-output">
            {(filter
              ? output
                  .split("\n")
                  .filter((l) => l.toLowerCase().includes(filter.toLowerCase()))
                  .join("\n")
              : output) || t("noData")}
          </pre>
        </>
      ) : (
        <Empty text={busy ? t("loading") : t("query")} />
      )}
    </Card>
  );
}
function Capabilities({ s }: { s: Snapshot }) {
  const { t } = useTranslation();
  return (
    <Card>
      <h2>{t("capabilities")}</h2>
      <p>{t("capabilityHint")}</p>
      <div className="capability-grid">
        {s.capabilities.map((c) => (
          <details key={c.id}>
            <summary>
              <span
                className={`cap-dot ${c.state === "Supported" ? "ok" : ""}`}
              />
              {c.id}
              <span className="cap-status">
                {c.state === "Supported" ? t("available") : t("unavailable")}
              </span>
            </summary>
            <p>{c.reason}</p>
            <code>{c.source}</code>
          </details>
        ))}
      </div>
    </Card>
  );
}
function Cleaner({
  plan,
  busy,
  perform,
  ask,
  scan,
}: {
  plan: Plan | undefined;
  busy: boolean;
  perform: Perform;
  ask: Ask;
  scan: () => Promise<unknown>;
}) {
  const { t } = useTranslation();
  const [selected, setSelected] = useState<string[]>([]);
  const [result, setResult] = useState<unknown>(null);
  useEffect(() => {
    setSelected([]);
    setResult(null);
  }, [plan?.id]);
  const run = async (dryRun: boolean) => {
    const r = await perform(() => call("clean", { selected, dryRun }));
    if (r !== undefined) {
      setResult(r);
      if (!dryRun) setSelected([]);
    }
  };
  return (
    <Card>
      <div className="card-heading">
        <h2>{t("plan")}</h2>
        <span className="pill">{t("safe")}</span>
      </div>
      {plan ? (
        <>
          <dl>
            <div>
              <dt>{t("source")}</dt>
              <dd>{plan.root}</dd>
            </div>
            <div>
              <dt>{t("estimate")}</dt>
              <dd>{bytes(plan.estimated_bytes)}</dd>
            </div>
            <div>
              <dt>{t("count")}</dt>
              <dd>{plan.files.length}</dd>
            </div>
          </dl>
          <p className="warning">
            <AlertTriangle size={15} />
            {t("irreversible")}
          </p>
          <div className="toolbar">
            <label>
              <input
                type="checkbox"
                checked={
                  !!plan.files.length && selected.length === plan.files.length
                }
                onChange={(e) =>
                  setSelected(
                    e.target.checked ? plan.files.map((f) => f.name) : [],
                  )
                }
              />
              {t("selection")} ({selected.length})
            </label>
            <button
              disabled={busy || !selected.length}
              onClick={() => void run(true)}
            >
              {t("dryRun")}
            </button>
            <button
              className="danger"
              disabled={busy || !selected.length}
              onClick={() => ask(t("confirmDelete"), () => void run(false))}
            >
              <Trash2 size={15} />
              {t("deleteSelected")}
            </button>
          </div>
          <div className="file-list">
            {plan.files.map((file) => (
              <label key={file.name}>
                <input
                  type="checkbox"
                  checked={selected.includes(file.name)}
                  onChange={(e) =>
                    setSelected((s) =>
                      e.target.checked
                        ? [...s, file.name]
                        : s.filter((n) => n !== file.name),
                    )
                  }
                />
                <code>{file.name}</code>
                <span>{bytes(file.allocated)}</span>
              </label>
            ))}
          </div>
          <p>{t("measurement")}</p>
        </>
      ) : (
        <Empty text={t("emptyPlan")} />
      )}
      <button disabled={busy} onClick={() => void scan()}>
        <ScanLine size={16} />
        {t("runScan")}
      </button>
      {result !== null && (
        <>
          <h3>{t("result")}</h3>
          <pre>{JSON.stringify(result, null, 2)}</pre>
        </>
      )}
    </Card>
  );
}
function AdminCache({
  perform,
  ask,
  busy,
}: {
  perform: Perform;
  ask: Ask;
  busy: boolean;
}) {
  const { t } = useTranslation();
  const [daemon, setDaemon] = useState<string | null>(null);
  const [keep, setKeep] = useState(3);
  const [output, setOutput] = useState("");
  return (
    <Card>
      <h2>{t("cacheAdmin")}</h2>
      <p>{t("cacheWarning")}</p>
      <div className="toolbar">
        <button
          disabled={busy}
          onClick={() =>
            void perform(async () => {
              const v = await call<string>("daemon_status");
              setDaemon(v);
              return v;
            })
          }
        >
          <Shield size={15} />
          {t("checkDaemon")}
        </button>
        <span>{daemon ? `${t("version")} ${daemon}` : t("daemonMissing")}</span>
      </div>
      <div className="toolbar">
        <label>
          {t("keep")}
          <input
            type="number"
            min={3}
            max={20}
            value={keep}
            onChange={(e) => setKeep(Number(e.target.value))}
          />
        </label>
        <button
          disabled={busy || !daemon || keep < 3 || keep > 20}
          onClick={() =>
            ask(
              t("cacheWarning"),
              () =>
                void perform(async () => {
                  const r = await call<string>("trim_package_cache", { keep });
                  setOutput(r);
                  return r;
                }),
            )
          }
        >
          {t("adminRun")}
        </button>
      </div>
      {output && <pre>{output}</pre>}
    </Card>
  );
}
function Automation({ perform, busy }: { perform: Perform; busy: boolean }) {
  const { t } = useTranslation();
  const [frequency, setFrequency] = useState("weekly");
  const [ac, setAc] = useState(true);
  return (
    <Card>
      <h2>{t("auto")}</h2>
      <p>{t("automaticOff")}</p>
      <p>{t("scheduleWarning")}</p>
      <div className="settings-form">
        <label>
          {t("frequency")}
          <select
            value={frequency}
            onChange={(e) => setFrequency(e.target.value)}
          >
            {["daily", "weekly", "monthly"].map((f) => (
              <option key={f} value={f}>
                {t(f)}
              </option>
            ))}
          </select>
        </label>
        <label className="check-label">
          <input
            type="checkbox"
            checked={ac}
            onChange={(e) => setAc(e.target.checked)}
          />
          {t("ac")}
        </label>
      </div>
      <div className="actions">
        <button
          className="primary"
          disabled={busy}
          onClick={() =>
            void perform(
              () =>
                call("schedule", {
                  config: { enabled: true, frequency, ac_only: ac },
                }),
              "saved",
            )
          }
        >
          {t("enable")}
        </button>
        <button
          disabled={busy}
          onClick={() =>
            void perform(
              () =>
                call("schedule", {
                  config: { enabled: false, frequency, ac_only: ac },
                }),
              "saved",
            )
          }
        >
          {t("disable")}
        </button>
      </div>
    </Card>
  );
}
function HistoryPanel({ perform, ask }: { perform: Perform; ask: Ask }) {
  const { t, i18n } = useTranslation();
  const [rows, setRows] = useState<
    { id: number; at: number; category: string; detail: unknown }[]
  >([]);
  const [filter, setFilter] = useState("");
  const reload = async () => {
    const r = await perform(() => call<typeof rows>("history"));
    if (r) setRows(r);
  };
  useEffect(() => {
    void reload();
  }, []);
  return (
    <Card>
      <div className="toolbar">
        <input
          aria-label={t("historySearch")}
          placeholder={t("historySearch")}
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
        />
        <button onClick={() => void reload()}>
          <RefreshCw size={15} />
          {t("refresh")}
        </button>
        <button onClick={() => download("archpulse-history.json", rows)}>
          {t("export")}
        </button>
        <button
          onClick={() =>
            ask(
              t("confirmClear"),
              () =>
                void perform(async () => {
                  await call("clear_history");
                  setRows([]);
                }),
            )
          }
        >
          {t("clear")}
        </button>
      </div>
      {rows.length ? (
        rows
          .filter((r) =>
            `${r.category} ${JSON.stringify(r.detail)}`
              .toLowerCase()
              .includes(filter.toLowerCase()),
          )
          .map((r) => (
            <details key={r.id}>
              <summary>
                <History size={16} />
                {new Intl.DateTimeFormat(i18n.language, {
                  dateStyle: "medium",
                  timeStyle: "short",
                }).format(r.at * 1000)}
                <span>{r.category}</span>
              </summary>
              <pre>{JSON.stringify(r.detail, null, 2)}</pre>
            </details>
          ))
      ) : (
        <Empty text={t("noHistory")} />
      )}
    </Card>
  );
}
function SettingsPanel({ perform, busy }: { perform: Perform; busy: boolean }) {
  const { t, i18n } = useTranslation();
  const { settings, setSettings } = useApp();
  const [draft, setDraft] = useState(settings);
  const update = <K extends keyof AppSettings>(key: K, value: AppSettings[K]) =>
    setDraft((s) => ({ ...s, [key]: value }));
  const save = async (s: AppSettings) => {
    await call("save_settings", { settings: s });
    setSettings(s);
    setDraft(s);
    await i18n.changeLanguage(s.language);
  };
  return (
    <Card>
      <div className="settings-form">
        <label>
          {t("language")}
          <select
            value={draft.language}
            onChange={(e) => update("language", e.target.value)}
          >
            <option value="en">English</option>
            <option value="de">Deutsch</option>
            <option value="pt-BR">Português (Brasil)</option>
          </select>
        </label>
        <label>
          {t("theme")}
          <select
            value={draft.theme}
            onChange={(e) => update("theme", e.target.value)}
          >
            {["dark", "light", "amoled", "arch", "cyberpunk", "system"].map(
              (th) => (
                <option key={th} value={th}>
                  {t(th === "system" ? "systemTheme" : th)}
                </option>
              ),
            )}
          </select>
        </label>
        <label>
          {t("accent")}
          <input
            type="color"
            value={draft.accent}
            onChange={(e) => update("accent", e.target.value)}
          />
        </label>
        <label>
          {t("interval")}
          <input
            type="number"
            min={1000}
            max={60000}
            step={1000}
            value={draft.interval_ms}
            onChange={(e) => update("interval_ms", Number(e.target.value))}
          />
        </label>
        <label>
          {t("retention")}
          <input
            type="number"
            min={1}
            max={3650}
            value={draft.retention_days}
            onChange={(e) => update("retention_days", Number(e.target.value))}
          />
        </label>
        <label className="check-label">
          <input
            type="checkbox"
            checked={draft.reduced_motion}
            onChange={(e) => update("reduced_motion", e.target.checked)}
          />
          {t("reduced")}
        </label>
        <label className="check-label">
          <input
            type="checkbox"
            checked={draft.expert}
            onChange={(e) => update("expert", e.target.checked)}
          />
          {t("expert")}
        </label>
      </div>
      <div className="actions wrap">
        <button
          className="primary"
          disabled={busy}
          onClick={() => void perform(() => save(draft), "saved")}
        >
          <Check size={15} />
          {t("save")}
        </button>
        <button onClick={() => download("archpulse-settings.json", settings)}>
          {t("export")}
        </button>
        <label className="file-button">
          {t("import")}
          <input
            type="file"
            accept="application/json,.json"
            onChange={(e) => {
              const file = e.target.files?.[0];
              if (file)
                void perform(async () => {
                  if (file.size > 65536)
                    throw new Error("InvalidConfiguration");
                  const parsed: unknown = JSON.parse(await file.text());
                  await save(parsed as AppSettings);
                }, "saved");
              e.target.value = "";
            }}
          />
        </label>
        <button
          disabled={busy}
          onClick={() =>
            void perform(
              () => save({ ...defaults, language: i18n.language }),
              "saved",
            )
          }
        >
          {t("reset")}
        </button>
      </div>
    </Card>
  );
}
