export interface CalendarCell {
  day: number | null;
  iso: string | null;
  date: Date | null;
  weekend: boolean;
}

export interface YearMonthParts {
  year: number;
  month0: number;
}
