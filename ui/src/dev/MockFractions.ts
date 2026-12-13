import { MOCK_PERCENT_TENTHS, MOCK_TENTHS } from "../constants/mock";
import type { MockFraction } from "../types/mock";

/**
 * Exact ratio arithmetic for the dev mock pay and report figures (BigInt, no floating point).
 * Sanctioned Rust-authoritative duplicate (ruling F12) of the core `Ratio`.
 */
export class MockFractions {
  static of(value: number | bigint): MockFraction {
    return { num: BigInt(value), den: 1n };
  }

  static times(a: MockFraction, b: MockFraction): MockFraction {
    return MockFractions.make(a.num * b.num, a.den * b.den);
  }

  static over(a: MockFraction, b: MockFraction): MockFraction {
    return MockFractions.make(a.num * b.den, a.den * b.num);
  }

  static plus(a: MockFraction, b: MockFraction): MockFraction {
    return MockFractions.make(a.num * b.den + b.num * a.den, a.den * b.den);
  }

  static minus(a: MockFraction, b: MockFraction): MockFraction {
    return MockFractions.make(a.num * b.den - b.num * a.den, a.den * b.den);
  }

  /** `-1`, `0` or `1`; denominators are always positive. */
  static compare(a: MockFraction, b: MockFraction): number {
    const gap = a.num * b.den - b.num * a.den;
    return gap < 0n ? -1 : gap > 0n ? 1 : 0;
  }

  static max(a: MockFraction, b: MockFraction): MockFraction {
    return MockFractions.compare(a, b) >= 0 ? a : b;
  }

  static min(a: MockFraction, b: MockFraction): MockFraction {
    return MockFractions.compare(a, b) <= 0 ? a : b;
  }

  static isZero(a: MockFraction): boolean {
    return a.num === 0n;
  }

  /** The nearest whole number, halves away from zero. */
  static rounded(a: MockFraction): number {
    const magnitude = (MockFractions.abs(a.num) * 2n + a.den) / (a.den * 2n);
    return Number(a.num < 0n ? -magnitude : magnitude);
  }

  /** `part` as a percent of `whole` with one decimal and no `%`; `0.0` when `whole` is 0. */
  static percent(part: MockFraction, whole: MockFraction): string {
    if (MockFractions.isZero(whole)) return "0.0";
    const tenths = MockFractions.rounded(
      MockFractions.times(MockFractions.over(part, whole), MockFractions.of(MOCK_PERCENT_TENTHS)),
    );
    return `${Math.trunc(tenths / MOCK_TENTHS)}.${Math.abs(tenths % MOCK_TENTHS)}`;
  }

  private static make(num: bigint, den: bigint): MockFraction {
    const sign = den < 0n ? -1n : 1n;
    const divisor = MockFractions.gcd(MockFractions.abs(num), MockFractions.abs(den)) || 1n;
    return { num: (num * sign) / divisor, den: (den * sign) / divisor };
  }

  private static abs(value: bigint): bigint {
    return value < 0n ? -value : value;
  }

  private static gcd(a: bigint, b: bigint): bigint {
    return b === 0n ? a : MockFractions.gcd(b, a % b);
  }
}
