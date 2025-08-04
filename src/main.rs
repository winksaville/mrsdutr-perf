use std::time::Instant;

use measure_perf::techniques::{technique_a, technique_b};

fn main() {
    let runs = 10;

    // Warm-up
    technique_a();
    technique_b();

    let mut total_a = 0u128;
    let mut total_b = 0u128;

    for _ in 0..runs {
        let start = Instant::now();
        technique_a();
        total_a += start.elapsed().as_nanos();

        let start = Instant::now();
        technique_b();
        total_b += start.elapsed().as_nanos();
    }

    let avg_a = total_a as f64 / runs as f64;
    let avg_b = total_b as f64 / runs as f64;
    let diff = ((avg_a - avg_b) / avg_b * 100.0).abs();

    println!("Manual timing:");
    println!("Technique A avg: {:.2} ns", avg_a);
    println!("Technique B avg: {:.2} ns", avg_b);
    println!("Difference: {:.2}%", diff);
}
