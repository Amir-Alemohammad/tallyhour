class Messages {
  readonly timerStarted = "Timer started";
  readonly checkTimes = "Check the date and times";
  readonly entryUpdated = "Entry updated";
  readonly entryAdded = "Entry added";
  readonly entryDeleted = "Entry deleted";
  readonly runningDiscarded = "Running entry discarded";
  readonly undo = "Undo";
  readonly somethingWrong = "Something went wrong. Try again.";
  /** Projects screen: the dialog's create. */
  readonly projectAdded = "Project created";
  /** Projects screen: the dialog's edit. */
  readonly projectSaved = "Project saved";
  readonly projectArchived = "Project archived";
  readonly projectRestored = "Project restored";
  readonly projectDeleted = "Project deleted";
  readonly tagAdded = "Tag added";
  readonly tagDeleted = "Tag deleted";
  /** Reports: Export before the export feature ships. */
  /** Removed in Task 14 together with its only use in App.svelte (ruling P16). */
  readonly exportSoon = "Export comes in the next version.";

  saved(duration: string, project: string): string {
    return `Saved ${duration} on ${project}`;
  }

  added(duration: string): string {
    return `Added ${duration}`;
  }

  /** Tracker picker's quick create; the Projects dialog uses `projectAdded`. */
  projectCreated(name: string): string {
    return `Project “${name}” created`;
  }

  exportSaved(fileName: string): string {
    return `Saved ${fileName}`;
  }

  tagExists(name: string): string {
    return `Tag “${name}” already exists`;
  }
}

export const MESSAGES = new Messages();
