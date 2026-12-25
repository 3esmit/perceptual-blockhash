use crate::Rgb;
use perceptual_core::pixels::{pack_hex, rgb_bicubic};

/// Compute the 256-bit Blockhash from 16×16 RGB blocks. Each horizontal
/// band of four block rows has its own median brightness.
pub fn hash(image: &Rgb<'_>) -> Vec<String> {
    let resized;
    let pixels = if image.width == 256 && image.height == 256 {
        image.pixels
    } else {
        resized = rgb_bicubic(image, 256, 256);
        &resized
    };
    let mut bands = [[0u32; 64]; 4];
    for (y, row) in pixels.chunks_exact(256 * 3).enumerate() {
        let band = &mut bands[y / 64];
        let offset = (y / 16 % 4) * 16;
        for (x, strip) in row.chunks_exact(16 * 3).enumerate() {
            band[offset + x] += strip.iter().map(|&v| u32::from(v)).sum::<u32>();
        }
    }

    let bits = bands.iter().flat_map(|band| {
        let mut values = *band;
        let (lower, upper_median, _) = values.select_nth_unstable(32);
        // Double both sides to preserve half-integer medians exactly.
        // Ties set a bit only above half the maximum block brightness.
        let twice_median = lower.iter().max().unwrap() + *upper_median;
        let bright = twice_median > 16 * 16 * 3 * 255;
        band.iter()
            .map(move |&sum| 2 * sum > twice_median || (2 * sum == twice_median && bright))
    });
    vec![pack_hex(bits)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_ties_depend_on_band_brightness() {
        let pixels: Vec<u8> = [127, 128, 0, 255]
            .iter()
            .flat_map(|&level| vec![level; 64 * 256 * 3])
            .collect();
        let image = Rgb {
            width: 256,
            height: 256,
            pixels: &pixels,
        };
        assert_eq!(
            hash(&image),
            vec!["0000000000000000ffffffffffffffff".repeat(2)]
        );
    }

    #[test]
    fn half_integer_medians_separate_adjacent_sums() {
        let mut pixels = vec![0; 256 * 256 * 3];
        for (band, level) in pixels
            .chunks_exact_mut(64 * 256 * 3)
            .zip([0, 127, 128, 254])
        {
            band.fill(level);
            // Add one to each block sum in the lower half of the band.
            for row in band.chunks_exact_mut(16 * 256 * 3).skip(2) {
                for block in row[..256 * 3].chunks_exact_mut(16 * 3) {
                    block[0] += 1;
                }
            }
        }
        let image = Rgb {
            width: 256,
            height: 256,
            pixels: &pixels,
        };
        assert_eq!(hash(&image), ["00000000ffffffff".repeat(4)]);
    }

    #[test]
    fn matches_python_on_resized_rgb_pattern() {
        let pixels: Vec<u8> = (0..53 * 21 * 3).map(|i| (i * 37 + i / 53) as u8).collect();
        let image = Rgb {
            width: 53,
            height: 21,
            pixels: &pixels,
        };
        assert_eq!(
            hash(&image),
            ["4f878f878385c3c5c2e1e2e172f170f178f9781c3c1c2e1e2e170f170f178b87"]
        );
    }
}
