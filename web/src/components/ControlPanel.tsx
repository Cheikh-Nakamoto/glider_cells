import React from "react";

interface Props {
  running:          boolean;
  generation:       number;
  onStart:          () => void;
  onPause:          () => void;
  onStep:           () => void;
  onMutationChange: (v: number) => void;
  onSurvivalChange: (v: number) => void;
}

function Slider({
  label, min, max, step, defaultValue, onChange
}: {
  label: string; min: number; max: number; step: number;
  defaultValue: number; onChange: (v: number) => void;
}) {
  const [value, setValue] = React.useState(defaultValue);
  return (
    <label className="flex flex-col gap-1">
      <div className="flex justify-between">
        <span className="text-slate-400 text-xs font-mono">{label}</span>
        <span className="text-emerald-400 text-xs font-mono">{value.toFixed(2)}</span>
      </div>
      <input
        type="range" min={min} max={max} step={step} value={value}
        onChange={e => {
          const v = parseFloat(e.target.value);
          setValue(v);
          onChange(v);
        }}
        className="accent-emerald-500 w-full"
      />
    </label>
  );
}

export function ControlPanel({
  running, generation, onStart, onPause, onStep,
  onMutationChange, onSurvivalChange
}: Props) {
  return (
    <div className="flex flex-col gap-5 p-5 bg-slate-900 rounded-xl border border-slate-700">

      {/* Titre */}
      <h2 className="text-slate-300 font-mono text-sm font-semibold tracking-wider uppercase">
        Contrôles
      </h2>

      {/* Génération */}
      <div className="flex items-center gap-2 bg-slate-800 rounded-lg px-3 py-2">
        <span className="text-slate-400 text-xs font-mono">Génération</span>
        <span className="ml-auto text-emerald-400 font-mono font-bold text-base">
          {generation.toLocaleString()}
        </span>
      </div>

      {/* Boutons Run/Pause/Step */}
      <div className="flex gap-2">
        <button
          id="btn-run-pause"
          onClick={running ? onPause : onStart}
          className={`flex-1 px-3 py-2 rounded-lg font-mono text-sm font-medium transition-colors ${
            running
              ? "bg-amber-600 hover:bg-amber-500 text-white"
              : "bg-emerald-600 hover:bg-emerald-500 text-white"
          }`}
        >
          {running ? "⏸ Pause" : "▶ Run"}
        </button>
        <button
          id="btn-step"
          onClick={onStep}
          disabled={running}
          className="px-3 py-2 bg-slate-700 hover:bg-slate-600 rounded-lg font-mono text-sm
                     disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
        >
          ⏭ Step
        </button>
      </div>

      {/* Séparateur */}
      <div className="border-t border-slate-700" />

      {/* Paramètres */}
      <div className="flex flex-col gap-4">
        <h3 className="text-slate-500 text-xs font-mono uppercase tracking-wider">
          Paramètres évolutifs
        </h3>

        <Slider
          label="Taux de mutation"
          min={0} max={0.5} step={0.01} defaultValue={0.1}
          onChange={onMutationChange}
        />

        <Slider
          label="Taux de survie"
          min={0.1} max={0.9} step={0.05} defaultValue={0.4}
          onChange={onSurvivalChange}
        />
      </div>
    </div>
  );
}
