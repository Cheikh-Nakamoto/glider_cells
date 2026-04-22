import React from "react";

interface Individual {
  id:            string;
  generation:    number;
  fitness_score: number;
  age:           number;
  offspring_count: number;
  kind:          string;
  mutations:     { kind: string; description: string }[];
}

interface Props {
  individual: Individual | null;
  onClose: () => void;
}

export function IndividualCard({ individual, onClose }: Props) {
  if (!individual) return null;

  return (
    <div className="fixed inset-0 flex items-center justify-center z-50 bg-black/60">
      <div className="bg-slate-900 border border-slate-700 rounded-2xl p-6 max-w-sm w-full mx-4 shadow-2xl">
        <div className="flex items-center justify-between mb-4">
          <h2 className="font-mono text-sm font-bold text-emerald-400">
            🧬 Individu
          </h2>
          <button
            onClick={onClose}
            className="text-slate-500 hover:text-slate-300 font-mono text-lg"
          >
            ×
          </button>
        </div>

        <table className="w-full text-xs font-mono mb-4">
          <tbody className="space-y-1">
            {[
              ["ID",          individual.id.slice(0, 12) + "…"],
              ["Type",        individual.kind],
              ["Génération",  individual.generation],
              ["Fitness",     individual.fitness_score.toFixed(4)],
              ["Âge",         individual.age],
              ["Descendants", individual.offspring_count],
            ].map(([k, v]) => (
              <tr key={String(k)} className="border-b border-slate-800">
                <td className="py-1 pr-4 text-slate-500">{k}</td>
                <td className="text-slate-200">{String(v)}</td>
              </tr>
            ))}
          </tbody>
        </table>

        {individual.mutations.length > 0 && (
          <>
            <p className="text-slate-500 text-xs font-mono mb-1">Mutations</p>
            <ul className="space-y-1">
              {individual.mutations.map((m, i) => (
                <li key={i} className="text-xs font-mono text-amber-400">
                  [{m.kind}] {m.description}
                </li>
              ))}
            </ul>
          </>
        )}
      </div>
    </div>
  );
}
