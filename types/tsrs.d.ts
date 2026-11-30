// Declarations for editors. TypeScript sees `i32` as just another `number`, so
// only tsrs reports mistakes that mix the two.

/** A 32-bit signed integer. Overflow stops the program. */
type i32 = number;

/**
 * Converts to `i32` by dropping the fraction. Stops the program if the value is
 * `NaN` or does not fit.
 */
declare function toI32(value: number): i32;

// TypeScript says `pop()` and `shift()` may return `undefined`. tsrs stops the
// program on an empty array instead, so a value used from them is always there.
interface Array<T> {
  pop(): T;
  shift(): T;
}
