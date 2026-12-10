import {
  ResponsiveContainer,
  AreaChart,
  Area,
  XAxis,
  YAxis,
  Tooltip,
  CartesianGrid,
} from "recharts";
export default function Charts({
  samples,
}: {
  samples: { at: number; cpu: number; ram: number }[];
}) {
  return (
    <div className="chart">
      <ResponsiveContainer width="100%" height="100%">
        <AreaChart
          data={samples}
          margin={{ top: 15, right: 10, bottom: 0, left: -26 }}
        >
          <defs>
            <linearGradient id="cpu-fill" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="var(--accent)" stopOpacity={0.22} />
              <stop offset="100%" stopColor="var(--accent)" stopOpacity={0} />
            </linearGradient>
          </defs>
          <CartesianGrid
            stroke="var(--border)"
            vertical={false}
            strokeDasharray="3 6"
          />
          <XAxis
            dataKey="at"
            tickFormatter={(v) =>
              new Date(Number(v) * 1000).toLocaleTimeString([], {
                hour: "2-digit",
                minute: "2-digit",
              })
            }
            minTickGap={70}
            tick={{ fill: "var(--muted)", fontSize: 10 }}
            axisLine={false}
            tickLine={false}
          />
          <YAxis
            domain={[0, 100]}
            ticks={[0, 25, 50, 75, 100]}
            tick={{ fill: "var(--muted)", fontSize: 10 }}
            axisLine={false}
            tickLine={false}
          />
          <Tooltip
            contentStyle={{
              background: "var(--surface)",
              border: "1px solid var(--border)",
              borderRadius: 8,
            }}
            labelFormatter={(v) =>
              new Date(Number(v) * 1000).toLocaleTimeString()
            }
            formatter={(v) => `${Number(v).toFixed(1)}%`}
          />
          <Area
            type="monotone"
            dataKey="ram"
            name="RAM"
            stroke="#a78bfa"
            strokeWidth={2}
            fill="transparent"
            isAnimationActive={false}
          />
          <Area
            type="monotone"
            dataKey="cpu"
            name="CPU"
            stroke="var(--accent)"
            strokeWidth={2}
            fill="url(#cpu-fill)"
            isAnimationActive={false}
          />
        </AreaChart>
      </ResponsiveContainer>
    </div>
  );
}
