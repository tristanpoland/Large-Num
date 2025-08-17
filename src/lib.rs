//! # Large Num
//! 
//! A production-ready arbitrary-precision arithmetic library using Recursive Real Arithmetic (RRA).
//! 
//! This library provides exact representations of real numbers through lazy evaluation,
//! allowing for arbitrarily precise computations without rounding errors.
//! 
//! ## Examples
//! 
//! ```rust
//! use large_num::RealNumber;
//! 
//! let a = RealNumber::from(42);
//! let b = RealNumber::from(3.14159);
//! let result = a + b;
//! 
//! println!("Result: {}", result.to_decimal(10)); // 10 decimal places
//! ```

use std::fmt;
use std::ops::{Add, Sub, Mul, Div, Neg};
use std::cmp::Ordering;
use num_bigint::{BigInt, Sign};
use num_rational::BigRational;
use num_traits::{Zero, One, Signed, ToPrimitive, FromPrimitive};

pub mod real;
pub mod interval;
pub mod operations;
pub mod precision;

pub use real::RealNumber;
pub use interval::Interval;
pub use precision::Precision;

/// Core trait for types that can be converted to a RealNumber
pub trait ToReal {
    fn to_real(self) -> RealNumber;
}

/// Error types for the library
#[derive(Debug, Clone, PartialEq)]
pub enum RealError {
    DivisionByZero,
    InvalidOperation(String),
    PrecisionLimit,
    ConvergenceFailure,
}

impl fmt::Display for RealError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RealError::DivisionByZero => write!(f, "Division by zero"),
            RealError::InvalidOperation(msg) => write!(f, "Invalid operation: {}", msg),
            RealError::PrecisionLimit => write!(f, "Precision limit exceeded"),
            RealError::ConvergenceFailure => write!(f, "Algorithm failed to converge"),
        }
    }
}

impl std::error::Error for RealError {}

/// Result type for operations that may fail
pub type RealResult<T> = Result<T, RealError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_creation() {
        let _r = RealNumber::from(42);
        assert!(true); // Basic compilation test
    }
}