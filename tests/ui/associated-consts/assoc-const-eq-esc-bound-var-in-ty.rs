// Detect and reject escaping late-bound generic params in
// the type of assoc consts used in an equality bound.
#![feature(associated_const_equality, min_generic_const_args, unsized_const_params)]
#![allow(incomplete_features)]

trait Trait<'a> {
    #[type_const]
    const K: &'a ();
    //~^ ERROR the type of const parameters must not depend on other generic parameters
}

fn take(_: impl for<'r> Trait<'r, K = const { &() }>) {}

fn main() {}
