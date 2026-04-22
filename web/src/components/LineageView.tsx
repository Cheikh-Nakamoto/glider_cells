import React from "react";

interface Individual {
  id:            string;
  generation:    number;
  fitness_score: number;
  age:           number;
  offspring_count: number;
  kind:          string;
}

interface Props {
  population: unknown[];
}

const KIND_COLORS: Record<string, string> = {
  SingleGlider:  "text-emerald-400",
  GliderColony:  "text-cyan-400",
  Gun:           "text-purple-400",
  SelfRepairing: "text-amber-400",
  StableCircuit: "text-blue-400",
  Composite:     "text-rose-400",
};

export function LineageView({ population }: Props) {
  const individuals = population as Individual[];

  if (individuals.length === 0) {
    return (
      <div className="p-4 bg-slate-900 rounded-xl border border-slate-700">
        <h3 className="text-slate-300 font-mono text-sm font-semibold mb-2">Population</h3>
        <p className="text-slate-600 font-mono text-xs">Aucun individu</p>
      </div>
    );
  }

  const sorted = [...individuals]
    .sort((a, b) => b.fitness_score - a.fitness_score)
    .slice(0, 10);

  return (
    <div className="p-4 bg-slate-900 rounded-xl border border-slate-700">
      <div className="flex items-center justify-between mb-3">
        <h3 className="text-slate-300 font-mono text-sm font-semibold">
          Population (top 10 / {individuals.length})
        </h3>
      </div>

      <div className="overflow-x-auto">
        <table className="w-full text-xs font-mono">
          <thead>
            <tr className="text-slate-500 border-b border-slate-800">
              <th className="text-left pb-1 pr-3">Type</th>
              <th className="text-right pb-1 pr-3">Fitness</th>
              <th className="text-right pb-1 pr-3">Âge</th>
              <th className="text-right pb-1">Descendants</th>
            </tr>
          </thead>
          <tbody>
            {sorted.map((ind) => (
              <tr key={ind.id} className="border-b border-slate-800/50 hover:bg-slate-800/30">
                <td className={`py-1 pr-3 ${KIND_COLORS[ind.kind] ?? "text-slate-400"}`}>
                  {ind.kind}
                </td>
                <td className="text-right pr-3 text-slate-300">
                  {ind.fitness_score.toFixed(3)}
                </td>
                <td className="text-right pr-3 text-slate-400">
                  {ind.age}
                </td>
                <td className="text-right text-slate-400">
                  {ind.offspring_count}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
