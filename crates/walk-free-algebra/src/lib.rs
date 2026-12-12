//! Exact arithmetic and finite controls for the walk-free research review.

#![forbid(unsafe_code)]

pub mod circuit;
pub mod coverage;
pub mod polynomial;

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Dimension,
    InvalidModulus,
    InvalidBound,
    OutOfRange,
    Overflow,
    CenterBudget,
    TensorBudget,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Dimension => "input dimensions do not agree",
            Self::InvalidModulus => "moduli must be greater than one and pairwise coprime",
            Self::InvalidBound => "invalid reconstruction bound",
            Self::OutOfRange => "value is outside the declared range",
            Self::Overflow => "arithmetic exceeds the supported integer range",
            Self::CenterBudget => "the Hasse table exceeds its center budget",
            Self::TensorBudget => "the factored Hasse construction exceeds its scratch budget",
        };
        f.write_str(message)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
