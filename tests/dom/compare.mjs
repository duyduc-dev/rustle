// Plain JS against Wasm: after every step both pages must look the same.

import { equal } from "./checks.mjs";
import { scripts } from "./scripts.mjs";

export async function compareWithJs(open, steps) {
  const { call, click, tap, type, press, chord, mouse, look, seen, printed, settle } = steps;

  async function trace(name, impl) {
    await open(name, impl);
    const steps = [];
    for (const [kind, target, ...args] of scripts[name]) {
      const outcome = await { call, click, tap, type, press, chord, mouse, settle }[kind](target, ...args);
      steps.push({ step: `${kind} ${target}`, outcome, page: await look(), printed: await printed() });
    }
    return { steps, ...(await seen()) };
  }

  for (const name of Object.keys(scripts)) {
    const js = await trace(name, "js");
    const wasm = await trace(name, "wasm");
    equal(`${name}: JS reports nothing`, [js.reports, js.errors], [[], []]);
    if (name === "page") {
      equal("the page prints something", js.steps.some((s) => s.printed.length > 0), true);
      // The comparison only means something if listeners did run in the middle
      // of these calls.
      for (const [fn, id, text] of [["drop", "r", "one"], ["wipe", "w", "two"], ["move", "m", "three"]]) {
        const step = js.steps.find((s) => s.step === `call ${fn}`);
        const during = `[${id} changed to ${text}]`;
        equal(`a listener runs inside ${fn}`, step.outcome.result?.includes(during), true);
      }
    }
    equal(`${name}: Wasm reports nothing`, [wasm.reports, wasm.errors], [[], []]);
    for (let i = 0; i < js.steps.length; i++) {
      equal(`${name}, step ${i + 1} (${js.steps[i].step})`, wasm.steps[i], js.steps[i]);
      // A missing element would make the comparison say nothing.
      if (!js.steps[i].step.startsWith("call")) equal(`${name}: step ${i + 1} found its element`, js.steps[i].outcome, true);
    }
  }
}
