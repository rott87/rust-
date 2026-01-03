#[cfg(false)]
fn syntax() {
    bar::<Item = 42>();
    //~^ ERROR unbraced const blocks as const args are experimental
    bar::<Item = { 42 }>();
    //~^ ERROR unbraced const blocks as const args are experimental
}

fn main() {}
