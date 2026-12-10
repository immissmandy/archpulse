import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { RefreshCw, Undo2 } from "lucide-react";
import { call } from "./api";
interface Entry {
  id: string;
  name: string;
  exec: string;
  source: string;
  hidden: boolean;
  desktop_scope: string;
}
interface Backup {
  id: string;
  created_at: number;
}
export default function Startup({
  perform,
  ask,
}: {
  perform: <T>(
    fn: () => Promise<T>,
    success?: string,
  ) => Promise<T | undefined>;
  ask: (text: string, fn: () => void) => void;
}) {
  const { t } = useTranslation();
  const [entries, setEntries] = useState<Entry[]>([]);
  const [backups, setBackups] = useState<Backup[]>([]);
  const [filter, setFilter] = useState("");
  const [busy, setBusy] = useState(false);
  const reload = async () => {
    const r = await perform(async () =>
      Promise.all([
        call<Entry[]>("autostart"),
        call<Backup[]>("startup_backups"),
      ]),
    );
    if (r) {
      setEntries(r[0]);
      setBackups(r[1]);
    }
  };
  useEffect(() => {
    void reload();
  }, []);
  const change = async (id: string, restore: boolean) => {
    setBusy(true);
    await perform(
      () => call(restore ? "restore_autostart" : "disable_autostart", { id }),
      "saved",
    );
    await reload();
    setBusy(false);
  };
  return (
    <section className="card">
      <h2>{t("xdgAutostart")}</h2>
      <p>{t("startupOverrideHint")}</p>
      <div className="toolbar">
        <input
          aria-label={t("filter")}
          placeholder={t("filter")}
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
        />
        <button onClick={() => void reload()}>
          <RefreshCw size={15} />
          {t("refresh")}
        </button>
      </div>
      {entries
        .filter((e) =>
          `${e.name} ${e.id}`.toLowerCase().includes(filter.toLowerCase()),
        )
        .map((e) => (
          <details key={e.id}>
            <summary>
              {e.name}
              <span className="pill">
                {e.hidden ? t("disabled") : t("enabled")}
              </span>
            </summary>
            <dl>
              <div>
                <dt>{t("source")}</dt>
                <dd>{e.source}</dd>
              </div>
              <div>
                <dt>Exec</dt>
                <dd>{e.exec}</dd>
              </div>
              <div>
                <dt>{t("desktop")}</dt>
                <dd>{e.desktop_scope || "—"}</dd>
              </div>
            </dl>
            <div className="actions">
              {backups.some((b) => b.id === e.id) ? (
                <button disabled={busy} onClick={() => void change(e.id, true)}>
                  <Undo2 size={15} />
                  {t("restore")}
                </button>
              ) : (
                <button
                  disabled={busy || e.hidden}
                  onClick={() =>
                    ask(t("confirmStartup"), () => void change(e.id, false))
                  }
                >
                  {t("disableEntry")}
                </button>
              )}
            </div>
          </details>
        ))}
      {backups
        .filter((b) => !entries.some((e) => e.id === b.id))
        .map((b) => (
          <div className="toolbar" key={b.id}>
            <span>{b.id}</span>
            <button disabled={busy} onClick={() => void change(b.id, true)}>
              {t("restore")}
            </button>
          </div>
        ))}
    </section>
  );
}
