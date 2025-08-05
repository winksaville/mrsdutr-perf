use std::hint::black_box;

pub fn technique_a() {
    let mut sum: i64 = 0;
    for i in 0..1_000_000 {
        sum += i;
    }
    black_box(sum);
}

pub fn technique_b() {
    let sum: i64 = (0..1_000_000).sum();
    black_box(sum);
}
