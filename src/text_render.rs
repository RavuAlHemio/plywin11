use harfrust::Font;
use harfrust::font::{Blob, Source};
use harfrust::font::glyph::outline::{DrawMemory, DrawOptions, PathSink};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Transform};


const BOOT_FONT: &[u8] = include_bytes!("../data/segoe_slboot.ttf");
const WIN10_THROBBER_FIRST: char = '\u{E052}';
const WIN10_THROBBER_LAST: char = '\u{E0CB}';
const WIN11_THROBBER_FIRST: char = '\u{E100}';
const WIN11_THROBBER_LAST: char = '\u{E176}';
const HEIGHT_HEADROOM_UNITS: f32 = 600.0;


fn load_font() -> Font {
    let source = Source::Blob(Blob::Static(BOOT_FONT));
    Font::new(source, 0)
        .expect("failed to load included font")
}


fn render_throbber_frames(point_size: f32, first_char: char, last_char: char) -> Vec<crate::graphics_math::Pixmap> {
    assert!(first_char <= last_char);
    let font = load_font();
    let font_metrics = font.metrics();
    let units_per_em = font_metrics.units_per_em;
    let scaling_factor = point_size / f32::from(units_per_em).max(1.0);
    let line_box = font_metrics.hhea_line.unwrap();
    let line_height_units = (line_box.ascender + (-line_box.descender)).to_f32();
    let line_height_points = scaling_factor * (line_height_units + HEIGHT_HEADROOM_UNITS);
    let char_count = usize::try_from((last_char as u32) - (first_char as u32) + 1).unwrap();
    let mut pixmaps = Vec::with_capacity(char_count);
    for c in first_char..=last_char {
        let codepoint = c as u32;
        let Some(glyph_id) = font.charmap().map_unicode(codepoint)
            else { panic!("no glyph found in font for code point U+{:04X}", codepoint) };
        let Some(outline_glyph) = font.outline_glyphs().get(glyph_id)
            else { panic!("no outline glyph found in font for code point U+{:04X}", codepoint) };
        let mut path_builder = PathBuilder::new();
        let mut outliner = Outliner {
            builder: &mut path_builder,
            x_scale: scaling_factor,
            y_scale: scaling_factor,
            x_translate: 0.0,
            y_translate: scaling_factor * HEIGHT_HEADROOM_UNITS,
        };
        let metrics_res = outline_glyph.draw(
            &DrawOptions::default(),
            DrawMemory::Scratch,
            &mut outliner,
        );
        let metrics = match metrics_res {
            Ok(m) => m,
            Err(e) => panic!("failed to draw glyph for code point U+{:04X}: {}", codepoint, e),
        };
        let width_units = metrics.h_advance.unwrap();
        let width = scaling_factor * width_units;
        let height = line_height_points;
        let Some(path) = path_builder.finish()
            else { panic!("finalized path for code point U+{:04X} is invalid", codepoint) };
        let Some(mut pixmap) = Pixmap::new(
            width.ceil() as u32,
            height.ceil() as u32,
        )
            else { panic!("failed to create pixmap for code point U+{:04X}", codepoint) };
        pixmap.fill(Color::BLACK);
        let mut paintbrush = Paint::default();
        paintbrush.set_color(Color::WHITE);
        pixmap.fill_path(
            &path,
            &paintbrush,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
        pixmaps.push(crate::graphics_math::Pixmap::from(pixmap));
    }
    pixmaps
}


pub fn render_win10_throbber_frames(point_size: f32) -> Vec<crate::graphics_math::Pixmap> {
    render_throbber_frames(point_size, WIN10_THROBBER_FIRST, WIN10_THROBBER_LAST)
}

pub fn render_win11_throbber_frames(point_size: f32) -> Vec<crate::graphics_math::Pixmap> {
    render_throbber_frames(point_size, WIN11_THROBBER_FIRST, WIN11_THROBBER_LAST)
}

struct Outliner<'a> {
    builder: &'a mut PathBuilder,
    x_scale: f32,
    y_scale: f32,
    x_translate: f32,
    y_translate: f32,
}
impl PathSink for Outliner<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.builder
            .move_to(
                x * self.x_scale + self.x_translate,
                y * self.y_scale + self.y_translate,
            );
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.builder
            .line_to(
                x * self.x_scale + self.x_translate,
                y * self.y_scale + self.y_translate,
            );
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.builder.quad_to(
            cx0 * self.x_scale + self.x_translate,
            cy0 * self.y_scale + self.y_translate,
            x * self.x_scale + self.x_translate,
            y * self.y_scale + self.y_translate,
        );
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.builder.cubic_to(
            cx0 * self.x_scale + self.x_translate,
            cy0 * self.y_scale + self.y_translate,
            cx1 * self.x_scale + self.x_translate,
            cy1 * self.y_scale + self.y_translate,
            x * self.x_scale + self.x_translate,
            y * self.y_scale + self.y_translate,
        );
    }

    fn close(&mut self) {
        self.builder.close();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn plywin11_output_win11_throbber_pixels(frame: usize, dest_fd: std::ffi::c_int) {
    use std::io::Write as _;
    use std::os::fd::FromRawFd as _;

    let pixmaps = render_win11_throbber_frames(12.0);
    let pixmap = &pixmaps[frame];
    println!("w={} h={}", pixmap.width(), pixmap.height());
    let mut file = unsafe { std::fs::File::from_raw_fd(dest_fd) };
    for pixel in pixmap.pixels() {
        let a = (pixel.as_argb_u32() >> 24) as u8;
        let r = (pixel.as_argb_u32() >> 16) as u8;
        let g = (pixel.as_argb_u32() >>  8) as u8;
        let b = (pixel.as_argb_u32() >>  0) as u8;
        let buf = [a, r, g, b];
        file.write_all(&buf).unwrap();
    }
    file.flush().unwrap();
}
