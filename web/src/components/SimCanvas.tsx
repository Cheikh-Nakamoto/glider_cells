import React from "react";

interface Props {
  canvasRef: React.RefObject<HTMLCanvasElement>;
  width:     number;
  height:    number;
  cellSize?: number;
}

export function SimCanvas({ canvasRef, width, height, cellSize = 1 }: Props) {
  return (
    <div className="relative border border-slate-700 rounded-xl overflow-hidden shadow-2xl bg-slate-900">
      {/* Header overlay */}
      <div className="absolute top-2 left-2 z-10 flex gap-2">
        <span className="text-[10px] font-mono text-slate-500 bg-slate-950/80 px-2 py-0.5 rounded">
          {width}×{height}
        </span>
      </div>

      <canvas
        ref={canvasRef}
        id="sim-canvas"
        width={width}
        height={height}
        style={{
          width:          width  * cellSize,
          height:         height * cellSize,
          imageRendering: "pixelated",
          cursor:         "crosshair",
          display:        "block",
        }}
      />
    </div>
  );
}
