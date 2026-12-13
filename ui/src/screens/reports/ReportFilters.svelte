<script lang="ts">
  import Picker from "../../components/Picker.svelte";
  import {
    BILLABLE_OPTIONS,
    EMPTY_FILTER,
    GROUP_BY_OPTIONS,
    REPORTS_TEXT,
  } from "../../constants/reports";
  import { ReportPickerItems } from "../../services/ReportPickerItems";
  import type { FilterOptions } from "../../types/generated/FilterOptions";
  import type { GroupBy } from "../../types/generated/GroupBy";
  import type { ReportFilterInput } from "../../types/generated/ReportFilterInput";

  let {
    options,
    filter,
    groupBy,
    active,
    onfilter,
    ongroup,
    onclear,
  }: {
    options: FilterOptions;
    filter: ReportFilterInput;
    groupBy: GroupBy;
    active: boolean;
    onfilter: (patch: Partial<ReportFilterInput>) => void;
    ongroup: (by: GroupBy) => void;
    onclear: () => void;
  } = $props();
</script>

<div class="row">
  <Picker
    icon="folder"
    ariaLabel={REPORTS_TEXT.filterProject}
    items={ReportPickerItems.projects(options)}
    value={filter.project_id}
    neutral={null}
    onpick={(project_id) => onfilter({ project_id })}
  />
  <Picker
    icon="tag"
    ariaLabel={REPORTS_TEXT.filterTag}
    items={ReportPickerItems.tags(options)}
    value={filter.tag_id}
    neutral={null}
    onpick={(tag_id) => onfilter({ tag_id })}
  />
  <Picker
    icon="dollar"
    ariaLabel={REPORTS_TEXT.filterBillable}
    items={BILLABLE_OPTIONS}
    value={filter.billable}
    neutral={EMPTY_FILTER.billable}
    onpick={(billable) => onfilter({ billable })}
  />
  <Picker
    icon="layers"
    ariaLabel={REPORTS_TEXT.groupByAria}
    prefix={REPORTS_TEXT.groupByPrefix}
    items={GROUP_BY_OPTIONS}
    value={groupBy}
    onpick={ongroup}
  />
  {#if active}
    <button type="button" class="btn clear" onclick={onclear}>{REPORTS_TEXT.clearFilters}</button>
  {/if}
</div>

<style>
  .row {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    align-items: center;
  }
  .clear {
    color: var(--accent);
    border-color: transparent;
  }
</style>
