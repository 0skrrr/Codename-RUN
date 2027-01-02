#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color([u8; 3]);

impl Color {
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(digits, 16).ok()?;
        let [_, red, green, blue] = value.to_be_bytes();
        Some(Self([red, green, blue]))
    }

    pub fn contrast_with(self, other: Self) -> f64 {
        let (first, second) = (self.luminance(), other.luminance());
        (first.max(second) + 0.05) / (first.min(second) + 0.05)
    }

    fn luminance(self) -> f64 {
        let [red, green, blue] = self.0.map(linear_light);
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    }
}

fn linear_light(channel: u8) -> f64 {
    let value = f64::from(channel) / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_contrast_like_wcag() {
        let white = Color::parse("#ffffff").unwrap();
        let black = Color::parse("#000000").unwrap();
        let gray = Color::parse("#767676").unwrap();

        assert!((white.contrast_with(black) - 21.0).abs() < 0.001);
        assert!((gray.contrast_with(white) - 4.54).abs() < 0.01);
    }

    #[test]
    fn reads_only_six_digit_colors() {
        for text in [
            "",
            "#fff",
            "ffffff",
            "#gggggg",
            "#ffffff00",
            "#+fffff",
            "red",
        ] {
            assert!(Color::parse(text).is_none(), "{text}");
        }
    }
}
