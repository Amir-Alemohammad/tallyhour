import type { DurationKpi } from "../types/generated/DurationKpi";
import type { MoneyKpi } from "../types/generated/MoneyKpi";
import type { KpiPart } from "../types/reports";

/** Splits the formatted KPI values into the pieces a tile styles separately. */
export class KpiParts {
  static duration(kpi: DurationKpi): KpiPart[] {
    const parts: KpiPart[] = [
      { text: `${kpi.sign}${kpi.hours}`, kind: "value" },
      { text: "h", kind: "unit" },
    ];
    if (kpi.minutes !== null) {
      parts.push({ text: kpi.minutes, kind: "value" }, { text: "m", kind: "unit" });
    }
    return parts;
  }

  static money(kpi: MoneyKpi): KpiPart[] {
    const parts: KpiPart[] = [{ text: kpi.amount, kind: "value" }];
    if (kpi.prefix !== "") parts.unshift({ text: kpi.prefix, kind: "currency" });
    if (kpi.suffix !== "") parts.push({ text: kpi.suffix, kind: "currency" });
    return parts;
  }
}
