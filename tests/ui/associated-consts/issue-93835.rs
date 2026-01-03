#![feature(type_ascription)]

fn e() {
    type_ascribe!(p, a<p:p<e=6>>);
    //~^ ERROR cannot find type `a` in this scope
    //~| ERROR cannot find value
    //~| ERROR unbraced const blocks as const args are experimental
    //~| ERROR cannot find trait `p` in this scope
    //~| ERROR unbraced const blocks as const args are experimental
}

fn main() {}
