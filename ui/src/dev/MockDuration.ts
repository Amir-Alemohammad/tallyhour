import { MOCK_CLOCK_DURATION } from "../constants/mock";

/** A duration as the PDF and the Export preview print it: `34h 00m`, never a clock time. */
export class MockDuration {
  /** `150:45` as `150h 45m`, with its sign kept; any other text is returned as it is. */
  static printed(text: string): string {
    const match = MOCK_CLOCK_DURATION.exec(text);
    if (!match) return text;
    const [, sign, hours, minutes] = match;
    return `${sign}${hours}h ${minutes}m`;
  }
}
