// Runs `tsrs serve` for real: edits the source files and watches the page in
// headless Chrome.
//
// usage: node serve.mjs <tsrs binary> <empty work dir>
// Set CHROME to the browser binary if it is not at the macOS default.

import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { request } from "node:http";
import { join, resolve } from "node:path";
import { browser } from "./chrome.mjs";

const tsrs = resolve(process.argv[2]);
const work = resolve(process.argv[3]);
mkdirSync(work, { recursive: true });
// What an earlier run built would make the first build look done.
for (const name of ["counter", "broken", "many"]) rmSync(join(work, "build", name), { recursive: true, force: true });
rmSync(join(work, "parts"), { recursive: true, force: true });
mkdirSync(join(work, "parts"), { recursive: true });
const original = readFileSync(resolve(import.meta.dirname, "../../examples/counter.ts"), "utf8");
const source = join(work, "counter.ts");
writeFileSync(source, original);

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
const running = [];

/** Starts the server and collects what it prints. */
function serve(file, ...args) {
  const child = spawn(tsrs, ["serve", file, ...args], { cwd: work });
  const server = { child, output: "", exited: new Promise((done) => child.on("exit", done)) };
  child.stdout.on("data", (data) => (server.output += data));
  child.stderr.on("data", (data) => (server.output += data));
  running.push(child);
  /** Waits until `pattern` has been printed `times` times. */
  server.printed = async (pattern, times = 1) => {
    for (let i = 0; i < 1200; i++) {
      if ((server.output.match(new RegExp(pattern, "g")) ?? []).length >= times) return;
      if (child.exitCode !== null) break;
      await sleep(50);
    }
    throw new Error(`the server never printed ${pattern} ${times} times:\n${server.output}`);
  };
  server.builds = () => (server.output.match(/^built in /gm) ?? []).length;
  return server;
}

function status(port, path, host = `127.0.0.1:${port}`) {
  return new Promise((done, failed) => {
    request({ host: "127.0.0.1", port, path, headers: { host } }, (response) => {
      response.resume();
      done([response.statusCode, response.headers["content-type"]]);
    })
      .on("error", failed)
      .end();
  });
}

const failures = [];
let checks = 0;
function equal(what, actual, expected) {
  checks++;
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    failures.push(`${what}\n  expected ${JSON.stringify(expected)}\n  actual   ${JSON.stringify(actual)}`);
  }
}

let chrome;
try {
  chrome = await browser(work);
  const { inPage } = chrome;
  const buttons = () => inPage(() => [...document.querySelectorAll("#app button")].map((b) => b.textContent).join(" "));
  // What waits for a build gets a minute, as `server.printed` gives one: other
  // tests may keep the machine busy.
  const built = (condition, what, ...args) => chrome.within(60, condition, what, ...args);
  const shows = (text) =>
    built(
      (text) => [...document.querySelectorAll("#app button")].some((b) => b.textContent === text),
      `a "${text}" button`,
      text,
    );
  const mark = () => inPage(() => (window.sameLoad = true));
  const marked = () => inPage(() => window.sameLoad === true);

  const server = serve("counter.ts", "--port", "0");
  await server.printed("^serving ");
  const port = Number(server.output.match(/serving http:\/\/127\.0\.0\.1:(\d+)/)[1]);
  const url = `http://127.0.0.1:${port}/`;
  await server.printed("built in ");

  await chrome.open(url, "() => !!document.querySelector('#app button')");
  equal("the first page", await buttons(), "- + reset - + reset");
  await mark();
  await sleep(1500);
  equal("an unchanged page stays", await marked(), true);

  // A change is built and shown.
  const renamed = original.replace('"reset"', '"zero"');
  const saved = Date.now();
  writeFileSync(source, renamed);
  await shows("zero");
  const seconds = (Date.now() - saved) / 1000;
  equal("the changed page", await buttons(), "- + zero - + zero");
  equal("it was loaded again", await marked(), false);

  // Saving the same text again builds nothing.
  const before = server.builds();
  writeFileSync(source, renamed);
  await sleep(1500);
  equal("no build without a change", server.builds(), before);

  // A mistake is reported, and the page stays as it was.
  await mark();
  writeFileSync(source, renamed.replace("const label: HTMLElement", "const label: i32"));
  await server.printed("counter\\.ts:\\d+:\\d+: error:");
  await sleep(1500);
  equal("the page stays after a mistake", [await marked(), await buttons()], [true, "- + zero - + zero"]);
  equal("nothing was built", server.builds(), before);

  // Saved the way many editors do it: a new file takes the old one's place.
  writeFileSync(`${source}.new`, original.replace('"reset"', '"clear"'));
  renameSync(`${source}.new`, source);
  await shows("clear");
  equal("after the repair", await buttons(), "- + clear - + clear");

  // A file that is gone for a while does not end the watching.
  rmSync(source);
  await sleep(1000);
  writeFileSync(source, original);
  await shows("reset");

  // What the server refuses.
  equal("the page", await status(port, "/"), [200, "text/html; charset=utf-8"]);
  equal("the Wasm", await status(port, "/pkg/counter_bg.wasm"), [200, "application/wasm"]);
  equal("outside the folder", (await status(port, "/../counter/src/counter.rs"))[0], 404);
  equal("a hidden name", (await status(port, "/.cargo-target"))[0], 404);
  equal("another host name", (await status(port, "/", "example.com"))[0], 403);
  equal("localhost", (await status(port, "/", `localhost:${port}`))[0], 200);

  const second = serve("counter.ts", "--port", String(port));
  equal("a port in use", await second.exited, 1);
  equal("says so", second.output.includes(`cannot use port ${port}`), true);

  // A server started again makes open pages load again.
  await mark();
  server.child.kill();
  await server.exited;
  const again = serve("counter.ts", "--port", String(port));
  await again.printed("built in ");
  await chrome.until("() => window.sameLoad !== true && !!document.querySelector('#app button')", "a new load");

  // Started on a file with a mistake, the page waits for the first build.
  writeFileSync(join(work, "broken.ts"), "export function main(): void { const x: i32 = true; }\n");
  const broken = serve("broken.ts", "--port", "0");
  await broken.printed("watching ");
  const other = broken.output.match(/serving (http:\/\/127\.0\.0\.1:\d+)/)[1];
  await chrome.open(`${other}/`, "() => document.body.textContent.includes('Nothing is built yet')");
  writeFileSync(
    join(work, "broken.ts"),
    'export function main(): void {\n  document.createElement("p");\n}\n',
  );
  await built("() => document.getElementById('status')?.textContent === 'Ready.'", "the first build");

  // A program of more than one file is built again when any of them changes,
  // and also when a file it was missing appears.
  const title = join(work, "parts", "title.ts");
  writeFileSync(
    join(work, "many.ts"),
    `import { title } from "./parts/title.ts";
export function main(): void {
  const heading: HTMLElement = document.createElement("h2");
  heading.textContent = title();
  document.getElementById("app")?.appendChild(heading);
}
`,
  );
  const named = (text) => `export function title(): string {\n  return "${text}";\n}\n`;
  const many = serve("many.ts", "--port", "0");
  await many.printed("cannot read `parts/title\\.ts`");
  await many.printed("watching ");
  writeFileSync(title, named("first"));
  await many.printed("built in ");
  const heading = (text) =>
    built((text) => document.querySelector("h2")?.textContent === text, `the "${text}" heading`, text);
  await chrome.open(`${many.output.match(/serving (http:\/\/127\.0\.0\.1:\d+)/)[1]}/`, "() => !!document.querySelector('h2')");
  await heading("first");
  writeFileSync(title, named("second"));
  await heading("second");
  equal("a change in an imported file", await inPage(() => document.querySelector("h2").textContent), "second");
  writeFileSync(title, named("third").replace('"third"', "3"));
  await many.printed("parts/title\\.ts:2:\\d+: error:");
  writeFileSync(title, named("third"));
  await heading("third");

  if (failures.length === 0) {
    console.log(`${checks} serve checks passed; a change reached the page in ${seconds.toFixed(1)} s`);
  }
} finally {
  for (const child of running) child.kill();
  chrome?.close();
}

if (failures.length > 0) {
  console.log(failures.join("\n"));
  process.exit(1);
}
process.exit(0);
