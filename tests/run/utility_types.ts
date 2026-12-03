// `Partial`, `Required`, `Readonly`, `Pick` and `Omit` of an interface.

interface User {
  id: i32;
  name: string;
  email: string;
  admin: boolean;
}

interface Options {
  size?: number;
  label?: string;
}

function describe(user: User): string {
  return user.id + ":" + user.name + ":" + user.email + ":" + user.admin;
}

function apply(user: User, changes: Partial<User>): User {
  return {
    id: changes.id ?? user.id,
    name: changes.name ?? user.name,
    email: changes.email ?? user.email,
    admin: changes.admin ?? user.admin,
  };
}

export function patch(name: string, admin: boolean): string {
  const user: User = { id: 7, name: "old", email: "a@b", admin: false };
  return describe(apply(user, { name, admin }));
}

export function untouched(): string {
  const user: User = { id: 1, name: "n", email: "e", admin: true };
  const none: Partial<User> = {};
  return describe(apply(user, none));
}

export function summary(id: i32): string {
  const p: Pick<User, "id" | "name"> = { id, name: "pick" };
  return p.id + p.name;
}

export function without(): string {
  const o: Omit<User, "email" | "admin"> = { id: 2, name: "omit" };
  return o.id + o.name;
}

export function omitOne(): string {
  const o: Omit<User, "email"> = { id: 3, name: "x", admin: true };
  return o.id + o.name + o.admin;
}

export function frozen(): number {
  const r: Readonly<User> = { id: 9, name: "r", email: "e", admin: false };
  return r.id;
}

export function filled(): string {
  const full: Required<Options> = { size: 2, label: "big" };
  return full.label + full.size;
}

function sized(options: Options): number {
  return options.size ?? 1;
}

export function sizes(): number {
  return sized({ size: 3 }) * 10 + sized({});
}

export function nested(): string {
  const p: Partial<Pick<User, "name" | "email">> = { email: "only" };
  return (p.name ?? "-") + (p.email ?? "-");
}

export function inline(): number {
  const p: Partial<{ a: number; b: number }> = { b: 4 };
  return (p.a ?? 10) + (p.b ?? 20);
}
