# Large Num

A production-ready Rust library for arbitrary-precision arithmetic using Recursive Real Arithmetic (RRA).

## Overview

Large Num provides exact representations of real numbers through lazy evaluation, allowing for arbitrarily precise computations without rounding errors. The library is built on the principles of Recursive Real Arithmetic (RRA), where real numbers are represented as functions that compute arbitrarily precise approximations on demand.

## Features

- **Arbitrary Precision**: Compute with numbers of any size and precision
- **Exact Arithmetic**: No rounding errors for rational operations
- **Mathematical Functions**: Complete set of mathematical operations including:
  - Basic arithmetic (+, -, *, /)
  - Powers and roots
  - Trigonometric functions (sin, cos, tan, asin, acos, atan)
  - Hyperbolic functions (sinh, cosh, tanh)
  - Exponential and logarithmic functions
  - Mathematical constants (π, e)
- **Large Number Support**: Handle numbers with thousands of digits
- **Type Safety**: Strong typing with comprehensive error handling
- **Performance Optimized**: Efficient algorithms for large-scale computations

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
large_num = "0.1.0"
```

## Basic Usage

```rust
use large_num::{RealNumber, ToReal};

// Basic arithmetic
let a = RealNumber::from(42);
let b = RealNumber::from(17);
let result = a + b;
println!("42 + 17 = {}", result.to_decimal(0)); // "59"

// High precision division
let one_third = RealNumber::from(1) / RealNumber::from(3);
println!("1/3 = {}", one_third.to_decimal(50));
// "0.33333333333333333333333333333333333333333333333333"

// Mathematical constants
let pi = RealNumber::pi();
let e = RealNumber::e();
println!("π = {}", pi.to_decimal(20)); // "3.14159265358979323846"
println!("e = {}", e.to_decimal(20)); // "2.71828182845904523536"

// Mathematical functions
let sqrt_2 = RealNumber::from(2).sqrt();
println!("√2 = {}", sqrt_2.to_decimal(15)); // "1.414213562373095"

// Large numbers
use num_bigint::BigInt;
let large = RealNumber::from(BigInt::parse_bytes(b"123456789012345678901234567890", 10).unwrap());
let very_large = large.pow(2);
println!("Large number squared: {}", very_large.to_decimal(0));
```

## Advanced Examples

### Working with Series and Precision

```rust
use large_num::RealNumber;

// Compute π using Leibniz formula
let mut pi_approx = RealNumber::from(0);
let mut sign = 1;
for n in 0..1000 {
    let term = RealNumber::from(sign) / RealNumber::from(2 * n + 1);
    pi_approx = pi_approx + term;
    sign *= -1;
}
pi_approx = pi_approx * RealNumber::from(4);
println!("π approximation: {}", pi_approx.to_decimal(10));
```

### Financial Calculations

```rust
use large_num::RealNumber;

// Compound interest: A = P(1 + r/n)^(nt)
let principal = RealNumber::from(1000);
let rate = RealNumber::from(5) / RealNumber::from(100); // 5%
let compounds_per_year = RealNumber::from(12); // Monthly
let years = RealNumber::from(10);

let base = RealNumber::from(1) + rate / compounds_per_year.clone();
let exponent = (compounds_per_year * years).to_decimal(0).parse::<i32>().unwrap();
let amount = principal * base.pow(exponent);

println!("Final amount: ${}", amount.to_decimal(2));
```

### Number Theory

```rust
use large_num::RealNumber;

// Large factorials
let fact_50 = RealNumber::factorial(50);
println!("50! = {}", fact_50.to_decimal(0));

// GCD and LCM
let a = RealNumber::from(1071);
let b = RealNumber::from(462);
println!("gcd(1071, 462) = {}", a.clone().gcd(b.clone()).to_decimal(0));
println!("lcm(1071, 462) = {}", a.lcm(b).to_decimal(0));
```

## API Reference

### Core Types

- `RealNumber`: The main arbitrary-precision real number type
- `Precision`: Controls the precision of computations
- `Interval`: Represents interval arithmetic for bounds
- `RealError`: Error type for mathematical operations
- `ToReal`: Trait for converting types to `RealNumber`

### Mathematical Functions

#### Basic Operations
- `+`, `-`, `*`, `/`: Standard arithmetic operations
- `pow(exponent)`: Integer exponentiation
- `sqrt()`: Square root
- `abs()`: Absolute value

#### Trigonometric Functions
- `sin()`, `cos()`, `tan()`: Basic trigonometric functions
- `asin()`, `acos()`, `atan()`: Inverse trigonometric functions

#### Hyperbolic Functions
- `sinh()`, `cosh()`, `tanh()`: Hyperbolic functions

#### Exponential and Logarithmic
- `exp()`: Exponential function (e^x)
- `ln()`: Natural logarithm

#### Constants
- `RealNumber::pi()`: Mathematical constant π
- `RealNumber::e()`: Mathematical constant e
- `RealNumber::ln_2()`: Natural logarithm of 2

#### Number Theory
- `RealNumber::factorial(n)`: Factorial function
- `gcd(other)`: Greatest common divisor
- `lcm(other)`: Least common multiple

### Precision Control

```rust
use large_num::{RealNumber, Precision};

let number = RealNumber::from(1) / RealNumber::from(7);

// Different precision levels
println!("5 digits:  {}", number.to_decimal(5));
println!("10 digits: {}", number.to_decimal(10));
println!("50 digits: {}", number.to_decimal(50));
```

## Performance Considerations

- The library uses lazy evaluation, so computations are performed only when precision is requested
- For very high precision calculations, consider the memory and time requirements
- Use appropriate precision levels for your use case
- Large numbers (thousands of digits) may require significant computational resources

## Error Handling

The library uses `RealResult<T>` for operations that may fail:

```rust
use large_num::{RealNumber, RealError};

let result = RealNumber::from(1) / RealNumber::from(0);
match result.approximate(&Default::default()) {
    Ok(interval) => println!("Result: {}", interval),
    Err(RealError::DivisionByZero) => println!("Cannot divide by zero"),
    Err(e) => println!("Error: {}", e),
}
```

## Implementation Details

### Recursive Real Arithmetic (RRA)

This library implements Recursive Real Arithmetic, where:
- Real numbers are represented as functions that compute approximations
- Precision is computed on-demand based on requirements
- Interval arithmetic ensures correctness of bounds
- Lazy evaluation avoids unnecessary computations

### Architecture

- **RealNumber**: Core type wrapping approximation functions
- **Interval**: Represents [lower, upper] bounds for computations
- **Precision**: Controls accuracy requirements
- **Operations**: Mathematical function implementations using series expansions

## Testing

Run the test suite:

```bash
cargo test
```

Run examples:

```bash
cargo run --example basic_usage
cargo run --example advanced_math
```

Run benchmarks:

```bash
cargo bench
```

## Contributing

Contributions are welcome! Please ensure:
- All tests pass
- New features include comprehensive tests
- Documentation is updated for new functionality
- Performance benchmarks are included for new operations

## License

This project is dual-licensed under MIT OR Apache-2.0.

## Acknowledgments

This implementation is inspired by:
- The theory of Recursive Real Arithmetic
- Exact real arithmetic research
- Interval arithmetic methodologies
- Production requirements for financial and scientific computing