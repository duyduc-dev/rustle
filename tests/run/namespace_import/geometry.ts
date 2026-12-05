export interface Point {
  x: number;
  y: number;
}

export class Box {
  w: number;
  h: number;

  constructor(w: number, h: number) {
    this.w = w;
    this.h = h;
  }

  area(): number {
    return this.w * this.h;
  }
}

export const unit: number = 1;

export function dist(a: Point, b: Point): number {
  return Math.abs(a.x - b.x) + Math.abs(a.y - b.y);
}
