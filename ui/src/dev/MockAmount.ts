import { MOCK_AMOUNT_SCALE } from "../constants/mock";
import type { MockAmountValue } from "../types/mock";

/** Reads typed money text digit by digit, so no amount ever passes through a float. */
export class MockAmount {
  private static readonly PATTERN = /^([+-]?)(\d*)(?:\.(\d*))?$/;

  /** `null` when the text is not a number like `2600`, `18.50` or `-3`. */
  static parse(text: string): MockAmountValue | null {
    const match = MockAmount.PATTERN.exec(text.trim());
    if (!match || (match[2] === "" && !match[3])) return null;
    const fraction = (match[3] ?? "").replace(/0+$/, "");
    return {
      negative: match[1] === "-",
      integer: match[2].replace(/^0+(?=\d)/, "") || "0",
      fraction,
    };
  }

  /** The stored text: no `+`, no trailing zeros. */
  static text(value: MockAmountValue): string {
    const sign = value.negative && MockAmount.units(value) !== 0n ? "-" : "";
    return `${sign}${value.integer}${value.fraction ? `.${value.fraction}` : ""}`;
  }

  /** Magnitude in ten-thousandths (`MOCK_AMOUNT_SCALE` decimals); extra decimals are cut. */
  static units(value: MockAmountValue): bigint {
    const fraction = value.fraction.padEnd(MOCK_AMOUNT_SCALE, "0").slice(0, MOCK_AMOUNT_SCALE);
    return BigInt(value.integer + fraction);
  }
}
