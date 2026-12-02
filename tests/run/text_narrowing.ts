// A `string` that a check has shown to be one of some texts, used as a union of texts.

type Status = "todo" | "doing" | "done";

function parseIf(text: string): Status {
  if (text === "todo" || text === "doing") {
    return text;
  }
  if (text === "done") {
    return text;
  }
  throw new Error(`unknown status: ${text}`);
}

function parseSwitch(text: string): Status {
  switch (text) {
    case "todo":
    case "doing":
    case "done":
      return text;
    default:
      throw new Error(`unknown status: ${text}`);
  }
}

function parseAway(text: string): Status {
  if (text !== "todo" && text !== "done") {
    throw new Error("only todo and done");
  }
  return text;
}

export function viaIf(text: string): string {
  return parseIf(text) + "!";
}

export function viaSwitch(text: string): string {
  return parseSwitch(text) + "!";
}

export function viaAway(text: string): string {
  return parseAway(text) + "!";
}

// The narrowed value is still a string.
export function lengthOf(text: string): number {
  if (text === "doing") {
    return text.length * 10;
  }
  return text.length;
}
