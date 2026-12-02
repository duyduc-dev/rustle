// Headless Chrome for the DOM tests: a small file server, and the DevTools
// protocol to load pages and run code in them.
//
// Set CHROME to the browser binary if it is not at the macOS default.

import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { extname, join, sep } from "node:path";

const CHROME = process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".mjs": "text/javascript", ".wasm": "application/wasm" };

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

/** Serves the folder `work` and opens a browser on it. */
export async function browser(work) {
  const server = createServer((request, response) => {
    const path = join(work, new URL(request.url, "http://localhost").pathname);
    try {
      if (!path.startsWith(work + sep)) throw new Error("outside");
      const body = readFileSync(path);
      response.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream" });
      response.end(body);
    } catch {
      response.writeHead(404).end();
    }
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  const origin = `http://127.0.0.1:${server.address().port}`;

  const profile = mkdtempSync(join(tmpdir(), "tsrs-chrome-"));
  const chrome = spawn(
    CHROME,
    ["--headless=new", "--disable-gpu", "--no-first-run", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "about:blank"],
    { stdio: "ignore" },
  );
  chrome.on("error", (error) => {
    console.error(`cannot start Chrome (set CHROME to its path): ${error.message}`);
    process.exit(1);
  });

  let port;
  for (let i = 0; i < 100 && !port; i++) {
    await sleep(200);
    try {
      port = readFileSync(join(profile, "DevToolsActivePort"), "utf8").split("\n")[0];
    } catch {}
  }
  const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
  const socket = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
  await new Promise((done) => socket.addEventListener("open", done));

  let id = 0;
  const pending = new Map();
  /** What the browser reported, to explain a page that did not load. */
  const thrown = [];
  socket.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    pending.get(message.id)?.(message);
    if (message.method === "Runtime.exceptionThrown") {
      const details = message.params.exceptionDetails;
      thrown.push(details.exception?.description ?? details.text);
    }
  });
  const send = (method, params = {}) =>
    new Promise((done) => {
      pending.set(++id, done);
      socket.send(JSON.stringify({ id, method, params }));
    });
  await send("Runtime.enable");

  /** Runs a function in the page and returns its result, through JSON. */
  async function inPage(fn, ...args) {
    const expression = `JSON.stringify((${fn})(...${JSON.stringify(args)}) ?? null)`;
    const { result } = await send("Runtime.evaluate", { expression, returnByValue: true });
    if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description);
    return JSON.parse(result.result.value);
  }

  /** Loads a page and waits until `ready()`, run in it, returns true. */
  async function open(path, ready) {
    const url = new URL(path, origin);
    // Marks this load, so that the page before it cannot answer.
    const mark = `${Math.random()}`;
    url.searchParams.set("at", mark);
    // On a busy machine headless Chrome has stayed on the page before, so it is
    // asked again while it has not left. A new page can also be slow to load.
    for (let attempt = 1; ; attempt++) {
      const arrived = await inPage((mark) => location.search.includes(mark), mark).catch(() => false);
      if (!arrived) {
        if (attempt > 1) console.log(`still on the page before: asking for ${path} again`);
        await send("Page.navigate", { url: url.href });
      }
      try {
        return await within(10, `(mark) => location.search.includes(mark) && (${ready})()`, path, mark);
      } catch (error) {
        if (attempt === 6) throw error;
      }
    }
  }

  /** Waits until `condition`, run in the page, returns true. */
  async function until(condition, what, ...args) {
    await within(5, condition, what, ...args);
  }

  /** `until`, for what may take `seconds`, such as a build on a busy machine. */
  async function within(seconds, condition, what, ...args) {
    for (let i = 0; i < seconds * 40; i++) {
      await sleep(25);
      if (await inPage(condition, ...args).catch(() => false)) return;
    }
    throw new Error(`gave up waiting for ${what}\n${thrown.slice(-3).join("\n")}`);
  }

  function close() {
    chrome.kill();
    server.close();
  }

  return { inPage, open, until, within, close, send };
}

/**
 * A page that loads one program, as plain JS from `<name>.mjs` or as Wasm from
 * `build/<name>/`, and leaves it in `window.test`.
 */
export function testPage(name, body) {
  return `<!doctype html><meta charset="utf-8">
${body}
<script type="module">
  const reports = [], errors = [], logged = [];
  console.error = (message) => reports.push(String(message));
  // What was printed, as text taken at the time.
  const describe = (value) =>
    value instanceof Element ? value.outerHTML
    : value?.constructor?.name === "KeyboardEvent" ? "KeyboardEvent " + value.key
    : JSON.stringify(value);
  console.log = (...values) => logged.push(values.map(describe).join(" "));
  addEventListener("error", (event) => errors.push(String(event.message)));
  await import("./tsrs-runtime.mjs");
  const wasm = new URL(location).searchParams.get("impl") === "wasm";
  const program = await import(wasm ? "./build/${name}/pkg/${name}.js" : "./${name}.mjs");
  const exports = wasm ? await program.default() : null;
  window.test = { program, reports, errors, logged, exports };
</script>`;
}
