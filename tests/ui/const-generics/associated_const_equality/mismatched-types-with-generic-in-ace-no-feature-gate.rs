trait Owner {
    const C<const N: u32>: u32 = N;
    //~^ ERROR: generic const items are experimental
}

impl Owner for () {}
fn take0<const N: u64>(_: impl Owner<C<N> = { N }>) {}
//~^ ERROR: unbraced const blocks as const args are experimental

fn main() {
    take0::<128>(());
}
