//! `A & B` is an interface with the properties of both.

use super::expect_accepted;

#[test]
fn intersections_of_interfaces() {
    expect_accepted(
        "interface A { a: i32 }\ninterface B { b: string }\ninterface C { a: i32 }\n\
         type AB = A & B;\n\
         function f(x: AB, y: B & A & C, z: A & { c: i32 }): i32 { const w: B & A = x; return x.a + y.a + z.c; }",
    );
}
