#![feature(min_generic_const_args, adt_const_params)]
#![expect(incomplete_features)]

use std::marker::ConstParamTy;

#[derive(Eq, PartialEq, ConstParamTy)]
struct Point(u32, u32);

#[derive(Eq, PartialEq, ConstParamTy)]
enum MyEnum<T> {
    Variant(T),
    Unit,
}

fn accepts_point<const P: Point>() {}
fn accepts_enum<const E: MyEnum<u32>>() {}

fn non_ctor() {}

fn test_errors() {
    accepts_point::<{ Point(const { 1 }) }>();
    //~^ ERROR tuple constructor has 2 arguments but 1 were provided

    accepts_point::<{ Point(const { 1 }, const { 2 }, const { 3 }) }>();
    //~^ ERROR tuple constructor has 2 arguments but 3 were provided

    accepts_point::<{ Pointt(const { 1 }, const { 2 }) }>();
    //~^ ERROR cannot find function, tuple struct or tuple variant `Pointt` in this scope
    //~| ERROR tuple constructor with invalid base path

    accepts_point::<{ non_ctor(const { 1 }, const { 2 }) }>();
    //~^ ERROR tuple constructor with invalid base path

    accepts_enum::<{ MyEnum::Unit() }>();
    //~^ ERROR tuple constructor with invalid base path
}

fn main() {}
