import { derived, get, writable, type Readable } from "svelte/store";
import {
  DEFAULT_GROUP_BY,
  DEFAULT_TAB,
  DETAIL_PAGE_SIZE,
  EMPTY_FILTER,
} from "../constants/reports";
import type { ReportsApi } from "../types/api";
import type { GroupBy } from "../types/generated/GroupBy";
import type { PeriodInput } from "../types/generated/PeriodInput";
import type { ReportFilterInput } from "../types/generated/ReportFilterInput";
import type { ReportView } from "../types/generated/ReportView";
import type { PresetChoice, ReportScope, ReportTab, ShiftDirection } from "../types/reports";
import { ErrorReporter } from "./ErrorReporter";
import type { ReportPeriodStore } from "./ReportPeriodStore";
import type { ToastStore } from "./ToastStore";

/** The report on screen: its query state and the latest answer. */
export class ReportsStore {
  private readonly viewState = writable<ReportView | null>(null);
  private readonly tabState = writable<ReportTab>(DEFAULT_TAB);
  private readonly filterState = writable<ReportFilterInput>({ ...EMPTY_FILTER });
  private readonly groupByState = writable<GroupBy>(DEFAULT_GROUP_BY);
  private readonly errors: ErrorReporter;
  private detailLimit = DETAIL_PAGE_SIZE;
  private requestCount = 0;
  private loaded = false;

  readonly view: Readable<ReportView | null> = { subscribe: this.viewState.subscribe };
  readonly tab: Readable<ReportTab> = { subscribe: this.tabState.subscribe };
  readonly filter: Readable<ReportFilterInput> = { subscribe: this.filterState.subscribe };
  readonly groupBy: Readable<GroupBy> = { subscribe: this.groupByState.subscribe };
  readonly filtersActive: Readable<boolean> = derived(
    this.filterState,
    (filter) =>
      filter.project_id !== EMPTY_FILTER.project_id ||
      filter.tag_id !== EMPTY_FILTER.tag_id ||
      filter.billable !== EMPTY_FILTER.billable,
  );

  constructor(
    private readonly api: ReportsApi,
    private readonly period: ReportPeriodStore,
    toasts: ToastStore,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  /** The period, filter and group-by on screen, or `null` before a period exists. */
  scope(): ReportScope | null {
    const period = get(this.period.period);
    if (period === null) return null;
    return { period, filter: get(this.filterState), group_by: get(this.groupByState) };
  }

  async load(): Promise<void> {
    await this.period.load();
    this.loaded = true;
    await this.fetch();
  }

  async reload(): Promise<void> {
    if (this.loaded) await this.fetch();
  }

  setTab(tab: ReportTab): void {
    this.tabState.set(tab);
  }

  setFilter(patch: Partial<ReportFilterInput>): Promise<void> {
    this.filterState.update((filter) => ({ ...filter, ...patch }));
    return this.refetchFromStart();
  }

  clearFilters(): Promise<void> {
    this.filterState.set({ ...EMPTY_FILTER });
    return this.refetchFromStart();
  }

  setGroupBy(by: GroupBy): Promise<void> {
    this.groupByState.set(by);
    return this.refetchFromStart();
  }

  async shift(direction: ShiftDirection): Promise<void> {
    if (await this.period.shift(direction)) await this.refetchFromStart();
  }

  applyPeriod(period: PeriodInput, preset: PresetChoice): Promise<void> {
    this.period.choose(period, preset);
    return this.refetchFromStart();
  }

  showMore(): Promise<void> {
    this.detailLimit += DETAIL_PAGE_SIZE;
    return this.fetch();
  }

  private refetchFromStart(): Promise<void> {
    this.detailLimit = DETAIL_PAGE_SIZE;
    return this.fetch();
  }

  /** Latest wins: an answer is applied only if no later fetch has started. */
  private async fetch(): Promise<void> {
    const period = get(this.period.period);
    if (period === null) return;
    const request = ++this.requestCount;
    const query = {
      period,
      filter: get(this.filterState),
      group_by: get(this.groupByState),
      detail_limit: this.detailLimit,
    };
    await this.errors.run(async () => {
      try {
        const view = await this.api.getReport(query);
        if (request === this.requestCount) this.viewState.set(view);
      } catch (failure) {
        if (request === this.requestCount) throw failure;
      }
    });
  }
}
