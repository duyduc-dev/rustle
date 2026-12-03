// `x?: T | null`: missing, `undefined`, `null` or a value.

interface User {
  name: string;
  nickname?: string | null;
}

function show(user: User): string {
  const nick = user.nickname;
  if (nick === undefined) return `${user.name}: none`;
  if (nick === null) return `${user.name}: cleared`;
  return `${user.name}: ${nick}`;
}

export function users(which: i32): string {
  if (which === 0) {
    const u: User = { name: "a" };
    return show(u);
  }
  if (which === 1) {
    const u: User = { name: "b", nickname: null };
    return show(u);
  }
  if (which === 2) {
    const u: User = { name: "c", nickname: "cc" };
    return show(u);
  }
  const u: User = { name: "d", nickname: "x" };
  u.nickname = null;
  const first = show(u);
  u.nickname = undefined;
  return `${first} ${show(u)}`;
}

export function printed(which: i32): void {
  const u: User = which === 0 ? { name: "a" } : which === 1 ? { name: "b", nickname: null } : { name: "c", nickname: "z" };
  console.log(u);
}

export function param(a?: string | null): string {
  return a === null ? "null" : a === undefined ? "undefined" : a;
}

class Profile {
  bio?: string | null;
  describe(): string {
    return this.bio ?? "empty";
  }
}

export function profile(which: i32): string {
  const p = new Profile();
  if (which === 1) p.bio = null;
  if (which === 2) p.bio = "hi";
  return p.describe();
}
