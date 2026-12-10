import { useState } from "react";
import { useTranslation } from "react-i18next";
import { FolderSearch, Square } from "lucide-react";
import { ResponsiveContainer, Treemap } from "recharts";
import { call, bytes } from "./api";
interface Entry {
  path: string;
  bytes: number;
  allocated: number;
}
interface Analysis {
  root: string;
  examined: number;
  logical_bytes: number;
  allocated_bytes: number;
  largest: Entry[];
  extensions: Record<string, number>;
  duplicates: Entry[][];
  warnings: string[];
  truncated: boolean;
}
export default function StorageAnalysis({
  perform,
}: {
  perform: <T>(
    fn: () => Promise<T>,
    success?: string,
  ) => Promise<T | undefined>;
}) {
  const { t } = useTranslation();
  const [path, setPath] = useState("");
  const [busy, setBusy] = useState(false);
  const [data, setData] = useState<Analysis | null>(null);
  const run = async () => {
    setBusy(true);
    setData(null);
    const r = await perform(() =>
      call<Analysis>("analyze_directory", { path }),
    );
    if (r) setData(r);
    setBusy(false);
  };
  return (
    <section className="card">
      <h2>{t("directoryAnalysis")}</h2>
      <p>{t("analysisLimits")}</p>
      <div className="toolbar">
        <input
          aria-label={t("directory")}
          placeholder="/home/…"
          value={path}
          onChange={(e) => setPath(e.target.value)}
        />
        <button
          className="primary"
          disabled={busy || !path}
          onClick={() => void run()}
        >
          <FolderSearch size={16} />
          {t("start")}
        </button>
        <button
          disabled={!busy}
          onClick={() => void perform(() => call("cancel_scan"))}
        >
          <Square size={14} />
          {t("cancel")}
        </button>
      </div>
      {data && (
        <>
          <dl>
            <div>
              <dt>{t("examined")}</dt>
              <dd>{data.examined}</dd>
            </div>
            <div>
              <dt>{t("logical")}</dt>
              <dd>{bytes(data.logical_bytes)}</dd>
            </div>
            <div>
              <dt>{t("estimate")}</dt>
              <dd>{bytes(data.allocated_bytes)}</dd>
            </div>
          </dl>
          {data.truncated && (
            <p className="warning">{t("analysisTruncated")}</p>
          )}
          <h3>{t("fileTypes")}</h3>
          <div style={{ height: 220 }}>
            <ResponsiveContainer width="100%" height="100%">
              <Treemap
                data={Object.entries(data.extensions)
                  .sort((a, b) => b[1] - a[1])
                  .slice(0, 20)
                  .map(([name, size]) => ({ name, size }))}
                dataKey="size"
                nameKey="name"
                stroke="var(--bg)"
                fill="#147f99"
                isAnimationActive={false}
              />
            </ResponsiveContainer>
          </div>
          <h3>{t("largestFiles")}</h3>
          <div className="table-scroll">
            <table>
              <thead>
                <tr>
                  <th>{t("name")}</th>
                  <th>{t("logical")}</th>
                  <th>{t("estimate")}</th>
                </tr>
              </thead>
              <tbody>
                {data.largest.map((f) => (
                  <tr key={f.path}>
                    <td title={f.path}>{f.path}</td>
                    <td>{bytes(f.bytes)}</td>
                    <td>{bytes(f.allocated)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <h3>
            {t("duplicates")} ({data.duplicates.length})
          </h3>
          <p>{t("duplicateHint")}</p>
          {data.duplicates.map((group, i) => (
            <details key={i}>
              <summary>
                {group.length} × {bytes(group[0].bytes)}
              </summary>
              {group.map((f) => (
                <pre key={f.path}>{f.path}</pre>
              ))}
            </details>
          ))}
          {data.warnings.length > 0 && (
            <details>
              <summary>{t("warnings")}</summary>
              <pre>{data.warnings.join("\n")}</pre>
            </details>
          )}
        </>
      )}
    </section>
  );
}
