use large_num::{RealNumber, ToReal};
use num_bigint::BigInt;

fn main() {
    println!("=== Large Num Library Examples ===\n");

    // Basic arithmetic with exact precision
    println!("1. Basic Arithmetic:");
    let a = RealNumber::from(42);
    let b = RealNumber::from(17);
    
    println!("  {} + {} = {}", a.to_decimal(0), b.to_decimal(0), (a.clone() + b.clone()).to_decimal(0));
    println!("  {} - {} = {}", a.to_decimal(0), b.to_decimal(0), (a.clone() - b.clone()).to_decimal(0));
    println!("  {} * {} = {}", a.to_decimal(0), b.to_decimal(0), (a.clone() * b.clone()).to_decimal(0));
    println!("  {} / {} = {}", a.to_decimal(0), b.to_decimal(0), (a / b).to_decimal(10));

    // Working with very large numbers
    println!("\n2. Large Number Arithmetic:");
    let large1 = RealNumber::from(BigInt::parse_bytes(b"123456789012345678901234567890", 10).unwrap());
    let large2 = RealNumber::from(BigInt::parse_bytes(b"987654321098765432109876543210", 10).unwrap());
    
    let large_sum = large1.clone() + large2.clone();
    println!("  Large number addition result:");
    println!("  {}", large_sum.to_decimal(0));
    
    let large_product = large1 * large2;
    println!("  Large number multiplication result:");
    println!("  {}", large_product.to_decimal(0));

    // Mathematical constants
    println!("\n3. Mathematical Constants:");
    let pi = RealNumber::pi();
    let e = RealNumber::e();
    
    println!("  π = {}", pi.to_decimal(20));
    println!("  e = {}", e.to_decimal(20));

    // Mathematical functions
    println!("\n4. Mathematical Functions:");
    
    // Square roots
    let sqrt_2 = RealNumber::from(2).sqrt();
    let sqrt_10 = RealNumber::from(10).sqrt();
    println!("  √2 = {}", sqrt_2.to_decimal(15));
    println!("  √10 = {}", sqrt_10.to_decimal(15));
    
    // Powers
    let power_result = RealNumber::from(2).pow(100);
    println!("  2^100 = {}", power_result.to_decimal(0));
    
    // Factorials
    let fact_20 = RealNumber::factorial(20);
    println!("  20! = {}", fact_20.to_decimal(0));

    // Trigonometric functions
    println!("\n5. Trigonometric Functions:");
    let zero = RealNumber::from(0);
    let pi_over_2 = RealNumber::pi() / RealNumber::from(2);
    
    println!("  sin(0) = {}", zero.clone().sin().to_decimal(10));
    println!("  cos(0) = {}", zero.cos().to_decimal(10));
    println!("  sin(π/2) ≈ {}", pi_over_2.clone().sin().to_decimal(10));
    println!("  cos(π/2) ≈ {}", pi_over_2.cos().to_decimal(10));

    // High precision calculations
    println!("\n6. High Precision Calculations:");
    let one_third = RealNumber::from(1) / RealNumber::from(3);
    println!("  1/3 with 50 decimal places: {}", one_third.to_decimal(50));
    
    // Converting different types
    println!("\n7. Type Conversions:");
    let from_int = 42i32.to_real();
    let from_float = 3.14159f64.to_real();
    let from_long = 123456789i64.to_real();
    
    println!("  From i32(42): {}", from_int.to_decimal(0));
    println!("  From f64(3.14159): {}", from_float.to_decimal(10));
    println!("  From i64(123456789): {}", from_long.to_decimal(0));

    // Chained operations
    println!("\n8. Chained Operations:");
    let complex_calc = RealNumber::from(2)
        .pow(3)
        .sqrt()
        + RealNumber::pi()
        / RealNumber::from(4);
    
    println!("  (2^3)^(1/2) + π/4 = {}", complex_calc.to_decimal(15));

    // Error handling demonstration
    println!("\n9. Error Handling:");
    println!("  Note: Division by zero and invalid operations return appropriate errors");
    println!("  (Error handling is built into the RealResult type)");

    println!("\n=== End of Examples ===");
}