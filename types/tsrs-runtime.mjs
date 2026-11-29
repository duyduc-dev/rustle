// Defines tsrs built-ins for plain Node, so a source file can run without being
// compiled. The tests and the benchmark use this to compare results.
//
// usage: node --import ./types/tsrs-runtime.mjs file.ts

globalThis.toI32 = (value) => {
  const whole = Math.trunc(value);
  if (!(whole >= -2147483648 && whole <= 2147483647)) {
    throw new RangeError(`toI32: ${value} does not fit in an i32`);
  }
  // Adding 0 turns -0 into 0.
  return whole + 0;
};
