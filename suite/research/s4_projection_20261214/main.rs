// Separate entry point sharing the certified local algebra from #2846.
#[allow(dead_code)]
mod direct {
    include!("../s4_powergrid_20261213/main.rs");
    include!("../s4_factorgrid_20261213/blocks.rs");
    include!("project.rs");
}
fn main() {
    direct::build()
}
