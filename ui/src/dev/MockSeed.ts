import {
  MOCK_DAY,
  MOCK_MEETINGS_INDEX,
  MOCK_PROJECT_ODDS,
  MOCK_RANDOM_SEED,
  MOCK_RUNNING,
  MOCK_SEED_DAYS,
  MOCK_SEED_PROJECTS,
  MOCK_SEED_TAGS,
} from "../constants/mock";
import { MINUTES_PER_HOUR, MS_PER_MINUTE, SATURDAY, SUNDAY } from "../constants/time";
import { DateText } from "../services/DateText";
import type { TagView } from "../types/generated/TagView";
import type { MockEntry, MockProject } from "../types/mock";
import { MockRandom } from "./MockRandom";

/** The mockup's `seed()`: projects, tags, weekday entries for the last days and a running entry. */
export class MockSeed {
  private readonly random = new MockRandom(MOCK_RANDOM_SEED);
  private readonly entries: MockEntry[] = [];

  constructor(private readonly nowMs: number) {}

  projects(): MockProject[] {
    return MOCK_SEED_PROJECTS.map((p, index) => ({
      id: index + 1,
      name: p.name,
      color: p.color,
      billable_default: p.billable,
      archived: false,
      estimate_minutes: p.estimateHours === undefined ? null : p.estimateHours * MINUTES_PER_HOUR,
    }));
  }

  tags(): TagView[] {
    return MOCK_SEED_TAGS.map((name, index) => ({ id: index + 1, name }));
  }

  /** Finished entries, oldest first, then the running one. */
  timeEntries(): MockEntry[] {
    const today = DateText.addDays(new Date(this.nowMs), 0); // local midnight
    for (let back = MOCK_SEED_DAYS; back >= 1; back--) {
      const day = DateText.addDays(today, -back);
      if (day.getDay() !== SUNDAY && day.getDay() !== SATURDAY) this.seedDay(day);
    }
    this.entries.push(this.running());
    return this.entries;
  }

  private seedDay(day: Date): void {
    const firstMinute =
      MOCK_DAY.firstStartMinute +
      this.random.below(MOCK_DAY.startSteps) * MOCK_DAY.startStepMinutes;
    let start = day.getTime() + firstMinute * MS_PER_MINUTE;
    const count = MOCK_DAY.baseEntries + (this.random.next() < MOCK_DAY.extraEntryOdds ? 1 : 0);
    for (let i = 0; i < count; i++) {
      const meetingFirst = i === 0 && this.random.next() < MOCK_DAY.meetingFirstOdds;
      const index = meetingFirst ? MOCK_MEETINGS_INDEX : this.pickIndex();
      const minutes = this.minutesFor(index);
      this.entries.push(this.entry(index, start, start + minutes * MS_PER_MINUTE));
      start += (minutes + this.gapAfter(i)) * MS_PER_MINUTE;
    }
  }

  private gapAfter(i: number): number {
    if (i === MOCK_DAY.lunchAfterIndex) return MOCK_DAY.lunchMinutes;
    return MOCK_DAY.gapBaseMinutes + this.random.below(MOCK_DAY.gapSteps) * MOCK_DAY.gapStepMinutes;
  }

  private pickIndex(): number {
    const roll = this.random.next();
    return MOCK_PROJECT_ODDS.findIndex((odds) => roll < odds);
  }

  private minutesFor(index: number): number {
    return index === MOCK_MEETINGS_INDEX
      ? MOCK_DAY.meetingBaseMinutes +
          this.random.below(MOCK_DAY.meetingSteps) * MOCK_DAY.meetingStepMinutes
      : MOCK_DAY.workBaseMinutes + this.random.below(MOCK_DAY.workSteps) * MOCK_DAY.workStepMinutes;
  }

  private entry(index: number, start: number, end: number): MockEntry {
    const project = MOCK_SEED_PROJECTS[index];
    const list = project.descriptions;
    return {
      id: this.entries.length + 1,
      description: list[this.random.below(list.length)],
      project_id: index + 1,
      tag_ids: [this.tagId(project.tag)],
      billable: project.billable,
      start_utc_ms: start,
      end_utc_ms: end,
    };
  }

  private running(): MockEntry {
    const project = MOCK_SEED_PROJECTS[MOCK_RUNNING.projectIndex];
    return {
      id: this.entries.length + 1,
      description: MOCK_RUNNING.description,
      project_id: MOCK_RUNNING.projectIndex + 1,
      tag_ids: [this.tagId(MOCK_RUNNING.tag)],
      billable: project.billable,
      start_utc_ms: this.nowMs - MOCK_RUNNING.minutesAgo * MS_PER_MINUTE,
      end_utc_ms: null,
    };
  }

  private tagId(name: string): number {
    return MOCK_SEED_TAGS.indexOf(name) + 1;
  }
}
