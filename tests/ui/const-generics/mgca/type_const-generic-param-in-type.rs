#![expect(incomplete_features)]
#![feature(adt_const_params, unsized_const_params, min_generic_const_args, generic_const_items)]

#[type_const]
const FOO<T: core::marker::ConstParamTy_>: [T; 0] = const { [] };
//~^ ERROR the type of const parameters must not depend on other generic parameters

trait Tr {
    #[type_const]
    const ASSOC<T: core::marker::ConstParamTy_>: [T; 0];
    //~^ ERROR the type of const parameters must not depend on other generic parameters
}

impl Tr for () {
    #[type_const]
    const ASSOC<T: core::marker::ConstParamTy_>: [T; 0] = const { [] };
    //~^ ERROR the type of const parameters must not depend on other generic parameters
}

fn main() {}
