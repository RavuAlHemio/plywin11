use harfrust::{Buffer, Direction, Font, ShapeOptions, ShaperFont, shape};
use harfrust::font::{Blob, Source};
use harfrust::font::glyph::outline::{DrawMemory, DrawOptions, PathSink};
use ordered_float::OrderedFloat;
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Transform};


const BOOT_FONT: &[u8] = include_bytes!("../data/segoe_slboot.ttf");
const WIN10_THROBBER_FIRST: char = '\u{E052}';
const WIN10_THROBBER_LAST: char = '\u{E0CB}';
const WIN11_THROBBER_FIRST: char = '\u{E100}';
const WIN11_THROBBER_LAST: char = '\u{E176}';
const HEIGHT_HEADROOM_UNITS: f32 = 600.0;

const BSOD_FIRST_LINE: &str = "Your device ran into a problem and needs to restart.";
const BSOD_SECOND_LINE: &str = "We're just collecting some error info, and then you can restart.";
macro_rules! format_bsod_progress {
    ($progress:expr) => {format!("{}% complete", $progress)};
}
const STOP_CODE_LINE_PASSWORD: &str = "Stop code: INACCESSIBLE_BOOT_DEVICE (0x7B)";
macro_rules! format_what_failed_disk {
    ($disk:expr) => {format!("What failed: {}", $disk)};
}


fn load_font() -> Font {
    let source = Source::Blob(Blob::Static(BOOT_FONT));
    Font::new(source, 0)
        .expect("failed to load included font")
}


fn render_strings(point_size: f32, strs: &[&str]) -> Vec<crate::graphics_math::Pixmap> {
    let font = load_font();
    let shaper_font = ShaperFont::new(&font);

    let font_metrics = font.metrics();
    let units_per_em = font_metrics.units_per_em;
    let scaling_factor = point_size / f32::from(units_per_em).max(1.0);

    let hhea = font_metrics.hhea_line.unwrap();
    let line_height_units = hhea.ascender + (-hhea.descender) + hhea.line_gap;

    let mut pixmaps = Vec::with_capacity(strs.len());
    for s in strs {
        let mut buffer = Buffer::new();
        buffer.set_direction(Direction::LeftToRight);
        buffer.push_str(*s);
        shape(
            &shaper_font,
            &mut buffer,
            ShapeOptions::default(),
        )
            .expect("shaping failed");
        let mut cursor_x: f32 = 0.0;
        let mut cursor_y: f32 = 0.0;
        let mut paths = Vec::with_capacity(buffer.len());
        for (pos, info) in buffer.glyph_positions().into_iter().zip(buffer.glyph_infos()) {
            let outline_glyph = font.outline_glyphs().get(info.glyph_id.into()).unwrap();
            let mut path_builder = PathBuilder::new();
            let mut outliner = Outliner {
                builder: &mut path_builder,
                x_scale: scaling_factor,
                y_scale: scaling_factor,
                x_translate: scaling_factor * (cursor_x + (pos.x_offset as f32)),
                y_translate: scaling_factor * (HEIGHT_HEADROOM_UNITS + cursor_y + (pos.y_offset as f32)),
            };
            cursor_x += pos.x_advance as f32;
            cursor_y += pos.y_advance as f32;
            let metrics_res = outline_glyph.draw(
                &DrawOptions::default(),
                DrawMemory::Scratch,
                &mut outliner,
            );
            match metrics_res {
                Ok(_) => {},
                Err(e) => panic!("failed to draw glyph with ID {} in string {:?}: {}", info.glyph_id, s, e),
            };
            if path_builder.is_empty() {
                // probably a spacing glyph like U+0020, no cause for alarm
                continue;
            }
            let Some(path) = path_builder.finish()
                else { panic!("finalized path for glyph with ID {} in string {:?} is invalid", info.glyph_id, s) };
            paths.push(path);
        }

        // assemble all glyphs into one big pixmap
        let max_x = paths.iter()
            .map(|p| OrderedFloat(p.bounds().right()))
            .max()
            .unwrap_or(OrderedFloat(0.0))
            .max(OrderedFloat(scaling_factor * cursor_x));
        let max_y = paths.iter()
            .map(|p| OrderedFloat(p.bounds().bottom()))
            .max()
            .unwrap_or(OrderedFloat(0.0))
            .max(OrderedFloat(scaling_factor * (HEIGHT_HEADROOM_UNITS + line_height_units.to_f32())));
        let Some(mut pixmap) = Pixmap::new(
            max_x.ceil() as u32,
            max_y.ceil() as u32,
        )
            else { panic!("failed to create pixmap for string {:?}", s) };
        pixmap.fill(Color::BLACK);
        let mut paintbrush = Paint::default();
        paintbrush.set_color(Color::WHITE);
        for path in &paths {
            pixmap.fill_path(
                &path,
                &paintbrush,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
        pixmaps.push(crate::graphics_math::Pixmap::from_tiny_skia_flip_rows(pixmap));
    }
    pixmaps
}


fn render_throbber_frames(point_size: f32, first_char: char, last_char: char) -> Vec<crate::graphics_math::Pixmap> {
    assert!(first_char <= last_char);
    let char_count_u32 = ((last_char as u32) - (first_char as u32)) + 1;
    let char_count: usize = char_count_u32.try_into().unwrap();
    let mut throbber_strings = Vec::with_capacity(char_count);
    for c in first_char..=last_char {
        let mut string = String::with_capacity(c.len_utf8());
        string.push(c);
        throbber_strings.push(string);
    }
    let throbber_strs: Vec<&str> = throbber_strings.iter()
        .map(|ts| ts.as_str())
        .collect();
    render_strings(point_size, &throbber_strs)
}


pub fn render_win10_throbber_frames(point_size: f32) -> Vec<crate::graphics_math::Pixmap> {
    render_throbber_frames(point_size, WIN10_THROBBER_FIRST, WIN10_THROBBER_LAST)
}

pub fn render_win11_throbber_frames(point_size: f32) -> Vec<crate::graphics_math::Pixmap> {
    render_throbber_frames(point_size, WIN11_THROBBER_FIRST, WIN11_THROBBER_LAST)
}

pub fn render_bsod_header(point_size: f32, progress: usize) -> Vec<crate::graphics_math::Pixmap> {
    let progress_line = format_bsod_progress!(progress);
    render_strings(point_size, &[BSOD_FIRST_LINE, BSOD_SECOND_LINE, progress_line.as_str()])
}

pub fn render_bsod_footer_for_password(point_size: f32, device: Option<&str>) -> Vec<crate::graphics_math::Pixmap> {
    macro_rules! format_what_failed_disk {
        ($disk:expr) => {format!("What failed: {}", $disk)};
    }
    if let Some(dev) = device {
        let what_failed_line = format_what_failed_disk!(dev);
        render_strings(point_size, &[STOP_CODE_LINE_PASSWORD, what_failed_line.as_str()])
    } else {
        render_strings(point_size, &[STOP_CODE_LINE_PASSWORD])
    }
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
    let pam_header = format!(
        "P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
        pixmap.width(),
        pixmap.height(),
    );
    let mut file = unsafe { std::fs::File::from_raw_fd(dest_fd) };
    file.write_all(pam_header.as_bytes()).unwrap();
    for pixel in pixmap.pixels() {
        let a = (pixel.as_argb_u32() >> 24) as u8;
        let r = (pixel.as_argb_u32() >> 16) as u8;
        let g = (pixel.as_argb_u32() >>  8) as u8;
        let b = (pixel.as_argb_u32() >>  0) as u8;
        let buf = [r, g, b, a];
        file.write_all(&buf).unwrap();
    }
    file.flush().unwrap();
}
