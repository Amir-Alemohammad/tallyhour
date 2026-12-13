import type { CalendarBlockView } from "../types/generated/CalendarBlockView";

/** Groups a day's blocks into clusters of mutually reachable overlaps, by displayed extent. */
export class BlockClusters {
  static of(blocks: CalendarBlockView[]): CalendarBlockView[][] {
    const ordered = [...blocks].sort((a, b) => a.top - b.top || b.height - a.height);
    const clusters: CalendarBlockView[][] = [];
    let bottom = Number.NEGATIVE_INFINITY;
    for (const block of ordered) {
      if (block.top >= bottom) clusters.push([]);
      clusters[clusters.length - 1].push(block);
      bottom = Math.max(bottom, block.top + block.height);
    }
    return clusters;
  }
}
