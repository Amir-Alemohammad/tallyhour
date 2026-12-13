export const MINUTES_PER_HOUR = 60;
export const MS_PER_SECOND = 1000;
export const SECONDS_PER_MINUTE = 60;
export const MS_PER_MINUTE = 60_000;
export const MS_PER_DAY = 86_400_000;
export const MINUTES_PER_DAY = 1440;
export const HOURS_PER_DAY = 24;
export const TIME_PATTERN = /^(\d{1,2})(?:[:.]?(\d{2}))?$/;
export const STRICT_TIME_PATTERN = /^(\d{2}):(\d{2})$/;
export const WEEKDAY_HEADERS = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] as const;
export const WEEKDAY_SHORT = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"] as const;
export const MONTH_SHORT = [
  "Jan",
  "Feb",
  "Mar",
  "Apr",
  "May",
  "Jun",
  "Jul",
  "Aug",
  "Sep",
  "Oct",
  "Nov",
  "Dec",
] as const;
export const MONTH_LONG = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
] as const;
export const MONTHS_PER_YEAR = 12;
export const DAYS_PER_WEEK = 7;
export const SUNDAY = 0;
export const SATURDAY = 6;
