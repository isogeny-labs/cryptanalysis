#[allow(dead_code)]
mod control {
    include!("../s4_powergrid_20261213/main.rs");
    pub fn input(t: u8) -> super::Poly {
        Cost::default().quartic(t)
    }
}
