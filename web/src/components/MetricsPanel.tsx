import React from "react";
import {
  LineChart, Line, XAxis, YAxis, Tooltip,
  ResponsiveContainer, Legend, CartesianGrid,
} from "recharts";
import type { MetricsHistoryPoint } from "../hooks/useMetrics";

interface Props {
  history: MetricsHistoryPoint[];
}

export function MetricsPanel({ history }: Props) {
  const last = history[history.length - 1];

  return (
    <div className="p-4 bg-slate-900 rounded-xl border border-slate-700">
      <div className="flex items-center justify-between mb-3">
        <h3 className="text-slate-300 font-mono text-sm font-semibold">Fitness</h3>
        {last && (
          <div className="flex gap-3 text-xs font-mono">
            <span className="text-emerald-400">
              moy: {last.mean_fitness.toFixed(3)}
            </span>
            <span className="text-amber-400">
              max: {last.max_fitness.toFixed(3)}
            </span>
            <span className="text-blue-400">
              div: {(last.diversity * 100).toFixed(0)}%
            </span>
          </div>
        )}
      </div>

      <ResponsiveContainer width="100%" height={160}>
        <LineChart data={history} margin={{ top: 2, right: 4, left: -20, bottom: 0 }}>
          <CartesianGrid strokeDasharray="3 3" stroke="#1e293b" />
          <XAxis
            dataKey="generation"
            stroke="#475569"
            tick={{ fontSize: 9, fontFamily: "monospace" }}
          />
          <YAxis
            domain={[0, 1]}
            stroke="#475569"
            tick={{ fontSize: 9, fontFamily: "monospace" }}
          />
          <Tooltip
            contentStyle={{ background: "#0f172a", border: "1px solid #334155", fontSize: 11 }}
            labelStyle={{ color: "#94a3b8", fontFamily: "monospace" }}
          />
          <Legend wrapperStyle={{ fontSize: 10, fontFamily: "monospace" }} />
          <Line
            dataKey="mean_fitness" stroke="#34d399" dot={false}
            strokeWidth={2} name="Moy." isAnimationActive={false}
          />
          <Line
            dataKey="max_fitness"  stroke="#f59e0b" dot={false}
            strokeWidth={2} name="Max"  isAnimationActive={false}
          />
          <Line
            dataKey="diversity"    stroke="#60a5fa" dot={false}
            strokeWidth={1.5} name="Div." isAnimationActive={false}
            strokeDasharray="4 2"
          />
        </LineChart>
      </ResponsiveContainer>
    </div>
  );
}
