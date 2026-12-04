// Calls each exported function in plain JS (Node strips the TS types) and in the
// Wasm that tsrs built from the same file. Results, the calls of `console` with
// what each was given, and what the arrays passed in hold afterwards must all be
// the same. So must which of those arrays, if any, is the one returned.
//
// The cases file has up to three parts:
//   calls:    both must return identical results
//   stops:    the Wasm must stop with an error (where JS would carry on)
//   throws:   calls where JS throws an error that nothing catches. The Wasm must throw
//             an error with the same `name` and `message` (not stop), and go on working.
//             A class of the program that extends `Error` has no class in JS: the Wasm
//             throws the nearest built-in class that it extends (and keeps its `name`).
//   wasm_only: where tsrs is stricter than JS on purpose (a `JSON.parse` that does not
//             make the declared type): { fn: [[args, expected result], ...] }. Only the
//             Wasm is run, and it must give exactly that result.
//   messages: stops whose exact report is checked. `marker` names the source line
//             ending in `// stop: <marker>`, in `file` if it is not the one
//             that is built (a path from its folder). `restarts` is set for a
//             program with top-level variables, whose report says that they
//             start again.
//   transpile: true when the source has an `enum` (or anything else that Node's type
//             stripping refuses): the JS side is then what `tsc` makes of the file.
//   close:    numbers that may differ in the last digit, because Rust's math
//             library computes them: at most two representable numbers apart
//   libm:     names of functions in `calls` that give the same bits as V8's math
//             only where V8 is built as on x64. On arm64 (Apple silicon) the C++
//             compiler fuses multiplications and additions, so JS itself differs
//             from x64 in the last digit, and these are compared as `close` there.
//   overflows: endless recursions, as [function, arguments]. Each is run many
//             times, and the calls afterwards must still give correct results.
//
// usage: node compare.mjs <source.ts> <pkg directory> <cases.json>

import "../../types/tsrs-runtime.mjs";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { format as printed } from "node:util";

const [sourcePath, pkgDir, casesPath] = process.argv.slice(2);
const name = basename(sourcePath, ".ts");
const load = (path) => import(pathToFileURL(resolve(path)).href);

const cases = JSON.parse(readFileSync(casesPath, "utf8"));
const { calls, close = {}, stops = {}, throws = {}, wasm_only: wasmOnly = {}, messages = [], overflows = [], libm = [] } = cases;
if (process.arch !== "x64") {
  for (const fn of libm) {
    close[fn] = calls[fn];
    delete calls[fn];
  }
}

// JavaScript that `tsc` makes of the file, for what Node cannot strip.
function transpiled(path) {
  const out = mkdtempSync(join(tmpdir(), "tsrs-tsc-"));
  execFileSync(
    "npx",
    ["-p", "typescript", "tsc", "--ignoreConfig", "--target", "es2023", "--module", "es2022", "--rewriteRelativeImportExtensions", "--outDir", out, resolve(path), resolve(dirname(fileURLToPath(import.meta.url)), "../../types/tsrs.d.ts")],
    { stdio: "inherit" },
  );
  writeFileSync(join(out, "package.json"), '{"type":"module"}');
  copyFileSync(join(out, `${name}.js`), join(out, `${name}.mjs`));
  return join(out, `${name}.mjs`);
}

const js = await load(cases.transpile ? transpiled(sourcePath) : sourcePath);
const wasm = await load(join(pkgDir, `${name}.js`));
wasm.initSync({ module: readFileSync(join(pkgDir, `${name}_bg.wasm`)) });

// The Wasm reports why it stopped through `console.error`.
const reports = [];
const printError = console.error;

// The calls of `console`, with their arguments as Node would show them. This
// replaces `console.error` too, so a stop report goes to `reports` from there.
let logged = [];
const printLog = console.log;
const methods = ["log", "info", "warn", "error", "debug", "trace", "dir", "dirxml", "table", "group",
  "groupCollapsed", "groupEnd", "time", "timeLog", "timeEnd", "count", "countReset", "assert", "clear"];
for (const method of methods) {
  console[method] = (...values) => {
    if (method === "error" && String(values[0]).startsWith("tsrs stopped")) {
      reports.push(values[0]);
    } else if (!(method === "assert" && values[0])) {
      // A true `assert` does nothing, and tsrs does not call it at all.
      logged.push(`${method}: ${printed(...values)}`);
    }
    // The real ones return nothing, and a program may return that.
  };
}

// JSON cannot hold NaN, Infinity or -0, so they are written as {"num": "NaN"},
// and `undefined` as {"undefined": true}. {"frozen": [...]} is an array that
// cannot be changed, {"repeat": ["ab", 3]} a string repeated, and {"arg": 0} the
// very value of the first argument.
const value = (written) => {
  if (Array.isArray(written)) return written.map(value);
  if (written?.undefined) return undefined;
  if (written?.frozen) return Object.freeze(value(written.frozen));
  // A string has a `repeat` of its own.
  if (typeof written === "object" && written?.repeat) return written.repeat[0].repeat(written.repeat[1]);
  return written?.num === undefined ? written : Number(written.num);
};
/** The arguments of one call, made afresh, since a call may change them. */
const decode = (args) => {
  const made = [];
  for (const arg of args) made.push(arg?.arg === undefined ? value(arg) : made[arg.arg]);
  return made;
};

/** The same by `Object.is`, and arrays item by item. */
const equal = (a, b) =>
  Array.isArray(a)
    ? Array.isArray(b) && a.length === b.length && a.every((item, i) => equal(item, b[i]))
    : Object.is(a, b);

const failures = [];
for (const exported of Object.keys(js)) {
  const overflowing = overflows.some(([fn]) => fn === exported);
  if (!(exported in calls || exported in close || overflowing)) failures.push(`no test cases for ${exported}`);
}

/** Calls the Wasm expecting a stop. Returns its report. */
function stop(fn, args) {
  reports.length = 0;
  try {
    const result = wasm[fn](...decode(args));
    failures.push(`${fn}(${show(args)}): expected Wasm to stop, but it returned ${result}`);
  } catch (error) {
    if (!(error instanceof WebAssembly.RuntimeError)) {
      failures.push(`${fn}(${show(args)}): unexpected error ${error}`);
    } else if (reports.length !== 1 || !reports[0].startsWith("tsrs stopped at ")) {
      failures.push(`${fn}(${show(args)}): expected one stop report, got ${show(reports)}`);
    }
  }
  return reports[0];
}

let stopCount = 0;
for (const [fn, argumentLists] of Object.entries(stops)) {
  for (const args of argumentLists) {
    stopCount++;
    stop(fn, args);
  }
}

const RESTARTS = " (the top-level variables start again from their first values)";
for (const { fn, args, file = `${name}.ts`, marker, reason, restarts = false } of messages) {
  stopCount++;
  const lines = readFileSync(join(dirname(sourcePath), file), "utf8").split("\n");
  const line = lines.findIndex((text) => text.endsWith(`// stop: ${marker}`)) + 1;
  const expected = `tsrs stopped at ${file}:${line}: ${reason}${restarts ? RESTARTS : ""}`;
  const actual = stop(fn, args);
  if (actual !== expected) failures.push(`${fn}(${show(args)}): expected "${expected}", got "${actual}"`);
}

// Many stops in a row must not wear the module out.
const [firstStop] = Object.entries(stops);
if (firstStop && failures.length === 0) {
  const [fn, [args]] = firstStop;
  for (let i = 0; i < 5000 && failures.length === 0; i++) stop(fn, args);
}

let overflowCount = 0;
for (const [fn, args] of overflows) {
  for (let i = 0; i < 300 && failures.length === 0; i++) {
    overflowCount++;
    reports.length = 0;
    try {
      wasm[fn](...decode(args));
      failures.push(`${fn}(${show(args)}): expected the stack to run out`);
    } catch (error) {
      // Our own stop or the engine's limit. "Memory out of bounds" would be a
      // bug, and so would a trap that reports nothing: that is memory running out.
      const ours = reports[0]?.replace(RESTARTS, "").endsWith("recursion is too deep");
      if (!ours && !/call stack/.test(error.message)) {
        failures.push(`${fn}(${show(args)}) round ${i + 1}: ${error.message} ${reports[0] ?? ""}`);
      }
    }
  }
}

/** What a call throws, or `undefined` if it returns. */
function thrownBy(target, fn, args) {
  try {
    target[fn](...decode(args));
  } catch (error) {
    return error;
  }
}

const builtinErrors = [Error, RangeError, TypeError, SyntaxError, EvalError, URIError];

/** The prototype of the nearest built-in error class that `error` is an instance of. */
function nearestBuiltin(error) {
  let at = Object.getPrototypeOf(error);
  while (at && !builtinErrors.some((builtin) => builtin.prototype === at)) at = Object.getPrototypeOf(at);
  return at;
}

let throwCount = 0;
for (const [fn, argumentLists] of Object.entries(throws)) {
  for (const args of argumentLists) {
    throwCount++;
    reports.length = 0;
    const expected = thrownBy(js, fn, args);
    const actual = thrownBy(wasm, fn, args);
    if (!(expected instanceof Error)) {
      failures.push(`${fn}(${show(args)}): expected JS to throw an Error, got ${show(expected)}`);
    } else if (actual instanceof WebAssembly.RuntimeError) {
      failures.push(`${fn}(${show(args)}): JS threw "${expected.message}", Wasm stopped: ${show(reports)}`);
    } else if (!(actual instanceof Error)) {
      failures.push(`${fn}(${show(args)}): JS threw "${expected.message}", Wasm threw ${show(actual)}`);
    } else if (
      actual.name !== expected.name ||
      actual.message !== expected.message ||
      Object.getPrototypeOf(actual) !== nearestBuiltin(expected)
    ) {
      failures.push(
        `${fn}(${show(args)}): JS threw ${expected.name}: ${expected.message}, Wasm threw ${actual.name}: ${actual.message}`,
      );
    }
  }
}

let wasmOnlyCount = 0;
for (const [fn, cases] of Object.entries(wasmOnly)) {
  for (const [args, expected] of cases) {
    wasmOnlyCount++;
    const actual = wasm[fn](...decode(args));
    if (!equal(actual, expected)) failures.push(`${fn}(${show(args)}): Wasm gave ${show(actual)}, expected ${show(expected)}`);
  }
}

// These run after the stops, which also shows the module keeps working.
let callCount = 0;
for (const [fn, argumentLists] of Object.entries(calls)) {
  for (const args of argumentLists) {
    callCount++;
    logged = [];
    const jsArgs = decode(args);
    const expected = js[fn](...jsArgs);
    const expectedLog = logged;
    logged = [];
    const wasmArgs = decode(args);
    let actual;
    try {
      actual = wasm[fn](...wasmArgs);
      if (expectedLog.join("\n") !== logged.join("\n")) {
        failures.push(`${fn}(${show(args)}): JS printed ${show(expectedLog)}, Wasm printed ${show(logged)}`);
      }
    } catch (error) {
      failures.push(`${fn}(${show(args)}): JS returned ${format(expected)}, Wasm failed: ${error.message}`);
      continue;
    }
    // Object.is tells -0 from 0 and treats NaN as equal to NaN.
    if (!equal(expected, actual)) {
      failures.push(
        `${fn}(${show(args)}): JS returned ${format(expected)}, Wasm returned ${format(actual)}`,
      );
    } else if (!equal(jsArgs, wasmArgs)) {
      failures.push(`${fn}(${show(args)}): JS left the arguments ${show(jsArgs)}, Wasm ${show(wasmArgs)}`);
    } else if (Array.isArray(expected) && jsArgs.indexOf(expected) !== wasmArgs.indexOf(actual)) {
      failures.push(`${fn}(${show(args)}): only one of JS and Wasm returned an array that was passed in`);
    }
  }
}

for (const [fn, argumentLists] of Object.entries(close)) {
  for (const args of argumentLists) {
    callCount++;
    const expected = js[fn](...decode(args));
    const actual = wasm[fn](...decode(args));
    if (!Object.is(expected, actual) && !(stepsApart(expected, actual) <= 2n)) {
      failures.push(`${fn}(${show(args)}): JS returned ${format(expected)}, Wasm returned ${format(actual)}`);
    }
  }
}

/** How many representable numbers lie between two numbers of the same sign. */
function stepsApart(a, b) {
  const bits = (x) => new BigInt64Array(new Float64Array([x]).buffer)[0];
  if (!Number.isFinite(a) || !Number.isFinite(b) || Math.sign(a) !== Math.sign(b)) return undefined;
  const difference = bits(a) - bits(b);
  return difference < 0n ? -difference : difference;
}

function format(value) {
  if (typeof value === "string" || Array.isArray(value)) return show(value);
  return Object.is(value, -0) ? "-0" : String(value);
}

/** Readable and short, even for unusual or very long strings. */
function show(value) {
  const text = JSON.stringify(value);
  return text.length > 80 ? `${text.slice(0, 80)}... (${text.length} characters)` : text;
}

if (failures.length > 0) {
  printError(failures.slice(0, 20).join("\n"));
  process.exit(1);
}
const overflowed = overflowCount ? `, ${overflowCount} overflows recovered` : "";
const thrown = throwCount ? `, ${throwCount} throw as expected` : "";
printLog(`${callCount} calls match${wasmOnlyCount ? `, ${wasmOnlyCount} as expected of the Wasm alone` : ""}, ${stopCount} stop as expected${thrown}${overflowed}`);
