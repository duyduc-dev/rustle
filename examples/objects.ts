// Object work, used by bench/bench.mjs.

interface Particle {
  x: number;
  y: number;
  dx: number;
  dy: number;
}

// Reading and writing fields of existing objects.
export function moveParticles(steps: i32): number {
  const particles: Particle[] = [];
  for (let i: i32 = 0; i < 10000; i++) {
    particles.push({ x: i, y: i * 2, dx: 1, dy: -1 });
  }
  for (let step: i32 = 0; step < steps; step++) {
    for (const p of particles) {
      p.x += p.dx;
      p.y += p.dy;
      if (p.x > 10000) {
        p.dx = -p.dx;
      }
      if (p.y < 0) {
        p.dy = -p.dy;
      }
    }
  }
  let total: number = 0;
  for (const p of particles) {
    total += p.x + p.y;
  }
  return total;
}

class Vector {
  x: number;
  y: number;

  constructor(x: number, y: number) {
    this.x = x;
    this.y = y;
  }

  add(other: Vector): Vector {
    return new Vector(this.x + other.x, this.y + other.y);
  }
}

// Creating many short-lived objects.
export function addVectors(count: i32): number {
  let sum: Vector = new Vector(0, 0);
  const step: Vector = new Vector(1, 0.5);
  for (let i: i32 = 0; i < count; i++) {
    sum = sum.add(step);
  }
  return sum.x + sum.y;
}

class Tree {
  value: i32;
  children: Tree[] = [];

  constructor(depth: i32) {
    this.value = depth;
    if (depth > 0) {
      this.children.push(new Tree(depth - 1));
      this.children.push(new Tree(depth - 1));
    }
  }

  sum(): i32 {
    let total: i32 = this.value;
    for (const child of this.children) {
      total += child.sum();
    }
    return total;
  }
}

// Building and walking a tree of objects.
export function buildTrees(rounds: i32): number {
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    total += new Tree(16).sum();
  }
  return total;
}
