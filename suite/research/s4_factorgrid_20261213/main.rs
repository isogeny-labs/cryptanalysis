// Share the original scalar arithmetic, elimination and canonical change of basis.
#[allow(dead_code)]
mod implementation {
    include!("../s4_powergrid_20261213/main.rs");
    include!("blocks.rs");
}
fn main() {
    implementation::run()
}
