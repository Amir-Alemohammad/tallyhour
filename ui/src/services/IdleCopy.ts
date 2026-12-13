/** The idle dialog's sentences that carry data. */
export class IdleCopy {
  static title(away: string): string {
    return `You were away for ${away}`;
  }

  static body(since: string, project: string): string {
    return `Your computer was idle since ${since} while the timer was running on ${project}. What should happen to that time?`;
  }

  static removed(away: string): string {
    return `Removed ${away} of idle time`;
  }
}
