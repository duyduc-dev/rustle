export function fib(n: number): number {
  if (n < 2) {
    return n;
  }
  return fib(n - 1) + fib(n - 2);
}

export function sumTo(n: number): number {
  let sum: number = 0;
  for (let i: number = 1; i <= n; i++) {
    sum += i;
  }
  return sum;
}

export function isPrime(n: number): boolean {
  if (n < 2) {
    return false;
  }
  let divisor: number = 2;
  while (divisor * divisor <= n) {
    if (n % divisor === 0) {
      return false;
    }
    divisor++;
  }
  return true;
}
