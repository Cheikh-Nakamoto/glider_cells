import { useState, useCallback } from "react";

export interface MetricsHistoryPoint {
  generation:   number;
  mean_fitness: number;
  max_fitness:  number;
  min_fitness:  number;
  diversity:    number;
}

const MAX_HISTORY = 200;

export function useMetrics() {
  const [history, setHistory] = useState<MetricsHistoryPoint[]>([]);

  const push = useCallback((snapshot: {
    generation:   number;
    mean_fitness: number;
    max_fitness:  number;
    min_fitness:  number;
    diversity:    number;
  }) => {
    setHistory(prev => {
      const next = [...prev, {
        generation:   snapshot.generation,
        mean_fitness: snapshot.mean_fitness,
        max_fitness:  snapshot.max_fitness,
        min_fitness:  snapshot.min_fitness ?? 0,
        diversity:    snapshot.diversity   ?? 0,
      }];
      return next.length > MAX_HISTORY ? next.slice(next.length - MAX_HISTORY) : next;
    });
  }, []);

  const reset = useCallback(() => setHistory([]), []);

  return { history, push, reset };
}
