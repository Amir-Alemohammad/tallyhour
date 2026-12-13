import { MOCK_AMOUNT_SCALE, MOCK_CURRENCY_FORMATS } from "../constants/mock";
import type { MockFraction, MockMoneyParts } from "../types/mock";
import type { MockDb } from "./MockDb";
import { MockText } from "./MockText";

/**
 * Money text in the current currency: sanctioned Rust-authoritative duplicate (ruling F12) of
 * `MoneyFormat`, only for the mock. Amounts are exact ratios in ten-thousandths of a unit, rounded
 * half away from zero to the currency's decimals.
 */
export class MockMoney {
  constructor(private readonly db: MockDb) {}

  /** Written like `MoneyFormat`: grouped thousands, the currency's symbol and decimals. */
  text(value: MockFraction): string {
    const { prefix, amount, suffix } = this.parts(value);
    return `${prefix}${amount}${suffix}`;
  }

  /** The amount and the text around it, for tiles that style the symbol. */
  parts(value: MockFraction): MockMoneyParts {
    const format = MOCK_CURRENCY_FORMATS[this.db.settings.currency];
    const scale = 10n ** BigInt(MOCK_AMOUNT_SCALE);
    const minor = 10n ** BigInt(format.decimals);
    const denominator = value.den * scale;
    const rounded = (value.num * minor * 2n + denominator) / (denominator * 2n);
    const whole = MockText.grouped((rounded / minor).toString());
    const fraction = format.decimals
      ? `.${(rounded % minor).toString().padStart(format.decimals, "0")}`
      : "";
    return { prefix: format.prefix, amount: `${whole}${fraction}`, suffix: format.suffix };
  }
}
