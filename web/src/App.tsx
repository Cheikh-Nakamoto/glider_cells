import React from "react";
import { useSimulation } from "./hooks/useSimulation";
import { useMetrics }    from "./hooks/useMetrics";
import { SimCanvas }     from "./components/SimCanvas";
import { ControlPanel }  from "./components/ControlPanel";
import { MetricsPanel }  from "./components/MetricsPanel";
import { LineageView }   from "./components/LineageView";

const GRID_W = 300;
const GRID_H = 200;

export default function App() {
  const sim = useSimulation({
    gridWidth:      GRID_W,
    gridHeight:     GRID_H,
    populationSize: 50,
    survivalRate:   0.4,
    mutationRate:   0.1,
    experiment:     "compact_space",
  });

  const { history, push } = useMetrics();

  React.useEffect(() => {
    if (sim.metrics) push(sim.metrics);
  }, [sim.metrics]);

  if (!sim.wasmReady) {
    return (
      <div className="flex flex-col items-center justify-center h-screen bg-slate-950 gap-4">
        <div className="text-4xl animate-bounce">🧬</div>
        <p className="text-emerald-400 font-mono text-sm tracking-widest">
          Chargement du module WASM…
        </p>
        <div className="w-48 h-1 bg-slate-800 rounded-full overflow-hidden">
          <div className="h-full bg-emerald-500 animate-pulse rounded-full" style={{ width: "60%" }} />
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 p-6">
      <header className="mb-6 flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-mono font-bold text-emerald-400">
            🧬 Glider Evolution
          </h1>
          <p className="text-slate-400 text-xs font-mono mt-1">
            Sélection naturelle · Jeu de la Vie · Rust + WebAssembly
          </p>
        </div>
        <span className="text-xs font-mono text-slate-600 border border-slate-800 px-3 py-1 rounded-full">
          v0.1.0
        </span>
      </header>

      <div className="grid grid-cols-1 xl:grid-cols-[1fr_320px] gap-6">

        {/* Colonne principale : canvas + graphes */}
        <div className="flex flex-col gap-4">
          <SimCanvas
            canvasRef={sim.canvasRef}
            width={GRID_W}
            height={GRID_H}
            cellSize={3}
          />
          <MetricsPanel history={history} />
          <LineageView population={sim.population} />
        </div>

        {/* Panneau de contrôle */}
        <div className="flex flex-col gap-4">
          <ControlPanel
            running={sim.running}
            generation={sim.generation}
            onStart={sim.start}
            onPause={sim.pause}
            onStep={sim.step}
            onMutationChange={sim.setMutationRate}
            onSurvivalChange={sim.setSurvivalRate}
          />
        </div>
      </div>
    </div>
  );
}
