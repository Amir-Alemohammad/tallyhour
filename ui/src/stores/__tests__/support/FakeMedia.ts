type Listener = (event: MediaQueryListEvent) => void;

export class FakeMedia {
  private readonly listeners = new Set<Listener>();

  constructor(public matches: boolean) {}

  addEventListener(_type: string, listener: unknown): void {
    this.listeners.add(listener as Listener);
  }

  removeEventListener(_type: string, listener: unknown): void {
    this.listeners.delete(listener as Listener);
  }

  fire(matches: boolean): void {
    this.matches = matches;
    this.listeners.forEach((listener) => listener({ matches } as MediaQueryListEvent));
  }
}
