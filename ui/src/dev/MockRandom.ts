/** The mockup's seeded linear congruential generator, so the seed data is repeatable. */
export class MockRandom {
  private static readonly MULTIPLIER = 1103515245;
  private static readonly INCREMENT = 12345;
  private static readonly MODULUS = 2147483648;

  constructor(private state: number) {}

  /** A number in `[0, 1)`. */
  next(): number {
    this.state = (this.state * MockRandom.MULTIPLIER + MockRandom.INCREMENT) % MockRandom.MODULUS;
    return this.state / MockRandom.MODULUS;
  }

  /** A whole number in `[0, count)`. */
  below(count: number): number {
    return Math.floor(this.next() * count);
  }
}
