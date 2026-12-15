//! Color provider matching `Faker\Provider\Color` and locale overrides (`nl_NL`, `fr_FR`, `fr_BE`).

use crate::generator::Generator;

impl Generator {
    /// Returns a 6-digit lowercase hex color string such as `"#fa3cc2"` (`Color::hexColor`).
    pub fn hex_color(&mut self) -> String {
        let n = self.number_between(1, 16_777_215) as u32;
        format!("#{n:06x}")
    }

    /// Returns a web-safe 6-digit hex color string such as `"#ff0044"` (`Color::safeHexColor`).
    pub fn safe_hex_color(&mut self) -> String {
        let n = self.number_between(0, 255) as u32;
        let hex = format!("{n:03x}");
        let b = hex.as_bytes();
        format!(
            "#{}{}{}{}{}{}",
            char::from(b[0]),
            char::from(b[0]),
            char::from(b[1]),
            char::from(b[1]),
            char::from(b[2]),
            char::from(b[2]),
        )
    }

    /// Returns an `[r, g, b]` color triple (`Color::rgbColorAsArray`).
    pub fn rgb_color_as_array(&mut self) -> [u8; 3] {
        let n = self.number_between(1, 16_777_215) as u32;
        [
            ((n >> 16) & 0xff) as u8,
            ((n >> 8) & 0xff) as u8,
            (n & 0xff) as u8,
        ]
    }

    /// Returns a comma-separated RGB triple such as `"0,255,122"` (`Color::rgbColor`).
    pub fn rgb_color(&mut self) -> String {
        let [r, g, b] = self.rgb_color_as_array();
        format!("{r},{g},{b}")
    }

    /// Returns a CSS `rgb(...)` string (`Color::rgbCssColor`).
    pub fn rgb_css_color(&mut self) -> String {
        format!("rgb({})", self.rgb_color())
    }

    /// Returns a CSS `rgba(...)` string (`Color::rgbaCssColor`).
    pub fn rgba_css_color(&mut self) -> String {
        let rgb = self.rgb_color();
        let alpha = self.random_float_base(Some(1), 0.0, Some(1.0));
        // Format alpha matching PHP's string conversion (e.g., 0, 1, 0.8)
        let alpha_str = format_php_float(alpha);
        format!("rgba({rgb},{alpha_str})")
    }

    /// Returns a CSS safe color name in the active locale (`Color::safeColorName`).
    pub fn safe_color_name(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.safe_color_names)
            .copied()
            .unwrap_or("black")
            .to_owned()
    }

    /// Returns a color name in the active locale (`Color::colorName`).
    pub fn color_name(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.all_color_names)
            .copied()
            .unwrap_or("Black")
            .to_owned()
    }

    /// Returns an `[h, s, l]` triple (`Color::hslColorAsArray`).
    pub fn hsl_color_as_array(&mut self) -> [u16; 3] {
        [
            self.number_between(0, 360) as u16,
            self.number_between(0, 100) as u16,
            self.number_between(0, 100) as u16,
        ]
    }

    /// Returns a comma-separated HSL string such as `"340,50,20"` (`Color::hslColor`).
    pub fn hsl_color(&mut self) -> String {
        let [h, s, l] = self.hsl_color_as_array();
        format!("{h},{s},{l}")
    }
}

fn format_php_float(v: f64) -> String {
    if (v - v.trunc()).abs() < f64::EPSILON {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}
