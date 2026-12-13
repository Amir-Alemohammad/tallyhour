class Messages {
  readonly timerStarted = "Timer started";
  readonly checkTimes = "Check the date and times";
  readonly entryUpdated = "Entry updated";
  readonly entryAdded = "Entry added";
  readonly entryDeleted = "Entry deleted";
  readonly runningDiscarded = "Running entry discarded";
  readonly undo = "Undo";
  readonly somethingWrong = "Something went wrong. Try again.";

  saved(duration: string, project: string): string {
    return `Saved ${duration} on ${project}`;
  }

  added(duration: string): string {
    return `Added ${duration}`;
  }

  projectCreated(name: string): string {
    return `Project “${name}” created`;
  }
}

export const MESSAGES = new Messages();
