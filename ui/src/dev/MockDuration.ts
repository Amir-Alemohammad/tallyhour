/** A duration as the PDF and the Export preview print it: `34h 00m`, never a clock time. */
export class MockDuration {
  private static readonly CLOCK = /^([+−-]?)(\d+):(\d{2})$/;

  /** `150:45` as `150h 45m`, with its sign kept; any other text is returned as it is. */
  static printed(text: string): string {
    const match = MockDuration.CLOCK.exec(text);
    if (!match) return text;
    const [, sign, hours, minutes] = match;
    return `${sign}${hours}h ${minutes}m`;
  }
}
