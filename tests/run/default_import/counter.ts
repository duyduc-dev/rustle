class Counter {
  n: number = 0;

  add(by: number): number {
    this.n += by;
    return this.n;
  }
}

export default Counter;
