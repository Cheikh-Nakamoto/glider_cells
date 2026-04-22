import { useEffect, useRef, useState, useCallback } from "react";

export interface SimParams {
  gridWidth:      number;
  gridHeight:     number;
  populationSize: number;
  survivalRate:   number;
  mutationRate:   number;
  experiment:     "compact_space" | "resource_race" | "hostile_zone" | "speed_race";
}

export interface MetricsSnapshot {
  generation:   number;
  pop_size:     number;
  mean_fitness: number;
  max_fitness:  number;
  min_fitness:  number;
  diversity:    number;
}

export function useSimulation(params: SimParams) {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const simRef    = useRef<any>(null);
  const rafRef    = useRef<number>(0);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  const [generation, setGeneration] = useState(0);
  const [metrics,    setMetrics]    = useState<MetricsSnapshot | null>(null);
  const [population, setPopulation] = useState<unknown[]>([]);
  const [running,    setRunning]    = useState(false);
  const [wasmReady,  setWasmReady]  = useState(false);

  // Chargement asynchrone du module WASM
  useEffect(() => {
    async function loadWasm() {
      try {
        const wasm = await import("../wasm/glider_evolution");
        await (wasm as { default: () => Promise<void> }).default();

        const configJson = JSON.stringify({
          grid_width:               params.gridWidth,
          grid_height:              params.gridHeight,
          population_size:          params.populationSize,
          survival_rate:            params.survivalRate,
          mutation_rate_positional: params.mutationRate,
          experiment:               params.experiment,
          steps_per_generation:     30,
          random_seed:              42,
        });

        // eslint-disable-next-line @typescript-eslint/no-explicit-any
        simRef.current = new (wasm as any).WasmSimulation(configJson);
        setWasmReady(true);
      } catch (err) {
        console.error("Impossible de charger le module WASM:", err);
      }
    }
    loadWasm();
    // Cleanup RAF on unmount
    return () => cancelAnimationFrame(rafRef.current);
  }, []);

  // Boucle requestAnimationFrame
  const loop = useCallback(() => {
    const sim    = simRef.current;
    const canvas = canvasRef.current;
    if (!sim || !canvas) return;

    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    sim.tick();
    sim.render(ctx, 1);

    setGeneration(sim.generation);
    setMetrics(sim.get_metrics());
    setPopulation(sim.get_population() ?? []);

    rafRef.current = requestAnimationFrame(loop);
  }, []);

  const start = useCallback(() => {
    setRunning(true);
    rafRef.current = requestAnimationFrame(loop);
  }, [loop]);

  const pause = useCallback(() => {
    setRunning(false);
    cancelAnimationFrame(rafRef.current);
  }, []);

  const step = useCallback(() => {
    const sim    = simRef.current;
    const canvas = canvasRef.current;
    if (!sim || !canvas) return;
    const ctx = canvas.getContext("2d");
    if (ctx) { sim.tick(); sim.render(ctx, 1); }
    setGeneration(sim.generation);
    setMetrics(sim.get_metrics());
    setPopulation(sim.get_population() ?? []);
  }, []);

  const setMutationRate = useCallback((rate: number) => {
    simRef.current?.set_mutation_rate(rate);
  }, []);

  const setSurvivalRate = useCallback((rate: number) => {
    simRef.current?.set_survival_rate(rate);
  }, []);

  return {
    canvasRef, generation, metrics, population, running, wasmReady,
    start, pause, step, setMutationRate, setSurvivalRate,
  };
}
