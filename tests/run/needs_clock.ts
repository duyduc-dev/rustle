// A program that only reads the clock still needs the runtime under `Date`.

export function clock(): boolean {
  const t = Date.now();
  return Date.now() - t < 60000;
}
