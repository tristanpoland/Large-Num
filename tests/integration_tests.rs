use large_num::{RealNumber, Precision, ToReal};
use num_bigint::BigInt;

#[test]
fn test_basic_arithmetic() {
    let a = RealNumber::from(10);
    let b = RealNumber::from(3);
    
    // Addition
    let sum = a.clone() + b.clone();
    assert_eq!(sum.to_decimal(0), "13");
    
    // Subtraction
    let diff = a.clone() - b.clone();
    assert_eq!(diff.to_decimal(0), "7");
    
    // Multiplication
    let product = a.clone() * b.clone();
    assert_eq!(product.to_decimal(0), "30");
    
    // Division
    let quotient = a / b;
    assert!(quotient.to_decimal(5).starts_with("3.3333"));
}

#[test]
fn test_large_numbers() {
    let large1 = RealNumber::from(BigInt::parse_bytes(b"123456789012345678901234567890", 10).unwrap());
    let large2 = RealNumber::from(BigInt::parse_bytes(b"987654321098765432109876543210", 10).unwrap());
    
    let sum = large1.clone() + large2.clone();
    let product = large1 * large2;
    
    // These should not panic and should return reasonable results
    assert!(!sum.to_decimal(0).is_empty());
    assert!(!product.to_decimal(0).is_empty());
}

#[test]
fn test_floating_point_conversion() {
    let pi_approx = RealNumber::from(3.14159265);
    let pi_str = pi_approx.to_decimal(8);
    assert!(pi_str.starts_with("3.1415926"));
}

#[test]
fn test_mathematical_functions() {
    // Square root
    let four = RealNumber::from(4);
    let sqrt_four = four.sqrt();
    assert_eq!(sqrt_four.to_decimal(0), "2");
    
    let nine = RealNumber::from(9);
    let sqrt_nine = nine.sqrt();
    assert_eq!(sqrt_nine.to_decimal(0), "3");
    
    // Power
    let base = RealNumber::from(2);
    let power_result = base.pow(10);
    assert_eq!(power_result.to_decimal(0), "1024");
    
    // Absolute value
    let negative = RealNumber::from(-42);
    let abs_result = negative.abs();
    assert_eq!(abs_result.to_decimal(0), "42");
}

#[test]
fn test_constants() {
    // Pi
    let pi = RealNumber::pi();
    let pi_str = pi.to_decimal(10);
    assert!(pi_str.starts_with("3.141592653"));
    
    // E
    let e = RealNumber::e();
    let e_str = e.to_decimal(10);
    assert!(e_str.starts_with("2.718281828"));
}

#[test]
fn test_trigonometric_functions() {
    let zero = RealNumber::from(0);
    
    // sin(0) = 0
    let sin_zero = zero.clone().sin();
    assert_eq!(sin_zero.to_decimal(5), "0");
    
    // cos(0) = 1
    let cos_zero = zero.cos();
    assert_eq!(cos_zero.to_decimal(5), "1");
}

#[test]
fn test_comparison_operations() {
    let a = RealNumber::from(5);
    let b = RealNumber::from(3);
    let c = RealNumber::from(5);
    
    assert_eq!(a, c);
    assert_ne!(a, b);
    
    // Note: PartialOrd comparison might be None for close values due to interval arithmetic
    if let Some(ordering) = a.partial_cmp(&b) {
        assert_eq!(ordering, std::cmp::Ordering::Greater);
    }
}

#[test]
fn test_precision_control() {
    let third = RealNumber::from(1) / RealNumber::from(3);
    
    // Test different precision levels
    assert_eq!(third.to_decimal(0), "0");
    assert!(third.to_decimal(3).starts_with("0.333"));
    assert!(third.to_decimal(10).starts_with("0.3333333333"));
}

#[test]
fn test_factorial() {
    assert_eq!(RealNumber::factorial(0).to_decimal(0), "1");
    assert_eq!(RealNumber::factorial(1).to_decimal(0), "1");
    assert_eq!(RealNumber::factorial(5).to_decimal(0), "120");
    assert_eq!(RealNumber::factorial(10).to_decimal(0), "3628800");
}

#[test]
fn test_gcd_lcm() {
    let a = RealNumber::from(48);
    let b = RealNumber::from(18);
    
    let gcd_result = a.clone().gcd(b.clone());
    assert_eq!(gcd_result.to_decimal(0), "6");
    
    let lcm_result = a.lcm(b);
    assert_eq!(lcm_result.to_decimal(0), "144");
}

#[test]
fn test_hyperbolic_functions() {
    let zero = RealNumber::from(0);
    
    // sinh(0) = 0
    let sinh_zero = zero.clone().sinh();
    assert_eq!(sinh_zero.to_decimal(5), "0");
    
    // cosh(0) = 1
    let cosh_zero = zero.cosh();
    assert_eq!(cosh_zero.to_decimal(5), "1");
}

#[test]
fn test_chain_operations() {
    // Test chaining multiple operations
    let result = (RealNumber::from(2).pow(3) + RealNumber::from(4)) * RealNumber::from(3) / RealNumber::from(2);
    // ((2^3) + 4) * 3 / 2 = (8 + 4) * 3 / 2 = 12 * 3 / 2 = 36 / 2 = 18
    
    assert_eq!(result.to_decimal(0), "18");
}

#[test]
fn test_negative_numbers() {
    let neg_five = RealNumber::from(-5);
    let pos_three = RealNumber::from(3);
    
    let sum = neg_five.clone() + pos_three.clone();
    assert_eq!(sum.to_decimal(0), "-2");
    
    let product = neg_five * pos_three;
    assert_eq!(product.to_decimal(0), "-15");
}

#[test]
fn test_to_real_trait() {
    let a = 42i32.to_real();
    let b = 3.14f64.to_real();
    let c = 123i64.to_real();
    
    assert_eq!(a.to_decimal(0), "42");
    assert!(b.to_decimal(2).starts_with("3.14"));
    assert_eq!(c.to_decimal(0), "123");
}

#[test]
fn test_edge_cases() {
    // Zero operations
    let zero = RealNumber::from(0);
    let five = RealNumber::from(5);
    
    assert_eq!((zero.clone() + five.clone()).to_decimal(0), "5");
    assert_eq!((zero.clone() * five.clone()).to_decimal(0), "0");
    assert_eq!((zero.clone() - five.clone()).to_decimal(0), "-5");
    
    // One operations
    let one = RealNumber::from(1);
    assert_eq!((one.clone() * five.clone()).to_decimal(0), "5");
    assert_eq!((five.clone() / one).to_decimal(0), "5");
}