import type { FlowStats } from "../src/generated/FlowStats.js";

/** One nonempty bin in map coordinates. */
export interface FlowCell {
  x: number;
  y: number;
  width: number;
  height: number;
  count: number;
}

/** The visible density of each nonempty bin. */
export function flowCells(stats: FlowStats): FlowCell[] {
  return stats.bins.flatMap((bin, i) => {
    if (bin.count === 0) return [];
    const x = stats.area.x0 + (i % stats.columns) * stats.bucket;
    const y = stats.area.y0 + Math.floor(i / stats.columns) * stats.bucket;
    const width = Math.min(stats.bucket, stats.area.x1 - x);
    const height = Math.min(stats.bucket, stats.area.y1 - y);
    return width > 0 && height > 0 ? [{ x, y, width, height, count: bin.count }] : [];
  });
}

/** Limit labels to readable, currently visible bins. */
export function visibleFlowLabels(
  cells: readonly FlowCell[],
  view: { x0: number; y0: number; x1: number; y1: number },
  zoom: number,
  limit: number,
): FlowCell[] {
  return cells
    .filter(
      (cell) =>
        Math.min(cell.width, cell.height) * zoom >= 16 &&
        cell.x < view.x1 &&
        cell.y < view.y1 &&
        cell.x + cell.width > view.x0 &&
        cell.y + cell.height > view.y0,
    )
    .slice(0, Math.max(0, limit));
}

/** Draw a compact overview of the same bins shown on the map. */
export function drawFlowPreview(
  ctx: CanvasRenderingContext2D,
  stats: FlowStats,
  width: number,
  height: number,
): void {
  const sx = width / (stats.area.x1 - stats.area.x0);
  const sy = height / (stats.area.y1 - stats.area.y0);
  ctx.fillStyle = "#b3b0a8";
  ctx.fillRect(0, 0, width, height);
  for (const cell of flowCells(stats)) {
    const x = (cell.x - stats.area.x0) * sx;
    const y = (cell.y - stats.area.y0) * sy;
    const w = cell.width * sx;
    const h = cell.height * sy;
    ctx.fillStyle = "rgba(200, 67, 59, 0.55)";
    ctx.fillRect(x + w / 32, y + h / 32, (w * 30) / 32, (h * 30) / 32);
    ctx.strokeStyle = "#262a30";
    ctx.lineWidth = Math.min(w, h) / 32;
    ctx.strokeRect(x + w / 32, y + h / 32, (w * 30) / 32, (h * 30) / 32);
    if (Math.min(w, h) >= 16) {
      ctx.fillStyle = "#262a30";
      ctx.font = `bold ${String(Math.min(20, Math.min(w, h) * 0.7, (w * 0.9) / (String(cell.count).length * 0.65)))}px sans-serif`;
      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      ctx.fillText(String(cell.count), x + w / 2, y + h / 2);
    }
  }
}
