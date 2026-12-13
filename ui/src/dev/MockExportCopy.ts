/**
 * The dev mock's export copy with a value in it: sanctioned Rust-authoritative duplicate
 * (ruling F12) of the export crate's copy, only for `MockExport`.
 */
export class MockExportCopy {
  static groupsTitle(noun: string): string {
    return `Hours by ${noun}`;
  }

  static more(count: number): string {
    return `… and ${count} more entries`;
  }

  static managerLine(name: string): string {
    return `To: ${name}`;
  }

  static footer(rate: string): string {
    return `Made with Tallyhour · rate ${rate}/h · exact times`;
  }

  static sheetOutline(name: string, columns: readonly string[]): string {
    return `Sheet ${name}: ${columns.join(" | ")}`;
  }
}
