use std::fmt;
use std::sync::Arc;
use std::ops::{Add, Sub, Mul, Div, Neg};
use std::cmp::Ordering;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Zero, One, Signed, FromPrimitive, ToPrimitive};
use crate::{RealError, RealResult, Interval, Precision, ToReal};

/// Represents a real number using Recursive Real Arithmetic (RRA)
/// 
/// The core idea is that a real number is represented as a function that,
/// given a precision requirement, returns an interval containing the true value.
#[derive(Clone)]
pub struct RealNumber {
    /// The computation function that approximates this real number
    approx_fn: Arc<dyn Fn(&Precision) -> RealResult<Interval> + Send + Sync>,
}

impl RealNumber {
    /// Create a new RealNumber from an approximation function
    pub fn new<F>(f: F) -> Self
    where
        F: Fn(&Precision) -> RealResult<Interval> + Send + Sync + 'static,
    {
        Self {
            approx_fn: Arc::new(f),
        }
    }

    /// Create a RealNumber from a rational value
    pub fn from_rational(value: BigRational) -> Self {
        Self::new(move |_precision| {
            Ok(Interval::point(value.clone()))
        })
    }

    /// Create a RealNumber from an integer
    pub fn from_integer(value: BigInt) -> Self {
        Self::from_rational(BigRational::from(value))
    }

    /// Get an approximation of this real number within the given precision
    pub fn approximate(&self, precision: &Precision) -> RealResult<Interval> {
        (self.approx_fn)(precision)
    }

    /// Convert to a decimal string with specified precision
    pub fn to_decimal(&self, decimal_places: usize) -> String {
        let precision = Precision::new(decimal_places + 5); // Extra precision for rounding
        match self.approximate(&precision) {
            Ok(interval) => {
                if interval.is_point() {
                    format_rational_decimal(&interval.lower, decimal_places)
                } else {
                    // If not precise enough, return the midpoint
                    let midpoint = interval.midpoint();
                    format_rational_decimal(&midpoint, decimal_places)
                }
            }
            Err(_) => "NaN".to_string(),
        }
    }

    /// Check if this number is zero within the given precision
    pub fn is_zero(&self, precision: &Precision) -> bool {
        match self.approximate(precision) {
            Ok(interval) => interval.contains(&BigRational::zero()) && 
                           interval.is_precise_enough(precision),
            Err(_) => false,
        }
    }

    /// Check if this number is positive within the given precision
    pub fn is_positive(&self, precision: &Precision) -> bool {
        match self.approximate(precision) {
            Ok(interval) => interval.lower > BigRational::zero(),
            Err(_) => false,
        }
    }

    /// Check if this number is negative within the given precision
    pub fn is_negative(&self, precision: &Precision) -> bool {
        match self.approximate(precision) {
            Ok(interval) => interval.upper < BigRational::zero(),
            Err(_) => false,
        }
    }

    /// Absolute value
    pub fn abs(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            
            if interval.lower >= BigRational::zero() {
                // All positive
                Ok(interval)
            } else if interval.upper <= BigRational::zero() {
                // All negative
                Ok(Interval::new(-interval.upper.clone(), -interval.lower.clone())?)
            } else {
                // Crosses zero
                let abs_lower = (-interval.lower.clone()).max(interval.upper.clone());
                Ok(Interval::new(BigRational::zero(), abs_lower)?)
            }
        })
    }

    /// Square root (for non-negative numbers)
    pub fn sqrt(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            
            if interval.upper < BigRational::zero() {
                return Err(RealError::InvalidOperation(
                    "Square root of negative number".to_string()
                ));
            }

            // Use Newton's method for square root
            let lower_sqrt = if interval.lower <= BigRational::zero() {
                BigRational::zero()
            } else {
                sqrt_rational(&interval.lower, precision)?
            };

            let upper_sqrt = sqrt_rational(&interval.upper, precision)?;
            
            Interval::new(lower_sqrt, upper_sqrt)
        })
    }

    /// Power function (self^exponent)
    pub fn pow(self, exponent: i32) -> Self {
        if exponent == 0 {
            return Self::from_integer(BigInt::one());
        }

        if exponent == 1 {
            return self;
        }

        if exponent < 0 {
            return Self::from_integer(BigInt::one()) / self.pow(-exponent);
        }

        // Use exponentiation by squaring
        let mut result = Self::from_integer(BigInt::one());
        let mut base = self;
        let mut exp = exponent as u32;

        while exp > 0 {
            if exp % 2 == 1 {
                result = result * base.clone();
            }
            base = base.clone() * base;
            exp /= 2;
        }

        result
    }

    /// Natural logarithm
    pub fn ln(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            
            if interval.upper <= BigRational::zero() {
                return Err(RealError::InvalidOperation(
                    "Logarithm of non-positive number".to_string()
                ));
            }

            // For simplicity, use a basic approximation
            // In a full implementation, this would use Taylor series or other methods
            let lower_ln = ln_rational(&interval.lower, precision)?;
            let upper_ln = ln_rational(&interval.upper, precision)?;
            
            Interval::new(lower_ln, upper_ln)
        })
    }

    /// Exponential function
    pub fn exp(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            
            // For zero, return 1
            if interval.contains(&BigRational::zero()) && interval.is_point() && interval.lower.is_zero() {
                return Ok(Interval::point(BigRational::one()));
            }
            
            // Use Taylor series for small values, otherwise use properties of exp
            let lower_exp = if interval.lower.abs() < BigRational::from(BigInt::from(2)) {
                exp_rational_taylor(&interval.lower, precision)?
            } else {
                // For larger values, use exp(x) = exp(x/2)^2 recursively
                let half_x = &interval.lower / BigRational::from(BigInt::from(2));
                let half_exp = exp_rational_taylor(&half_x, precision)?;
                &half_exp * &half_exp
            };
            
            let upper_exp = if interval.upper.abs() < BigRational::from(BigInt::from(2)) {
                exp_rational_taylor(&interval.upper, precision)?
            } else {
                let half_x = &interval.upper / BigRational::from(BigInt::from(2));
                let half_exp = exp_rational_taylor(&half_x, precision)?;
                &half_exp * &half_exp
            };
            
            Interval::new(lower_exp, upper_exp)
        })
    }
}

// Arithmetic operations
impl Add for RealNumber {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(move |precision| {
            let a = self.approximate(precision)?;
            let b = other.approximate(precision)?;
            Ok(&a + &b)
        })
    }
}

impl Sub for RealNumber {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(move |precision| {
            let a = self.approximate(precision)?;
            let b = other.approximate(precision)?;
            Ok(&a - &b)
        })
    }
}

impl Mul for RealNumber {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self::new(move |precision| {
            let a = self.approximate(precision)?;
            let b = other.approximate(precision)?;
            Ok(&a * &b)
        })
    }
}

impl Div for RealNumber {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        Self::new(move |precision| {
            let a = self.approximate(precision)?;
            let b = other.approximate(precision)?;
            (&a / &b)
        })
    }
}

impl Neg for RealNumber {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            Ok(Interval::new(-interval.upper.clone(), -interval.lower.clone())?)
        })
    }
}

// Comparison operations
impl PartialEq for RealNumber {
    fn eq(&self, other: &Self) -> bool {
        let precision = Precision::default();
        match (self.approximate(&precision), other.approximate(&precision)) {
            (Ok(a), Ok(b)) => {
                if a.is_point() && b.is_point() {
                    a.lower == b.lower
                } else {
                    // For intervals, we need to check if they could be equal
                    a.intersects(&b)
                }
            }
            _ => false,
        }
    }
}

impl PartialOrd for RealNumber {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let precision = Precision::default();
        match (self.approximate(&precision), other.approximate(&precision)) {
            (Ok(a), Ok(b)) => {
                if a.upper < b.lower {
                    Some(Ordering::Less)
                } else if a.lower > b.upper {
                    Some(Ordering::Greater)
                } else if a.is_point() && b.is_point() && a.lower == b.lower {
                    Some(Ordering::Equal)
                } else {
                    None // Indeterminate
                }
            }
            _ => None,
        }
    }
}

// Conversions
impl From<i32> for RealNumber {
    fn from(value: i32) -> Self {
        Self::from_integer(BigInt::from(value))
    }
}

impl From<i64> for RealNumber {
    fn from(value: i64) -> Self {
        Self::from_integer(BigInt::from(value))
    }
}

impl From<f64> for RealNumber {
    fn from(value: f64) -> Self {
        if value.is_infinite() || value.is_nan() {
            panic!("Cannot convert infinite or NaN to RealNumber");
        }
        
        // Convert f64 to rational approximation
        let rational = approximate_float_as_rational(value);
        Self::from_rational(rational)
    }
}

impl From<BigInt> for RealNumber {
    fn from(value: BigInt) -> Self {
        Self::from_integer(value)
    }
}

impl From<BigRational> for RealNumber {
    fn from(value: BigRational) -> Self {
        Self::from_rational(value)
    }
}

impl ToReal for i32 {
    fn to_real(self) -> RealNumber {
        RealNumber::from(self)
    }
}

impl ToReal for i64 {
    fn to_real(self) -> RealNumber {
        RealNumber::from(self)
    }
}

impl ToReal for f64 {
    fn to_real(self) -> RealNumber {
        RealNumber::from(self)
    }
}

impl fmt::Display for RealNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_decimal(10))
    }
}

impl fmt::Debug for RealNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RealNumber({})", self.to_decimal(15))
    }
}

// Helper functions for mathematical operations

fn format_rational_decimal(rational: &BigRational, decimal_places: usize) -> String {
    if rational.is_zero() {
        return "0".to_string();
    }

    let is_negative = rational.is_negative();
    let abs_rational = rational.abs();
    
    // Convert to decimal
    let scale = BigInt::from(10u32).pow(decimal_places as u32);
    let scaled = &abs_rational * BigRational::from(scale);
    let integer_part = scaled.to_integer();
    
    let mut result = integer_part.to_string();
    
    // Pad with leading zeros if necessary
    if result.len() <= decimal_places {
        let leading_zeros = decimal_places - result.len();
        result = format!("0.{}{}", "0".repeat(leading_zeros), result);
    } else {
        let decimal_pos = result.len() - decimal_places;
        result.insert(decimal_pos, '.');
    }
    
    // Remove trailing zeros
    if result.contains('.') {
        result = result.trim_end_matches('0').trim_end_matches('.').to_string();
        if result.is_empty() || result == "-" {
            result = "0".to_string();
        }
    }
    
    if is_negative && result != "0" {
        format!("-{}", result)
    } else {
        result
    }
}

fn approximate_float_as_rational(value: f64) -> BigRational {
    // Simple approximation - convert to string and parse
    // In a production implementation, you'd want a more sophisticated method
    let s = format!("{:.15}", value);
    if let Some(dot_pos) = s.find('.') {
        let integer_part = &s[..dot_pos];
        let fractional_part = &s[dot_pos + 1..].trim_end_matches('0');
        
        if fractional_part.is_empty() {
            BigRational::from(BigInt::parse_bytes(integer_part.as_bytes(), 10).unwrap_or_default())
        } else {
            let numerator = BigInt::parse_bytes((integer_part.to_string() + fractional_part).as_bytes(), 10)
                .unwrap_or_default();
            let denominator = BigInt::from(10u32).pow(fractional_part.len() as u32);
            BigRational::new(numerator, denominator)
        }
    } else {
        BigRational::from(BigInt::parse_bytes(s.as_bytes(), 10).unwrap_or_default())
    }
}

fn sqrt_rational(x: &BigRational, precision: &Precision) -> RealResult<BigRational> {
    if x < &BigRational::zero() {
        return Err(RealError::InvalidOperation("Square root of negative number".to_string()));
    }
    
    if x == &BigRational::zero() {
        return Ok(BigRational::zero());
    }

    // Newton's method: x_{n+1} = (x_n + a/x_n) / 2
    let mut current = x.clone();
    let tolerance = BigRational::from(BigInt::one()) / 
                   BigRational::from(precision.tolerance());
    
    for _ in 0..precision.digits * 2 {
        let next = (&current + x / &current) / BigRational::from(BigInt::from(2));
        if (&next - &current).abs() < tolerance {
            return Ok(next);
        }
        current = next;
    }
    
    Ok(current)
}

fn ln_rational(_x: &BigRational, _precision: &Precision) -> RealResult<BigRational> {
    // Placeholder implementation
    // A full implementation would use Taylor series or other numerical methods
    Err(RealError::InvalidOperation("ln not fully implemented".to_string()))
}

fn exp_rational_taylor(x: &BigRational, precision: &Precision) -> RealResult<BigRational> {
    // Taylor series: e^x = Σ(x^n / n!) for n=0 to infinity
    let mut sum = BigRational::one();
    let mut term = BigRational::one();
    let mut factorial = BigRational::one();
    
    for n in 1..=precision.digits * 2 {
        factorial *= BigRational::from(BigInt::from(n));
        term *= x;
        
        let current_term = &term / &factorial;
        sum += &current_term;
        
        // Check for convergence
        let tolerance = BigRational::from(BigInt::one()) / 
                       BigRational::from(precision.tolerance());
        if current_term.abs() < tolerance {
            break;
        }
    }
    
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_real_creation() {
        let r = RealNumber::from(42);
        assert_eq!(r.to_decimal(0), "42");
    }

    #[test]
    fn test_real_arithmetic() {
        let a = RealNumber::from(10);
        let b = RealNumber::from(5);
        
        let sum = a.clone() + b.clone();
        assert_eq!(sum.to_decimal(0), "15");
        
        let diff = a.clone() - b.clone();
        assert_eq!(diff.to_decimal(0), "5");
        
        let product = a.clone() * b.clone();
        assert_eq!(product.to_decimal(0), "50");
        
        let quotient = a / b;
        assert_eq!(quotient.to_decimal(0), "2");
    }

    #[test]
    fn test_float_conversion() {
        let r = RealNumber::from(3.14159);
        let decimal = r.to_decimal(5);
        assert!(decimal.starts_with("3.1415"));
    }

    #[test]
    fn test_square_root() {
        let four = RealNumber::from(4);
        let sqrt_four = four.sqrt();
        assert_eq!(sqrt_four.to_decimal(0), "2");
    }
}