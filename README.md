# measure-perf

Measure performance of Rust code using Criterion.rs and a simple manual method.

Use criterion!

## Usage

Using criterion:

```
$ cargo bench --bench criterion
    Finished `bench` profile [optimized] target(s) in 0.03s
     Running benches/criterion.rs (target/release/deps/criterion-4de614584ab12b9e)
technique_a             time:   [1.1757 ns 1.1920 ns 1.2095 ns]
                        change: [+0.4052% +1.7494% +3.0957%] (p = 0.01 < 0.05)
                        Change within noise threshold.
Found 35 outliers among 100 measurements (35.00%)
  18 (18.00%) low severe
  1 (1.00%) low mild
  3 (3.00%) high mild
  13 (13.00%) high severe

technique_b             time:   [1.1575 ns 1.1721 ns 1.1890 ns]
                        change: [+1.5449% +3.2357% +4.8827%] (p = 0.00 < 0.05)
                        Performance has regressed.
Found 4 outliers among 100 measurements (4.00%)
  4 (4.00%) high mild
```

Adding --verbose to criterion will show more details:
```
$ cargo bench --bench criterion -- --verbose
    Finished `bench` profile [optimized] target(s) in 0.03s
     Running benches/criterion.rs (target/release/deps/criterion-4de614584ab12b9e)
Benchmarking technique_a
Benchmarking technique_a: Warming up for 3.0000 s
Benchmarking technique_a: Collecting 100 samples in estimated 5.0000 s (4096595350 iterations)
Benchmarking technique_a: Analyzing
technique_a             time:   [1.2198 ns 1.2328 ns 1.2462 ns]
                        change: [+0.0804% +1.1644% +2.2971%] (p = 0.04 < 0.05)
                        Change within noise threshold.
Found 22 outliers among 100 measurements (22.00%)
  11 (11.00%) low severe
  1 (1.00%) low mild
  2 (2.00%) high mild
  8 (8.00%) high severe
slope  [1.2198 ns 1.2462 ns] R^2            [0.8062011 0.8056410]
mean   [1.2268 ns 1.2423 ns] std. dev.      [29.350 ps 49.556 ps]
median [1.2342 ns 1.2366 ns] med. abs. dev. [4.4420 ps 8.2757 ps]

Benchmarking technique_b
Benchmarking technique_b: Warming up for 3.0000 s
Benchmarking technique_b: Collecting 100 samples in estimated 5.0000 s (4373113150 iterations)
Benchmarking technique_b: Analyzing
technique_b             time:   [1.1821 ns 1.1977 ns 1.2131 ns]
                        change: [−2.1641% −0.6787% +0.8628%] (p = 0.40 > 0.05)
                        No change in performance detected.
Found 32 outliers among 100 measurements (32.00%)
  23 (23.00%) low severe
  1 (1.00%) low mild
  4 (4.00%) high mild
  4 (4.00%) high severe
slope  [1.1821 ns 1.2131 ns] R^2            [0.6807276 0.6809219]
mean   [1.2020 ns 1.2224 ns] std. dev.      [43.937 ps 58.398 ps]
median [1.2317 ns 1.2346 ns] med. abs. dev. [3.8910 ps 13.613 ps]
```

Using the manual method:
```
$ cargo run --release
    Finished `release` profile [optimized] target(s) in 0.02s
     Running `target/release/measure-perf`
Manual timing:
Technique A avg: 34.10 ns
Technique B avg: 25.00 ns
Difference: 36.40%
```


## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
