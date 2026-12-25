# perceptual-blockhash

Rust implementation of 256-bit Blockhash with separate brightness medians for four horizontal bands.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-blockhash.git perceptual-blockhash
```

```rust
use perceptual_blockhash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_blockhash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 256-bit hash encoded as 64 hexadecimal digits. Compare the decoded bits by Hamming distance.

Bicubic resizing produces a 256×256 RGB image. Each 16×16 block is compared with the median RGB sum of its band. Ties set a bit only when the median exceeds half the maximum possible brightness.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
