// Opens a generated page in headless Chrome (DevTools protocol), submits each
// form with the given inputs, and prints what the page shows.
//
// usage: node page_check.mjs <empty dir for the Chrome profile> <url> '<inputs as JSON>'
// example inputs: '{"totalArea": ["100", "3"], "report": ["4"]}'
// Set CHROME to the browser binary if it is not at the macOS default.
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";

const [chromeProfile, url, inputs = "{}"] = process.argv.slice(2);
const chrome = spawn(
  process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  ["--headless=new", "--disable-gpu", "--no-first-run", "--remote-debugging-port=0",
   `--user-data-dir=${chromeProfile}`, "about:blank"],
  { stdio: "ignore" },
);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
try {
  let port;
  for (let i = 0; i < 100 && !port; i++) {
    await sleep(200);
    try { port = readFileSync(`${chromeProfile}/DevToolsActivePort`, "utf8").split("\n")[0]; } catch {}
  }
  const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
  const socket = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
  await new Promise((r) => socket.addEventListener("open", r));
  let id = 0;
  const pending = new Map();
  const problems = [];
  socket.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    if (message.id) pending.get(message.id)(message.result);
    else if (message.method === "Runtime.exceptionThrown") problems.push(message.params.exceptionDetails.text);
    else if (message.method === "Runtime.consoleAPICalled") problems.push(message.params.args.map((a) => a.value ?? a.description).join(" "));
  });
  const send = (method, params = {}) => new Promise((r) => { pending.set(++id, r); socket.send(JSON.stringify({ id, method, params })); });
  await send("Runtime.enable");
  await send("Page.enable");
  await send("Page.navigate", { url });
  await sleep(2000);
  const expression = `(() => {
    const lines = [document.querySelector("h1").textContent, document.getElementById("status").textContent];
    const cases = ${inputs};
    for (const form of document.querySelectorAll("form")) {
      const name = form.querySelector("button").textContent.replace("()", "");
      form.querySelectorAll("input").forEach((input, i) => input.value = cases[name]?.[i] ?? "1");
      form.querySelector("button").click();
      lines.push(name + " " + form.querySelector("output").textContent);
    }
    return lines.join("\\n");
  })()`;
  const { result } = await send("Runtime.evaluate", { expression, returnByValue: true });
  console.log(result.value ?? result.description);
  console.log("console messages / exceptions:", problems.length ? problems : "none");
  socket.close();
} finally {
  chrome.kill();
}
