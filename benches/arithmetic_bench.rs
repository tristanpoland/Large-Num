use criterion::{black_box, criterion_group, criterion_main, Criterion};
use large_num::RealNumber;
use num_bigint::BigInt;

fn basic_arithmetic_benchmark(c: &mut Criterion) {
    let a = RealNumber::from(123456789);
    let b = RealNumber::from(987654321);
    
    c.bench_function("addition", |bench| {
        bench.iter(|| {
            let result = black_box(a.clone()) + black_box(b.clone());
            black_box(result.to_decimal(10))
        })
    });
    
    c.bench_function("multiplication", |bench| {
        bench.iter(|| {
            let result = black_box(a.clone()) * black_box(b.clone());
            black_box(result.to_decimal(10))
        })
    });
    
    c.bench_function("division", |bench| {
        bench.iter(|| {
            let result = black_box(a.clone()) / black_box(b.clone());
            black_box(result.to_decimal(10))
        })
    });
}

fn large_number_benchmark(c: &mut Criterion) {
    let large1 = RealNumber::from(BigInt::parse_bytes(b"123456789012345678901234567890123456789012345678901234567890", 10).unwrap());
    let large2 = RealNumber::from(BigInt::parse_bytes(b"987654321098765432109876543210987654321098765432109876543210", 10).unwrap());
    
    c.bench_function("large_addition", |bench| {
        bench.iter(|| {
            let result = black_box(large1.clone()) + black_box(large2.clone());
            black_box(result.to_decimal(20))
        })
    });
    
    c.bench_function("large_multiplication", |bench| {
        bench.iter(|| {
            let result = black_box(large1.clone()) * black_box(large2.clone());
            black_box(result.to_decimal(20))
        })
    });
}

fn mathematical_functions_benchmark(c: &mut Criterion) {
    let base = RealNumber::from(2);
    let sqrt_input = RealNumber::from(1000000);
    
    c.bench_function("power", |bench| {
        bench.iter(|| {
            let result = black_box(base.clone()).pow(black_box(20));
            black_box(result.to_decimal(10))
        })
    });
    
    c.bench_function("square_root", |bench| {
        bench.iter(|| {
            let result = black_box(sqrt_input.clone()).sqrt();
            black_box(result.to_decimal(10))
        })
    });
    
    c.bench_function("factorial", |bench| {
        bench.iter(|| {
            let result = RealNumber::factorial(black_box(20));
            black_box(result.to_decimal(0))
        })
    });
}

fn constants_benchmark(c: &mut Criterion) {
    c.bench_function("pi_computation", |bench| {
        bench.iter(|| {
            let pi = RealNumber::pi();
            black_box(pi.to_decimal(50))
        })
    });
    
    c.bench_function("e_computation", |bench| {
        bench.iter(|| {
            let e = RealNumber::e();
            black_box(e.to_decimal(50))
        })
    });
}

fn precision_benchmark(c: &mut Criterion) {
    let third = RealNumber::from(1) / RealNumber::from(3);
    
    c.bench_function("precision_10", |bench| {
        bench.iter(|| {
            black_box(third.clone().to_decimal(10))
        })
    });
    
    c.bench_function("precision_50", |bench| {
        bench.iter(|| {
            black_box(third.clone().to_decimal(50))
        })
    });
    
    c.bench_function("precision_100", |bench| {
        bench.iter(|| {
            black_box(third.clone().to_decimal(100))
        })
    });
}

criterion_group!(
    benches,
    basic_arithmetic_benchmark,
    large_number_benchmark,
    mathematical_functions_benchmark,
    constants_benchmark,
    precision_benchmark
);
criterion_main!(benches);