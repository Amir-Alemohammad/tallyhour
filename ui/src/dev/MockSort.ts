/** Name ordering shared by the mock lists, ignoring case like the Rust repos. */
export class MockSort {
  static byName<T extends { name: string }>(rows: T[]): T[] {
    return [...rows].sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
  }
}
