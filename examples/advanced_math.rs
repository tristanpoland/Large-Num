use large_num::RealNumber;

fn main() {
    println!("=== Advanced Mathematical Operations ===\n");

    // Numerical analysis example
    println!("1. Numerical Analysis - Computing derivatives:");
    let h = RealNumber::from(1) / RealNumber::from(1000000); // Very small h
    let x = RealNumber::from(2);
    
    // Approximate derivative of x^2 at x=2 using (f(x+h) - f(x))/h
    let f_x_plus_h = (x.clone() + h.clone()).pow(2);
    let f_x = x.pow(2);
    let derivative_approx = (f_x_plus_h - f_x) / h;
    
    println!("  d/dx(x²) at x=2 ≈ {} (exact: 4)", derivative_approx.to_decimal(8));

    // Series computations
    println!("\n2. Infinite Series Computations:");
    
    // Leibniz formula for π: π/4 = 1 - 1/3 + 1/5 - 1/7 + ...
    let mut pi_approx = RealNumber::from(0);
    let mut sign = 1;
    for n in 0..50 {  // Reduced from 1000 to 50 to avoid stack overflow
        let term = RealNumber::from(sign) / RealNumber::from(2 * n + 1);
        pi_approx = pi_approx + term;
        sign *= -1;
    }
    pi_approx = pi_approx * RealNumber::from(4);
    
    println!("  π using Leibniz formula (50 terms): {}", pi_approx.to_decimal(10));
    println!("  Actual π: {}", RealNumber::pi().to_decimal(10));

    // Computing e using series
    println!("\n3. Computing e using factorial series:");
    let e_computed = RealNumber::e();
    println!("  e = {}", e_computed.to_decimal(25));

    // Hyperbolic functions
    println!("\n4. Hyperbolic Functions:");
    let x = RealNumber::from(1);
    let sinh_1 = x.clone().sinh();
    let cosh_1 = x.clone().cosh();
    let tanh_1 = x.tanh();
    
    println!("  sinh(1) = {}", sinh_1.to_decimal(15));
    println!("  cosh(1) = {}", cosh_1.to_decimal(15));
    println!("  tanh(1) = {}", tanh_1.to_decimal(15));

    // Number theory applications
    println!("\n5. Number Theory:");
    
    // Computing large factorials
    let fact_50 = RealNumber::factorial(50);
    println!("  50! = {}", fact_50.to_decimal(0));
    
    // GCD and LCM
    let a = RealNumber::from(1071);
    let b = RealNumber::from(462);
    let gcd = a.clone().gcd(b.clone());
    let lcm = a.lcm(b);
    
    println!("  gcd(1071, 462) = {}", gcd.to_decimal(0));
    println!("  lcm(1071, 462) = {}", lcm.to_decimal(0));

    // Financial calculations
    println!("\n6. Financial Mathematics:");
    
    // Compound interest: A = P(1 + r/n)^(nt)
    let principal = RealNumber::from(1000);          // $1000
    let rate = RealNumber::from(5) / RealNumber::from(100);  // 5% annual rate
    let compounds_per_year = RealNumber::from(12);   // Monthly compounding
    let years = RealNumber::from(10);                // 10 years
    
    let base = RealNumber::from(1) + rate / compounds_per_year.clone();
    let exponent = (compounds_per_year * years).to_decimal(0).parse::<i32>().unwrap_or(0);
    let amount = principal * base.pow(exponent);
    
    println!("  $1000 at 5% compounded monthly for 10 years: ${}", amount.to_decimal(2));

    // Precision demonstration
    println!("\n7. Precision Control:");
    let one_over_seven = RealNumber::from(1) / RealNumber::from(7);
    
    println!("  1/7 with different precisions:");
    for precision in [5, 10, 20, 30] {  // Reduced max precision to avoid issues
        println!("    {} digits: {}", precision, one_over_seven.to_decimal(precision));
    }

    // Working with irrational numbers
    println!("\n8. Irrational Numbers:");
    let sqrt_2 = RealNumber::from(2).sqrt();
    let golden_ratio = (RealNumber::from(1) + RealNumber::from(5).sqrt()) / RealNumber::from(2);
    
    println!("  √2 = {}", sqrt_2.to_decimal(20));
    println!("  Golden ratio φ = {}", golden_ratio.to_decimal(20));
    
    // Verify some properties
    let sqrt_2_squared = sqrt_2.clone() * sqrt_2;
    println!("  (√2)² = {} (should be 2)", sqrt_2_squared.to_decimal(15));

    // Complex polynomial evaluation using Horner's method
    println!("\n9. Polynomial Evaluation:");
    let x = RealNumber::from(2);
    
    // Evaluate p(x) = x³ - 2x² + 3x - 1 at x = 2
    // Using Horner's method: ((1*x - 2)*x + 3)*x - 1
    let polynomial_result = ((x.clone() - RealNumber::from(2)) * x.clone() + RealNumber::from(3)) * x - RealNumber::from(1);
    println!("  p(2) where p(x) = x³ - 2x² + 3x - 1 = {}", polynomial_result.to_decimal(0));

    println!("\n=== End of Advanced Examples ===");
}