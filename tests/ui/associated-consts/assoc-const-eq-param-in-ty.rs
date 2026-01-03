// Regression test for issue #108271.
// Detect and reject generic params in the type of assoc consts used in an equality bound.
#![feature(
    associated_const_equality,
    min_generic_const_args,
    adt_const_params,
    unsized_const_params,
)]
#![allow(incomplete_features)]

use std::marker::ConstParamTy_;

trait Trait<'a, T: 'a + ConstParamTy_, const N: usize> {
    #[type_const]
    const K: &'a [T; N];
    //~^ ERROR the type of const parameters must not depend on other generic parameters
    //~| ERROR the type of const parameters must not depend on other generic parameters
    //~| ERROR the type of const parameters must not depend on other generic parameters
}

fn take0<'r, A: 'r + ConstParamTy_, const Q: usize>(
    _: impl Trait<'r, A, Q, K = const { loop {} }>
) {}

trait Project: ConstParamTy_ {
    #[type_const]
    const SELF: Self;
    //~^ ERROR the type of const parameters must not depend on other generic parameters
}

fn take1(_: impl Project<SELF = const {}>) {}

fn take2<P: Project<SELF = const {}>>(_: P) {}

trait Iface<'r>: ConstParamTy_ {
    type Assoc<const Q: usize>: Trait<'r, Self, Q, K = const { loop {} }>
    where
        Self: Sized + 'r;
}

fn main() {}
