use std::fmt;
use num_bigint::BigInt;

/// Represents the precision requirements for a computation
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Precision {
    /// Number of decimal digits of precision required
    pub digits: usize,
    /// Exponential scale (power of 10)
    pub scale: i64,
}

impl Precision {
    /// Create a new precision specification
    pub fn new(digits: usize) -> Self {
        Self {
            digits,
            scale: 0,
        }
    }

    /// Create precision with a specific scale
    pub fn with_scale(digits: usize, scale: i64) -> Self {
        Self { digits, scale }
    }

    /// Get the effective precision as a big integer power of 10
    pub fn as_big_int(&self) -> BigInt {
        let base = BigInt::from(10u32);
        let exp = self.digits as u32;
        base.pow(exp) * BigInt::from(10i64).pow(self.scale.abs() as u32)
    }

    /// Get the tolerance (1/10^digits)
    pub fn tolerance(&self) -> BigInt {
        let base = BigInt::from(10u32);
        base.pow(self.digits as u32)
    }

    /// Increase precision by the specified number of digits
    pub fn increase(&self, additional_digits: usize) -> Self {
        Self {
            digits: self.digits + additional_digits,
            scale: self.scale,
        }
    }

    /// Double the precision
    pub fn double(&self) -> Self {
        Self {
            digits: self.digits * 2,
            scale: self.scale,
        }
    }

    /// Get working precision (typically higher than requested precision)
    pub fn working_precision(&self) -> Self {
        self.increase(10) // Add 10 guard digits
    }
}

impl Default for Precision {
    fn default() -> Self {
        Self::new(50) // 50 decimal digits by default
    }
}

impl fmt::Display for Precision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.digits, self.scale)
    }
}

impl From<usize> for Precision {
    fn from(digits: usize) -> Self {
        Self::new(digits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_precision_creation() {
        let p = Precision::new(30);
        assert_eq!(p.digits, 30);
        assert_eq!(p.scale, 0);
    }

    #[test]
    fn test_precision_increase() {
        let p = Precision::new(10);
        let p2 = p.increase(5);
        assert_eq!(p2.digits, 15);
    }

    #[test]
    fn test_working_precision() {
        let p = Precision::new(10);
        let wp = p.working_precision();
        assert_eq!(wp.digits, 20);
    }
}