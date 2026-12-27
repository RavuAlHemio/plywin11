use ordered_float::{NotNan, OrderedFloat};


#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) struct RgbaF64 {
    pub red: NotNan<f64>,
    pub green: NotNan<f64>,
    pub blue: NotNan<f64>,
    pub alpha: NotNan<f64>,
}
impl RgbaF64 {
    pub fn from_u8(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self {
            red: NotNan::new((red as f64) / 256.0).unwrap(),
            green: NotNan::new((green as f64) / 256.0).unwrap(),
            blue: NotNan::new((blue as f64) / 256.0).unwrap(),
            alpha: NotNan::new((alpha as f64) / 256.0).unwrap(),
        }
    }
}
impl From<ArgbU8> for RgbaF64 {
    fn from(value: ArgbU8) -> Self {
        let alpha = ((value.argb >> 24) & 0xFF) as u8;
        let red = ((value.argb >> 16) & 0xFF) as u8;
        let green = ((value.argb >>  8) & 0xFF) as u8;
        let blue = ((value.argb >>  0) & 0xFF) as u8;
        Self::from_u8(red, green, blue, alpha)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) struct ArgbU8 {
    pub argb: u32,
}
impl ArgbU8 {
    pub const fn from_u8(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        let argb =
            ((alpha as u32) << 24)
            | ((red as u32) << 16)
            | ((green as u32) <<  8)
            | ((blue as u32) <<  0)
        ;
        Self {
            argb,
        }
    }

    pub const fn as_argb_u32(&self) -> u32 { self.argb }
}
impl From<RgbaF64> for ArgbU8 {
    fn from(value: RgbaF64) -> Self {
        let red = f64_01_to_u8(value.red.into_inner());
        let green = f64_01_to_u8(value.green.into_inner());
        let blue = f64_01_to_u8(value.blue.into_inner());
        let alpha = f64_01_to_u8(value.alpha.into_inner());
        Self::from_u8(red, green, blue, alpha)
    }
}

pub(crate) struct Pixmap {
    width: usize,
    pixels: Vec<ArgbU8>,
}
impl Pixmap {
    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.pixels.len() / self.width }
    pub fn pixels(&self) -> &[ArgbU8] { &self.pixels }

    pub fn from_tiny_skia_flip_rows(value: tiny_skia::Pixmap) -> Self {
        let width = value.width().try_into().unwrap();
        let skia_pixels = value.pixels();
        let mut pixels = Vec::with_capacity(skia_pixels.len());
        for row in skia_pixels.chunks(width).rev() {
            for skia_pixel in row {
                let red = skia_pixel.red();
                let green = skia_pixel.green();
                let blue = skia_pixel.blue();
                let alpha = skia_pixel.alpha();
                let pixel = ArgbU8::from_u8(red, green, blue, alpha);
                pixels.push(pixel);
            }
        }
        Self {
            width,
            pixels,
        }
    }
}
impl From<tiny_skia::Pixmap> for Pixmap {
    fn from(value: tiny_skia::Pixmap) -> Self {
        let width = value.width().try_into().unwrap();
        let skia_pixels = value.pixels();
        let mut pixels = Vec::with_capacity(skia_pixels.len());
        for skia_pixel in skia_pixels {
            let red = skia_pixel.red();
            let green = skia_pixel.green();
            let blue = skia_pixel.blue();
            let alpha = skia_pixel.alpha();
            let pixel = ArgbU8::from_u8(red, green, blue, alpha);
            pixels.push(pixel);
        }
        Self {
            width,
            pixels,
        }
    }
}


#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) struct LinearGradient {
    // starter values
    image_width: u32,
    image_height: u32,
    angle_deg: OrderedFloat<f64>,
    start: RgbaF64,
    end: RgbaF64,

    // helper values derived from values above
    angle_sin: OrderedFloat<f64>,
    angle_cos: OrderedFloat<f64>,
    diagonal_length: OrderedFloat<f64>,
}
impl LinearGradient {
    pub fn new(
        image_width: u32,
        image_height: u32,
        angle_deg: OrderedFloat<f64>,
        start: RgbaF64,
        end: RgbaF64,
    ) -> Self {
        let angle_rad = angle_deg.to_radians();
        let angle_sin = OrderedFloat(angle_rad.sin());
        let angle_cos = OrderedFloat(angle_rad.cos());
        let diagonal_length = OrderedFloat((f64::from(image_width).powi(2) + f64::from(image_height).powi(2)).sqrt());

        Self {
            image_width,
            image_height,
            angle_deg,
            start,
            end,

            angle_sin,
            angle_cos,
            diagonal_length,
        }
    }

    pub fn pixel_value(&self, x: u32, y: u32) -> RgbaF64 {
        let distance = self.angle_cos * f64::from(x) + self.angle_sin * f64::from(y);
        let distance01 = distance / self.diagonal_length;

        let new_red = self.start.red + (*distance01) * (*(self.end.red - self.start.red));
        let new_green = self.start.green + (*distance01) * (*(self.end.green - self.start.green));
        let new_blue = self.start.blue + (*distance01) * (*(self.end.blue - self.start.blue));
        let new_alpha = self.start.alpha + (*distance01) * (*(self.end.alpha - self.start.alpha));

        let zero = NotNan::new(0.0).unwrap();
        RgbaF64 {
            red: NotNan::new(new_red).unwrap_or(zero),
            green: NotNan::new(new_green).unwrap_or(zero),
            blue: NotNan::new(new_blue).unwrap_or(zero),
            alpha: NotNan::new(new_alpha).unwrap_or(zero),
        }
    }
}

pub const fn f64_01_to_u8(color_f64_01: f64) -> u8 {
    (color_f64_01 * 256.0)
        .clamp(0.0, 255.0)
        as u8
}
