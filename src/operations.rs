use crate::{RealNumber, RealResult, RealError, Precision, Interval};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Zero, One, FromPrimitive, Signed};

/// Mathematical constants and functions
impl RealNumber {
    /// The mathematical constant π (pi)
    pub fn pi() -> Self {
        Self::new(|precision| {
            // Use Machin's formula: π/4 = 4*arctan(1/5) - arctan(1/239)
            let pi_approx = compute_pi_machin(precision)?;
            Ok(Interval::point(pi_approx))
        })
    }

    /// The mathematical constant e (Euler's number)
    pub fn e() -> Self {
        Self::new(|precision| {
            // Use series: e = Σ(1/n!) for n=0 to infinity
            let e_approx = compute_e_series(precision)?;
            Ok(Interval::point(e_approx))
        })
    }

    /// Natural logarithm of 2
    pub fn ln_2() -> Self {
        Self::new(|precision| {
            // Use series: ln(2) = Σ((-1)^(n+1)/n) for n=1 to infinity
            let ln2_approx = compute_ln2_series(precision)?;
            Ok(Interval::point(ln2_approx))
        })
    }

    /// Sine function
    pub fn sin(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            let lower_sin = sin_rational(&interval.lower, precision)?;
            let upper_sin = sin_rational(&interval.upper, precision)?;
            
            // Handle the case where sine might not be monotonic over the interval
            if (&interval.upper - &interval.lower) > BigRational::from(BigInt::from(7)) {
                // If interval is larger than 2π, sine can take any value in [-1, 1]
                return Ok(Interval::new(
                    BigRational::from(BigInt::from(-1)),
                    BigRational::from(BigInt::one())
                )?);
            }
            
            // For small intervals, assume monotonicity (simplified)
            let (lower, upper) = if lower_sin <= upper_sin {
                (lower_sin, upper_sin)
            } else {
                (upper_sin, lower_sin)
            };
            
            Interval::new(lower, upper)
        })
    }

    /// Cosine function
    pub fn cos(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            let lower_cos = cos_rational(&interval.lower, precision)?;
            let upper_cos = cos_rational(&interval.upper, precision)?;
            
            // Similar handling as sine
            if (&interval.upper - &interval.lower) > BigRational::from(BigInt::from(7)) {
                return Ok(Interval::new(
                    BigRational::from(BigInt::from(-1)),
                    BigRational::from(BigInt::one())
                )?);
            }
            
            let (lower, upper) = if lower_cos <= upper_cos {
                (lower_cos, upper_cos)
            } else {
                (upper_cos, lower_cos)
            };
            
            Interval::new(lower, upper)
        })
    }

    /// Tangent function
    pub fn tan(self) -> Self {
        let sin_x = self.clone().sin();
        let cos_x = self.cos();
        sin_x / cos_x
    }

    /// Arcsine function
    pub fn asin(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            
            // Check domain: [-1, 1]
            if interval.lower < BigRational::from(BigInt::from(-1)) ||
               interval.upper > BigRational::from(BigInt::one()) {
                return Err(RealError::InvalidOperation(
                    "asin domain error: input must be in [-1, 1]".to_string()
                ));
            }
            
            let lower_asin = asin_rational(&interval.lower, precision)?;
            let upper_asin = asin_rational(&interval.upper, precision)?;
            
            Interval::new(lower_asin, upper_asin)
        })
    }

    /// Arccosine function
    pub fn acos(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            
            // Check domain: [-1, 1]
            if interval.lower < BigRational::from(BigInt::from(-1)) ||
               interval.upper > BigRational::from(BigInt::one()) {
                return Err(RealError::InvalidOperation(
                    "acos domain error: input must be in [-1, 1]".to_string()
                ));
            }
            
            let lower_acos = acos_rational(&interval.lower, precision)?;
            let upper_acos = acos_rational(&interval.upper, precision)?;
            
            // acos is decreasing, so we swap lower and upper
            Interval::new(upper_acos, lower_acos)
        })
    }

    /// Arctangent function
    pub fn atan(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            let lower_atan = atan_rational(&interval.lower, precision)?;
            let upper_atan = atan_rational(&interval.upper, precision)?;
            
            Interval::new(lower_atan, upper_atan)
        })
    }

    /// Hyperbolic sine
    pub fn sinh(self) -> Self {
        let exp_x = self.clone().exp();
        let exp_neg_x = (-self).exp();
        (exp_x - exp_neg_x) / RealNumber::from(2)
    }

    /// Hyperbolic cosine
    pub fn cosh(self) -> Self {
        let exp_x = self.clone().exp();
        let exp_neg_x = (-self).exp();
        (exp_x + exp_neg_x) / RealNumber::from(2)
    }

    /// Hyperbolic tangent
    pub fn tanh(self) -> Self {
        let sinh_x = self.clone().sinh();
        let cosh_x = self.cosh();
        sinh_x / cosh_x
    }

    /// Factorial (for non-negative integers)
    pub fn factorial(n: u64) -> Self {
        if n == 0 || n == 1 {
            return Self::from(1);
        }
        
        let mut result = BigInt::one();
        for i in 2..=n {
            result *= BigInt::from(i);
        }
        
        Self::from(result)
    }

    /// Gamma function (generalization of factorial)
    pub fn gamma(self) -> Self {
        Self::new(move |precision| {
            let interval = self.approximate(precision)?;
            
            // Use Stirling's approximation for large values
            // For small values, use the recurrence relation Γ(x+1) = x·Γ(x)
            // This is a simplified implementation
            let gamma_approx = gamma_rational(&interval.midpoint(), precision)?;
            
            // For interval arithmetic, we'd need to compute bounds
            // For now, return a point interval
            Ok(Interval::point(gamma_approx))
        })
    }

    /// Greatest Common Divisor (for integers represented as RealNumbers)
    pub fn gcd(self, other: Self) -> Self {
        Self::new(move |precision| {
            let a_interval = self.approximate(precision)?;
            let b_interval = other.approximate(precision)?;
            
            // Check if both are integers (point intervals with integer values)
            if !a_interval.is_point() || !b_interval.is_point() {
                return Err(RealError::InvalidOperation(
                    "GCD requires integer inputs".to_string()
                ));
            }
            
            let a = a_interval.lower.to_integer();
            let b = b_interval.lower.to_integer();
            
            let gcd_result = gcd_bigint(&a, &b);
            Ok(Interval::point(BigRational::from(gcd_result)))
        })
    }

    /// Least Common Multiple (for integers represented as RealNumbers)
    pub fn lcm(self, other: Self) -> Self {
        let gcd_val = self.clone().gcd(other.clone());
        (self * other) / gcd_val
    }
}

// Helper functions for mathematical computations

fn compute_pi_machin(precision: &Precision) -> RealResult<BigRational> {
    // Machin's formula: π/4 = 4*arctan(1/5) - arctan(1/239)
    let working_precision = precision.working_precision();
    
    let atan_1_5 = atan_rational(&BigRational::new(BigInt::one(), BigInt::from(5)), &working_precision)?;
    let atan_1_239 = atan_rational(&BigRational::new(BigInt::one(), BigInt::from(239)), &working_precision)?;
    
    let pi_over_4 = BigRational::from(BigInt::from(4)) * atan_1_5 - atan_1_239;
    let pi = BigRational::from(BigInt::from(4)) * pi_over_4;
    
    Ok(pi)
}

fn compute_e_series(precision: &Precision) -> RealResult<BigRational> {
    // e = Σ(1/n!) for n=0 to infinity
    let mut sum = BigRational::zero();
    let mut factorial = BigRational::one();
    
    for n in 0..precision.digits * 2 {
        if n > 0 {
            factorial *= BigRational::from(BigInt::from(n));
        }
        
        let term = BigRational::one() / &factorial;
        sum += &term;
        
        // Check for convergence
        let tolerance = BigRational::from(BigInt::one()) / 
                       BigRational::from(precision.tolerance());
        if term < tolerance {
            break;
        }
    }
    
    Ok(sum)
}

fn compute_ln2_series(precision: &Precision) -> RealResult<BigRational> {
    // ln(2) = Σ((-1)^(n+1)/n) for n=1 to infinity
    let mut sum = BigRational::zero();
    let mut sign = 1i32;
    
    for n in 1..=precision.digits * 4 {
        let term = BigRational::new(BigInt::from(sign), BigInt::from(n));
        sum += &term;
        sign *= -1;
        
        // Check for convergence
        let tolerance = BigRational::from(BigInt::one()) / 
                       BigRational::from(precision.tolerance());
        if term.abs() < tolerance {
            break;
        }
    }
    
    Ok(sum)
}

fn sin_rational(x: &BigRational, precision: &Precision) -> RealResult<BigRational> {
    // Taylor series: sin(x) = Σ((-1)^n * x^(2n+1) / (2n+1)!) for n=0 to infinity
    let mut sum = BigRational::zero();
    let mut term = x.clone();
    let mut factorial = BigRational::one();
    let x_squared = x * x;
    let mut sign = 1i32;
    
    for n in 0..precision.digits {
        if n > 0 {
            factorial *= BigRational::from(BigInt::from(2 * n));
            factorial *= BigRational::from(BigInt::from(2 * n + 1));
            term *= &x_squared;
            sign *= -1;
        }
        
        let current_term = BigRational::from(BigInt::from(sign)) * &term / &factorial;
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

fn cos_rational(x: &BigRational, precision: &Precision) -> RealResult<BigRational> {
    // Taylor series: cos(x) = Σ((-1)^n * x^(2n) / (2n)!) for n=0 to infinity
    let mut sum = BigRational::one();
    let mut term = BigRational::one();
    let mut factorial = BigRational::one();
    let x_squared = x * x;
    let mut sign = -1i32;
    
    for n in 1..precision.digits {
        factorial *= BigRational::from(BigInt::from(2 * n - 1));
        factorial *= BigRational::from(BigInt::from(2 * n));
        term *= &x_squared;
        
        let current_term = BigRational::from(BigInt::from(sign)) * &term / &factorial;
        sum += &current_term;
        sign *= -1;
        
        // Check for convergence
        let tolerance = BigRational::from(BigInt::one()) / 
                       BigRational::from(precision.tolerance());
        if current_term.abs() < tolerance {
            break;
        }
    }
    
    Ok(sum)
}

fn atan_rational(x: &BigRational, precision: &Precision) -> RealResult<BigRational> {
    // Use Taylor series for small x: arctan(x) = Σ((-1)^n * x^(2n+1) / (2n+1))
    // For larger x, use the identity: arctan(x) = π/2 - arctan(1/x) for x > 0
    
    if x.abs() > BigRational::one() {
        let pi_over_2 = compute_pi_machin(precision)? / BigRational::from(BigInt::from(2));
        let atan_reciprocal = atan_rational(&(BigRational::one() / x), precision)?;
        
        return if x > &BigRational::zero() {
            Ok(pi_over_2 - atan_reciprocal)
        } else {
            Ok(-pi_over_2 - atan_reciprocal)
        };
    }
    
    // Taylor series for |x| <= 1
    let mut sum = BigRational::zero();
    let mut term = x.clone();
    let x_squared = x * x;
    let mut sign = 1i32;
    
    for n in 0..precision.digits * 2 {
        let denominator = BigRational::from(BigInt::from(2 * n + 1));
        let current_term = BigRational::from(BigInt::from(sign)) * &term / denominator;
        sum += &current_term;
        
        term *= &x_squared;
        sign *= -1;
        
        // Check for convergence
        let tolerance = BigRational::from(BigInt::one()) / 
                       BigRational::from(precision.tolerance());
        if current_term.abs() < tolerance {
            break;
        }
    }
    
    Ok(sum)
}

fn asin_rational(x: &BigRational, _precision: &Precision) -> RealResult<BigRational> {
    // Placeholder - would use Taylor series or other numerical methods
    // asin(x) = Σ((2n)! * x^(2n+1)) / (4^n * (n!)^2 * (2n+1)) for |x| < 1
    Err(RealError::InvalidOperation("asin not fully implemented".to_string()))
}

fn acos_rational(x: &BigRational, precision: &Precision) -> RealResult<BigRational> {
    // acos(x) = π/2 - asin(x)
    let pi_over_2 = compute_pi_machin(precision)? / BigRational::from(BigInt::from(2));
    let asin_x = asin_rational(x, precision)?;
    Ok(pi_over_2 - asin_x)
}

fn gamma_rational(_x: &BigRational, _precision: &Precision) -> RealResult<BigRational> {
    // Placeholder for Gamma function implementation
    // Would use Stirling's approximation or other numerical methods
    Err(RealError::InvalidOperation("gamma not fully implemented".to_string()))
}

fn gcd_bigint(a: &BigInt, b: &BigInt) -> BigInt {
    let mut a = a.abs();
    let mut b = b.abs();
    
    while !b.is_zero() {
        let temp = b.clone();
        b = &a % &b;
        a = temp;
    }
    
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pi() {
        let pi = RealNumber::pi();
        let pi_str = pi.to_decimal(5);
        assert!(pi_str.starts_with("3.1415"));
    }

    #[test]
    fn test_e() {
        let e = RealNumber::e();
        let e_str = e.to_decimal(5);
        assert!(e_str.starts_with("2.7182"));
    }

    #[test]
    fn test_trigonometric() {
        let zero = RealNumber::from(0);
        let sin_zero = zero.clone().sin();
        assert_eq!(sin_zero.to_decimal(5), "0");
        
        let cos_zero = zero.cos();
        assert_eq!(cos_zero.to_decimal(5), "1");
    }

    #[test]
    fn test_factorial() {
        let fact_5 = RealNumber::factorial(5);
        assert_eq!(fact_5.to_decimal(0), "120");
    }

    #[test]
    fn test_gcd() {
        let a = RealNumber::from(48);
        let b = RealNumber::from(18);
        let gcd_result = a.gcd(b);
        assert_eq!(gcd_result.to_decimal(0), "6");
    }
}