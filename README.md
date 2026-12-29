# blockhash

Version 0.1.0

Rust implementation of 256-bit Blockhash with separate brightness medians for four horizontal bands.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| NumPy 2.3.5 + Pillow 13 | **56.05%** | 1.75×–3.36× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-blockhash.git --branch main blockhash
```

```rust
use blockhash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = blockhash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 256-bit hash encoded as 64 hexadecimal digits. Compare the decoded bits by Hamming distance.

Bicubic resizing produces a 256×256 RGB image. Each 16×16 block is compared with the median RGB sum of its band. Ties set a bit only when the median exceeds half the maximum possible brightness.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. NumPy 2.3.5 + Pillow 13

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **63.07% less** | 2.71× | 455.03 | 1,232.266 |
| 512×512 noise | **42.95% less** | 1.75× | 2,742.687 | 4,807.344 |
| 512×512 pattern | **56.05% less** | 2.28× | 2,579.194 | 5,868.22 |
| 640×480 noise | **70.25% less** | 3.36× | 2,936.929 | 9,872.142 |
| 1024×1024 noise | **52.83% less** | 2.12× | 9,417.796 | 19,964.419 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 769.6 | 2203.3 | 2197.7 |
| 512×512 noise | 5988.1 | 8053.7 | 364.6 |
| 512×512 pattern | 5093.7 | 8764.7 | 387.7 |
| 640×480 noise | 4360.0 | 12,178 | 340.5 |
| 1024×1024 noise | 26,547 | 30,498 | 106.2 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 513.1 | 1430.2 | 2.26 | 27.12 | 1.55 | 7.48 |
| 512×512 noise | 2489.2 | 4823.3 | 3.29 | 29.10 | 2.56 | 8.80 |
| 512×512 pattern | 3190.9 | 6079.7 | 3.22 | 29.09 | 2.50 | 8.80 |
| 640×480 noise | 3049.5 | 9879.3 | 3.38 | 29.30 | 2.67 | 8.77 |
| 1024×1024 noise | 8312.7 | 18,844 | 5.97 | 34.91 | 5.25 | 12.18 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 261,096 | 261,096 | 524 / 2 | 273,544 | 88 |
| 512×512 noise | 786,432 | 609,328 | 609,328 | 524 / 4 | 625,960 | 88 |
| 512×512 pattern | 786,432 | 609,328 | 609,328 | 524 / 4 | 625,960 | 88 |
| 640×480 noise | 921,600 | 584,240 | 584,240 | 524 / 4 | 602,928 | 88 |
| 1024×1024 noise | 3,145,728 | 1,010,784 | 1,010,784 | 524 / 4 | 1,035,656 | 88 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 761.4 | 25.75 | 513.1 | 0 | 100.01% | 109 | 1 | 0 |
| 512×512 noise | 2378.3 | 273.5 | 2489.2 | 0 | 100.01% | 18 | 0 | 0 |
| 512×512 pattern | 2536.8 | 290.8 | 3190.0 | 0.895 | 100.01% | 19 | 0 | 0 |
| 640×480 noise | 3582.4 | 299.3 | 3049.5 | 0.059 | 99.57% | 17 | 0 | 1 |
| 1024×1024 noise | 9011.3 | 318.5 | 8312.7 | 0 | 100.01% | 7 | 1 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.88 | 2.26 | 1.50 | 132 | 0 |
| 512×512 noise | 2.61 | 3.27 | 2.51 | 132 | 0 |
| 512×512 pattern | 2.43 | 3.21 | 2.45 | 132 | 0 |
| 640×480 noise | 2.68 | 3.38 | 2.62 | 132 | 0 |
| 1024×1024 noise | 4.87 | 5.97 | 5.21 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

At 256×256 the algorithm reads the input buffer directly. It accumulates integer block sums and selects the two central values in each band without sorting the whole band. Doubling both sides of the comparison preserves half-integer medians. A uniform gray level of 128 sets all 256 bits here, while `blockhash-python` clears them because it uses 256 as the channel scale for the brightness cutoff.

### Lossless index storage

An index can store each 64-digit hexadecimal value as 32 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-blockhash/blob/main/LICENSE).
