// Code built on string methods, for the benchmark.

function sentence(length: i32): string {
  let out: string = "";
  for (let i: i32 = 0; i < length; i++) {
    out += i % 6 === 5 ? " " : "abcde"[i % 5];
  }
  return out;
}

export function searchText(rounds: i32): i32 {
  const text: string = sentence(10000);
  let found: i32 = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    let at: i32 = text.indexOf("cde");
    while (at >= 0) {
      found++;
      at = text.indexOf("cde", at + 1);
    }
  }
  return found;
}

export function splitAndJoin(rounds: i32): i32 {
  const text: string = sentence(10000);
  let total: i32 = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    for (const word of text.split(" ")) {
      total += word.toUpperCase().length;
    }
  }
  return total;
}

export function replaceText(rounds: i32): i32 {
  const text: string = sentence(10000);
  let total: i32 = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    total += text.replaceAll("bc", "-").length;
  }
  return total;
}
