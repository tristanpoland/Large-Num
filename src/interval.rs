use std::fmt;
use std::cmp::Ordering;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Zero, One, Signed};
use crate::{RealError, RealResult, Precision};

/// Represents a closed interval [lower, upper] used in interval arithmetic
#[derive(Debug, Clone, PartialEq)]
pub struct Interval {
    /// Lower bound (inclusive)
    pub lower: BigRational,
    /// Upper bound (inclusive)
    pub upper: BigRational,
}

impl Interval {
    /// Create a new interval
    pub fn new(lower: BigRational, upper: BigRational) -> RealResult<Self> {
        if lower > upper {
            return Err(RealError::InvalidOperation(
                "Lower bound cannot be greater than upper bound".to_string()
            ));
        }
        Ok(Self { lower, upper })
    }

    /// Create a point interval (where lower = upper)
    pub fn point(value: BigRational) -> Self {
        Self {
            lower: value.clone(),
            upper: value,
        }
    }

    /// Create an interval from integers
    pub fn from_ints(lower: i64, upper: i64) -> RealResult<Self> {
        Self::new(
            BigRational::from(BigInt::from(lower)),
            BigRational::from(BigInt::from(upper))
        )
    }

    /// Check if this is a point interval (lower = upper)
    pub fn is_point(&self) -> bool {
        self.lower == self.upper
    }

    /// Get the width of the interval
    pub fn width(&self) -> BigRational {
        &self.upper - &self.lower
    }

    /// Get the midpoint of the interval
    pub fn midpoint(&self) -> BigRational {
        (&self.lower + &self.upper) / BigRational::from(BigInt::from(2))
    }

    /// Check if the interval contains a value
    pub fn contains(&self, value: &BigRational) -> bool {
        &self.lower <= value && value <= &self.upper
    }

    /// Check if this interval contains another interval
    pub fn contains_interval(&self, other: &Interval) -> bool {
        self.lower <= other.lower && other.upper <= self.upper
    }

    /// Check if two intervals intersect
    pub fn intersects(&self, other: &Interval) -> bool {
        !(self.upper < other.lower || other.upper < self.lower)
    }

    /// Compute the intersection of two intervals
    pub fn intersection(&self, other: &Interval) -> Option<Interval> {
        if !self.intersects(other) {
            return None;
        }

        let lower = if self.lower > other.lower { &self.lower } else { &other.lower };
        let upper = if self.upper < other.upper { &self.upper } else { &other.upper };
        
        Some(Interval {
            lower: lower.clone(),
            upper: upper.clone(),
        })
    }

    /// Check if the interval is sufficiently narrow for the given precision
    pub fn is_precise_enough(&self, precision: &Precision) -> bool {
        if self.is_point() {
            return true;
        }

        let tolerance = BigRational::from(BigInt::one()) / 
                       BigRational::from(precision.tolerance());
        self.width() <= tolerance
    }

    /// Refine the interval by computing a tighter bound
    pub fn refine(&self, precision: &Precision) -> Self {
        if self.is_precise_enough(precision) {
            return self.clone();
        }

        // For now, return the midpoint as a point interval
        // In a full implementation, this would use more sophisticated methods
        let mid = self.midpoint();
        let epsilon = BigRational::from(BigInt::one()) / 
                     BigRational::from(precision.tolerance());
        
        Interval {
            lower: &mid - &epsilon,
            upper: &mid + &epsilon,
        }
    }

    /// Get a decimal approximation of the interval
    pub fn to_decimal(&self, precision: usize) -> String {
        if self.is_point() {
            format_rational(&self.lower, precision)
        } else {
            format!("[{}, {}]", 
                format_rational(&self.lower, precision),
                format_rational(&self.upper, precision))
        }
    }
}

/// Addition for intervals
impl std::ops::Add for &Interval {
    type Output = Interval;

    fn add(self, other: &Interval) -> Interval {
        Interval {
            lower: &self.lower + &other.lower,
            upper: &self.upper + &other.upper,
        }
    }
}

/// Subtraction for intervals
impl std::ops::Sub for &Interval {
    type Output = Interval;

    fn sub(self, other: &Interval) -> Interval {
        Interval {
            lower: &self.lower - &other.upper,
            upper: &self.upper - &other.lower,
        }
    }
}

/// Multiplication for intervals
impl std::ops::Mul for &Interval {
    type Output = Interval;

    fn mul(self, other: &Interval) -> Interval {
        let products = [
            &self.lower * &other.lower,
            &self.lower * &other.upper,
            &self.upper * &other.lower,
            &self.upper * &other.upper,
        ];

        let mut min = products[0].clone();
        let mut max = products[0].clone();

        for product in &products[1..] {
            if product < &min {
                min = product.clone();
            }
            if product > &max {
                max = product.clone();
            }
        }

        Interval {
            lower: min,
            upper: max,
        }
    }
}

/// Division for intervals
impl std::ops::Div for &Interval {
    type Output = RealResult<Interval>;

    fn div(self, other: &Interval) -> RealResult<Interval> {
        // Check for division by zero
        if other.contains(&BigRational::zero()) {
            return Err(RealError::DivisionByZero);
        }

        let reciprocals = [
            BigRational::one() / &other.lower,
            BigRational::one() / &other.upper,
        ];

        let inv_interval = if other.lower.is_positive() {
            Interval {
                lower: reciprocals[1].clone(),
                upper: reciprocals[0].clone(),
            }
        } else {
            Interval {
                lower: reciprocals[0].clone(),
                upper: reciprocals[1].clone(),
            }
        };

        Ok(self * &inv_interval)
    }
}

impl fmt::Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_point() {
            write!(f, "{}", format_rational(&self.lower, 10))
        } else {
            write!(f, "[{}, {}]", 
                format_rational(&self.lower, 6),
                format_rational(&self.upper, 6))
        }
    }
}

/// Helper function to format a BigRational as a decimal string
fn format_rational(rational: &BigRational, precision: usize) -> String {
    if rational.is_zero() {
        return "0".to_string();
    }

    let is_negative = rational.is_negative();
    let abs_rational = rational.abs();
    
    // Convert to decimal by multiplying by 10^precision and taking integer part
    let scale = BigInt::from(10u32).pow(precision as u32);
    let scaled = &abs_rational * BigRational::from(scale);
    let integer_part = scaled.to_integer();
    
    let mut result = integer_part.to_string();
    
    // Insert decimal point
    if result.len() <= precision {
        let leading_zeros = precision - result.len();
        result = format!("0.{}{}", "0".repeat(leading_zeros), result);
    } else {
        let decimal_pos = result.len() - precision;
        result.insert(decimal_pos, '.');
    }
    
    // Remove trailing zeros after decimal point
    if result.contains('.') {
        result = result.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    
    if is_negative {
        format!("-{}", result)
    } else {
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interval_creation() {
        let interval = Interval::from_ints(1, 3).unwrap();
        assert_eq!(interval.lower, BigRational::from(BigInt::from(1)));
        assert_eq!(interval.upper, BigRational::from(BigInt::from(3)));
    }

    #[test]
    fn test_point_interval() {
        let point = Interval::point(BigRational::from(BigInt::from(5)));
        assert!(point.is_point());
        assert_eq!(point.width(), BigRational::zero());
    }

    #[test]
    fn test_interval_addition() {
        let a = Interval::from_ints(1, 2).unwrap();
        let b = Interval::from_ints(3, 4).unwrap();
        let result = &a + &b;
        
        assert_eq!(result.lower, BigRational::from(BigInt::from(4)));
        assert_eq!(result.upper, BigRational::from(BigInt::from(6)));
    }

    #[test]
    fn test_interval_multiplication() {
        let a = Interval::from_ints(2, 3).unwrap();
        let b = Interval::from_ints(4, 5).unwrap();
        let result = &a * &b;
        
        assert_eq!(result.lower, BigRational::from(BigInt::from(8)));
        assert_eq!(result.upper, BigRational::from(BigInt::from(15)));
    }
}